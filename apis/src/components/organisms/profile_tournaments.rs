use crate::{
    common::{ServerMessage, ServerResult, TournamentUpdate},
    components::molecules::{
        empty_state::EmptyState,
        tournament_pagination::TournamentPagination,
        tournament_row::{TournamentRow, ViewerStatusStyle},
    },
    functions::tournaments::get_profile_tournaments,
    hooks::{arena_clock::use_ticking_now, websocket_refresh::use_websocket_refresh},
    i18n::*,
    pages::profile_view::{tournament_view_from_path, TournamentView},
    providers::{websocket::WebsocketContext, AuthContext, AuthIdentity},
    responses::{
        ProfileTournamentCard,
        ProfileTournamentResult,
        ProfileTournamentsPage,
        ProfileTournamentsSection,
        TournamentCardProgress,
        TournamentCategory,
        TOURNAMENT_BROWSE_PAGE_SIZE,
    },
};
use chrono::{DateTime, Utc};
use leptos::{either::Either, html, prelude::*};
use leptos_icons::Icon;
use leptos_router::{
    hooks::{use_location, use_navigate, use_params},
    params::Params,
    NavigateOptions,
};
use leptos_use::{use_document_visibility, use_interval_fn};
use shared_types::TournamentId;
use web_sys::VisibilityState;

const CURRENT_ROWS_BEFORE_SHOW_ALL: usize = 10;
const NOTICE_LINK_CLASS: &str = "flex gap-2 items-center ui-notice no-link-style hover:bg-pillbug-teal/20 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-pillbug-teal";

#[derive(Params, PartialEq, Eq)]
struct UsernameParams {
    username: String,
}

fn tournaments_url(username: &str, page: usize) -> String {
    if page > 1 {
        format!("/@/{username}/tournaments/finished?page={page}")
    } else {
        format!("/@/{username}/tournaments/finished")
    }
}

fn may_show(page: &ProfileTournamentsPage, id: &TournamentId) -> bool {
    // Invitations arrive as names only, so any pending one might be this tournament.
    page.invitations
        .as_ref()
        .is_some_and(|invitations| !invitations.is_empty())
        || page.cards.iter().any(|card| card.card.tournament_id == *id)
}

fn parsed_page(raw: Option<String>) -> usize {
    raw.and_then(|page| page.parse::<usize>().ok())
        .filter(|page| *page > 0)
        .unwrap_or(1)
}

fn role_label(card: &ProfileTournamentCard) -> Option<String> {
    let i18n = use_i18n();
    let (playing, organizing) = match card.card.summary.progress {
        TournamentCardProgress::Entrants { .. } => (
            t_string!(i18n, common.joined).to_string(),
            t_string!(i18n, common.organizing).to_string(),
        ),
        TournamentCardProgress::Complete => (
            t_string!(i18n, profile.tournaments.played).to_string(),
            t_string!(i18n, profile.tournaments.organized).to_string(),
        ),
        _ => (
            t_string!(i18n, common.playing).to_string(),
            t_string!(i18n, common.organizing).to_string(),
        ),
    };
    let still_running = !matches!(card.card.summary.progress, TournamentCardProgress::Complete);
    let playing = if card.role.withdrawn && still_running {
        t_string!(i18n, common.withdrawn).to_string()
    } else {
        playing
    };
    match (card.role.participated(), card.role.organizing) {
        (true, true) => Some(format!("{playing} · {organizing}")),
        (true, false) => Some(playing),
        (false, true) => Some(organizing),
        (false, false) => None,
    }
}

fn result_label(card: &ProfileTournamentCard) -> Option<String> {
    let i18n = use_i18n();
    match card.result? {
        ProfileTournamentResult::Ranked { rank, total } => Some(
            t_string!(
                i18n,
                profile.tournaments.rank_of_total,
                rank = (rank),
                total = (total)
            )
            .to_string(),
        ),
        ProfileTournamentResult::Withdrawn => Some(t_string!(i18n, common.withdrawn).to_string()),
    }
}

#[component]
pub fn ProfileTournaments() -> impl IntoView {
    let i18n = use_i18n();
    let params = use_params::<UsernameParams>();
    let username = Signal::derive(move || {
        params.with(|p| p.as_ref().map(|p| p.username.clone()).unwrap_or_default())
    });
    let location = use_location();
    let navigate = use_navigate();
    let auth = expect_context::<AuthContext>();
    let viewer = Signal::derive(move || auth.identity.get().and_then(AuthIdentity::user_id));
    let is_owner = Signal::derive(move || {
        auth.user.with(|account| {
            account.as_ref().is_some_and(|account| {
                account.username.to_lowercase() == username.get().to_lowercase()
            })
        })
    });
    let view_kind = Memo::new(move |_| tournament_view_from_path(&location.pathname.get()));
    let section = Memo::new(move |_| match view_kind.get() {
        TournamentView::Finished => ProfileTournamentsSection::Finished,
        TournamentView::Upcoming | TournamentView::Current => ProfileTournamentsSection::Active,
    });
    let page = Memo::new(move |_| match section.get() {
        ProfileTournamentsSection::Finished => parsed_page(location.query.get().get("page")),
        ProfileTournamentsSection::Active => 1,
    });
    let resource = Resource::new(
        move || (username.get(), section.get(), page.get(), viewer.get()),
        move |key| async move {
            let result = get_profile_tournaments(key.0.clone(), key.1, key.2).await;
            (key, result)
        },
    );
    {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            let Some(((name, ProfileTournamentsSection::Finished, requested, _), Ok(loaded))) =
                resource.get()
            else {
                return;
            };
            let still_current = name == username.get_untracked()
                && section.get_untracked() == ProfileTournamentsSection::Finished
                && requested == page.get_untracked();
            if still_current && requested != loaded.page {
                navigate(
                    &tournaments_url(&name, loaded.page),
                    NavigateOptions {
                        replace: true,
                        scroll: false,
                        ..Default::default()
                    },
                );
            }
        });
    }
    let last_loaded = StoredValue::new(None::<(_, ProfileTournamentsPage)>);
    let show_all = RwSignal::new(false);
    Effect::watch(
        move || username.get(),
        move |_, _, _| show_all.set(false),
        false,
    );
    let websocket = expect_context::<WebsocketContext>();
    Effect::watch(
        move || websocket.message.get(),
        move |message, _, _| {
            let Some(ServerResult::Ok(message)) = message else {
                return;
            };
            let ServerMessage::Tournament(update) = message.as_ref() else {
                return;
            };
            let on_page = |id: &TournamentId| {
                last_loaded
                    .with_value(|last| last.as_ref().is_none_or(|(_, page)| may_show(page, id)))
            };
            // These reach only the affected user, so on someone else's profile they matter
            // just for a tournament shown there.
            let personal = match update {
                TournamentUpdate::Joined(id)
                | TournamentUpdate::Declined(id)
                | TournamentUpdate::Invited(id)
                | TournamentUpdate::Uninvited(id)
                | TournamentUpdate::OrganizerInvited(id)
                | TournamentUpdate::OrganizerUninvited(id)
                | TournamentUpdate::OrganizerJoined(id)
                | TournamentUpdate::OrganizerLeft(id, _)
                | TournamentUpdate::Started(id)
                | TournamentUpdate::StartDeferred(id)
                | TournamentUpdate::Finished(id)
                | TournamentUpdate::Left {
                    tournament_id: id, ..
                }
                | TournamentUpdate::StartNeedsEntrants {
                    tournament_id: id, ..
                } => Some(id),
                _ => None,
            };
            let relevant = match update {
                TournamentUpdate::CreationSucceeded(_) => is_owner.get_untracked(),
                TournamentUpdate::Deleted(id)
                | TournamentUpdate::OrganizerInvitationsClosed(id) => on_page(id),
                _ => personal.is_some_and(|id| is_owner.get_untracked() || on_page(id)),
            };
            if relevant {
                resource.refetch();
            }
        },
        false,
    );
    use_websocket_refresh(move || resource.refetch(), false);
    // Lifecycle messages reach only players, so visitors would otherwise keep a stale tab.
    let visibility = use_document_visibility();
    use_interval_fn(
        move || {
            if visibility.get_untracked() == VisibilityState::Visible {
                resource.refetch();
            }
        },
        300_000,
    );
    let scroll_container = NodeRef::<html::Div>::new();
    let on_page_change = Callback::new(move |page: usize| {
        navigate(
            &tournaments_url(&username.get_untracked(), page),
            NavigateOptions {
                scroll: false,
                ..Default::default()
            },
        );
        if let Some(container) = scroll_container.get_untracked() {
            container.set_scroll_top(0);
        }
    });
    let now = use_ticking_now();

    view! {
        <div node_ref=scroll_container class="overflow-y-auto flex-1 min-h-0">
            <div class="mx-auto w-full max-w-5xl">
                <Transition fallback=move || {
                    view! {
                        <div role="status" aria-busy="true">
                            <EmptyState title=move || t_string!(i18n, tournaments.list.loading) />
                        </div>
                    }
                }>
                    <ErrorBoundary fallback=move |_| {
                        view! {
                            <div class="flex flex-col gap-2 items-center">
                                <EmptyState
                                    title=move || t_string!(i18n, tournaments.list.error)
                                    class="w-full"
                                />
                                <button
                                    type="button"
                                    class="ui-button ui-button-secondary ui-button-sm"
                                    on:click=move |_| resource.refetch()
                                >
                                    {t!(i18n, common.retry)}
                                </button>
                            </div>
                        }
                    }>
                        {move || {
                            let _ = i18n.get_locale();
                            let is_owner = is_owner.get();
                            resource
                                .get()
                                .map(|(key, result)| {
                                    match result {
                                        Ok(page) => {
                                            last_loaded.set_value(Some((key, page.clone())));
                                            Ok(page)
                                        }
                                        Err(error) => {
                                            last_loaded
                                                .with_value(|last| {
                                                    last.as_ref()
                                                        .filter(|(loaded, _)| *loaded == key)
                                                        .map(|(_, page)| page.clone())
                                                })
                                                .ok_or(error)
                                        }
                                    }
                                        .map(|page| {
                                            // Labels are rendered to plain strings, so a language switch rebuilds them.
                                            view! {
                                                <ProfileTournamentsContent
                                                    page
                                                    is_owner
                                                    view_kind
                                                    now
                                                    on_page_change
                                                    show_all
                                                />
                                            }
                                        })
                                })
                        }}
                    </ErrorBoundary>
                </Transition>
            </div>
        </div>
    }
}

#[component]
fn ProfileTournamentsContent(
    page: ProfileTournamentsPage,
    is_owner: bool,
    view_kind: Memo<TournamentView>,
    now: Signal<DateTime<Utc>>,
    on_page_change: Callback<usize>,
    show_all: RwSignal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let invitations = page.invitations.unwrap_or_default();
    let pending = i64::try_from(invitations.len()).unwrap_or(i64::MAX);
    let single_invitation =
        StoredValue::new((invitations.len() == 1).then(|| invitations[0].clone()));
    // Keep comparisons outside attributes: leptosfmt strips braces needed around `>`.
    let has_pending = pending > 0;
    let current_page = page.page;
    let finished_total = page.finished_total as usize;
    let section = page.section;
    let show_pagination = section == ProfileTournamentsSection::Finished
        && finished_total > TOURNAMENT_BROWSE_PAGE_SIZE;
    let no_tournaments = page.active_total == 0 && page.finished_total == 0;
    // Rendering the URL's view with the other section's data would flash a false empty state.
    let shown_view = move || match (section, view_kind.get()) {
        (ProfileTournamentsSection::Finished, _) => TournamentView::Finished,
        (ProfileTournamentsSection::Active, TournamentView::Upcoming) => TournamentView::Upcoming,
        (ProfileTournamentsSection::Active, _) => TournamentView::Current,
    };
    let (upcoming, current, finished): (Vec<_>, Vec<_>, _) = match section {
        ProfileTournamentsSection::Active => {
            let (upcoming, current) = page.cards.into_iter().partition(|card| {
                matches!(
                    card.card.summary.progress,
                    TournamentCardProgress::Entrants { .. }
                )
            });
            (upcoming, current, Vec::new())
        }
        ProfileTournamentsSection::Finished => (Vec::new(), Vec::new(), page.cards),
    };
    let organizes =
        |cards: &[ProfileTournamentCard]| is_owner && cards.iter().any(|card| card.role.organizing);
    let organizes_upcoming = organizes(&upcoming);
    let organizes_current = organizes(&current);
    let upcoming = StoredValue::new(upcoming);
    let current = StoredValue::new(current);
    let finished = StoredValue::new(finished);
    let viewer_status = if is_owner {
        ViewerStatusStyle::Owner
    } else {
        ViewerStatusStyle::Visitor
    };

    view! {
        <div class="flex flex-col gap-4 pt-1 pb-4">
            <Show when=move || has_pending>
                <a href="/tournaments/invitations" class=NOTICE_LINK_CLASS>
                    <Icon
                        icon=icondata_ai::AiMailOutlined
                        attr:class="shrink-0 size-4 text-pillbug-teal"
                    />
                    <span class="font-medium">
                        {match single_invitation.get_value() {
                            Some(name) => {
                                Either::Left(
                                    t!(
                                        i18n, profile.tournaments.invited_to_name, name = move || name.clone()
                                    ),
                                )
                            }
                            None => {
                                Either::Right(
                                    t!(
                                        i18n, profile.tournaments.pending_invitations, count = move || pending
                                    ),
                                )
                            }
                        }}
                    </span>
                    <Icon
                        icon=icondata_lu::LuChevronRight
                        attr:class="ml-auto shrink-0 size-4 text-pillbug-teal"
                    />
                </a>
            </Show>
            {if no_tournaments {
                Either::Left(
                    view! {
                        <EmptyState
                            title=move || t_string!(i18n, profile.tournaments.none)
                            action_href="/tournaments"
                            action_label=move || t_string!(i18n, tournaments.view_list)
                        />
                    },
                )
            } else {
                Either::Right(
                    view! {
                        <p class="text-xs text-gray-500 dark:text-gray-400">
                            {t!(i18n, tournaments.list.times_shown_in_your_local_time)}
                        </p>
                        {move || match shown_view() {
                            TournamentView::Upcoming => {
                                Either::Left(
                                    view! {
                                        <TournamentGroup
                                            empty=t_string!(i18n, profile.tournaments.no_upcoming)
                                                .to_string()
                                            cards=upcoming.get_value()
                                            category=TournamentCategory::Upcoming
                                            viewer_status
                                            manage_link=organizes_upcoming
                                            now
                                        />
                                    },
                                )
                            }
                            TournamentView::Current => {
                                Either::Right(
                                    Either::Left(
                                        view! {
                                            <TournamentGroup
                                                empty=t_string!(i18n, profile.tournaments.no_current)
                                                    .to_string()
                                                cards=current.get_value()
                                                category=TournamentCategory::InProgress
                                                viewer_status
                                                manage_link=organizes_current
                                                collapse_after=(CURRENT_ROWS_BEFORE_SHOW_ALL, show_all)
                                                now
                                            />
                                        },
                                    ),
                                )
                            }
                            TournamentView::Finished => {
                                Either::Right(
                                    Either::Right(
                                        view! {
                                            <TournamentGroup
                                                empty=t_string!(i18n, profile.tournaments.no_past)
                                                    .to_string()
                                                cards=finished.get_value()
                                                category=TournamentCategory::Finished
                                                viewer_status
                                                now
                                            />
                                        },
                                    ),
                                )
                            }
                        }}
                        {show_pagination
                            .then(|| {
                                view! {
                                    <TournamentPagination
                                        page=current_page
                                        total=finished_total
                                        on_page_change
                                    />
                                }
                            })}
                    },
                )
            }}
        </div>
    }
}

#[component]
fn TournamentGroup(
    empty: String,
    cards: Vec<ProfileTournamentCard>,
    category: TournamentCategory,
    viewer_status: ViewerStatusStyle,
    #[prop(optional)] manage_link: bool,
    #[prop(optional)] collapse_after: Option<(usize, RwSignal<bool>)>,
    now: Signal<DateTime<Utc>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let on_invitation = Callback::new(|_| ());
    let total = cards.len();
    let collapse = collapse_after.filter(|(limit, _)| total > *limit);
    let visible_count = move || match collapse {
        Some((limit, show_all)) if !show_all.get() => limit,
        _ => total,
    };
    let rows = StoredValue::new(cards);
    view! {
        <section class="flex flex-col gap-2">
            <Show when=move || manage_link>
                <a
                    class="self-start text-sm font-medium hover:underline text-pillbug-teal"
                    href="/tournaments/organize"
                >
                    {t!(i18n, profile.tournaments.manage_organizing)}
                </a>
            </Show>
            {if total == 0 {
                Either::Left(
                    view! {
                        <EmptyState
                            title=empty
                            action_href="/tournaments"
                            action_label=move || t_string!(i18n, tournaments.view_list)
                        />
                    },
                )
            } else {
                Either::Right(
                    view! {
                        <div class="overflow-hidden rounded-lg border divide-y border-black/10 divide-black/10 dark:border-white/10 dark:divide-white/10">
                            {move || {
                                rows.with_value(|cards| {
                                    cards
                                        .iter()
                                        .take(visible_count())
                                        .map(|card| {
                                            let role_label = role_label(card);
                                            let result_label = result_label(card);
                                            let tournament = Signal::stored(card.card.clone());
                                            view! {
                                                <TournamentRow
                                                    tournament
                                                    now
                                                    unavailable=Signal::stored(false)
                                                    invitation_pending=Signal::stored(false)
                                                    on_invitation
                                                    category
                                                    viewer_status
                                                    role_label
                                                    result_label
                                                />
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                })
                            }}
                        </div>
                        {collapse
                            .map(|(_, show_all)| {
                                view! {
                                    <button
                                        type="button"
                                        class="self-center ui-button ui-button-secondary ui-button-sm"
                                        on:click=move |_| {
                                            show_all.update(|expanded| *expanded = !*expanded)
                                        }
                                    >
                                        {move || {
                                            if show_all.get() {
                                                Either::Left(t!(i18n, profile.tournaments.show_fewer))
                                            } else {
                                                Either::Right(
                                                    t!(
                                                        i18n, profile.tournaments.show_all, total = move || total
                                                    ),
                                                )
                                            }
                                        }}
                                    </button>
                                }
                            })}
                    },
                )
            }}
        </section>
    }
}
