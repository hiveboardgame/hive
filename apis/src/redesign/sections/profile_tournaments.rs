mod card;

use crate::{
    common::{ServerMessage, ServerResult, TournamentUpdate},
    components::molecules::tournament_row::ViewerStatusStyle,
    functions::tournaments::get_profile_tournaments,
    hooks::{arena_clock::use_ticking_now, websocket_refresh::use_websocket_refresh},
    i18n::*,
    pages::profile_view::{tournament_view_from_path, TournamentView},
    providers::{websocket::WebsocketContext, AuthContext, AuthIdentity},
    redesign::{
        parts::page_controls::PageControls,
        primitives::{
            button::{Button, ButtonLink, ButtonVariant},
            skeleton::Skeleton,
        },
    },
    responses::{
        ProfileTournamentCard,
        ProfileTournamentsPage,
        ProfileTournamentsSection,
        TournamentCardProgress,
        TOURNAMENT_BROWSE_PAGE_SIZE,
    },
};
use card::ProfileTournamentItem;
use chrono::{DateTime, Utc};
use leptos::{either::Either, html, prelude::*};
use leptos_icons::Icon;
use leptos_router::{
    components::Outlet,
    hooks::{use_location, use_navigate, use_params},
    params::Params,
    NavigateOptions,
};
use leptos_use::{use_document_visibility, use_interval_fn};
use shared_types::TournamentId;
use web_sys::VisibilityState;

const CURRENT_ROWS_BEFORE_SHOW_ALL: usize = 10;
const EMPTY_CLASS: &str = "flex flex-col gap-3 items-center p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground";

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
    let list = NodeRef::<html::Div>::new();
    let on_page_change = Callback::new(move |page: usize| {
        navigate(
            &tournaments_url(&username.get_untracked(), page),
            NavigateOptions {
                scroll: false,
                ..Default::default()
            },
        );
        if let Some(list) = list.get_untracked() {
            list.scroll_into_view();
        }
    });
    let now = use_ticking_now();

    let tournament_view = move |kind: TournamentView| view_kind.get() == kind;
    let view_link = move |kind: TournamentView, path: &'static str, label: Signal<&'static str>| {
        view! {
            <a
                href=move || format!("/@/{}/{path}", username.get())
                class="flex-1 py-1.5 text-center rounded-md transition-colors outline-none focus-visible:ring-2 no-link-style type-small aria-[current=page]:bg-card aria-[current=page]:font-semibold aria-[current=page]:text-foreground aria-[current=page]:shadow-sm text-muted-foreground focus-visible:ring-ring"
                aria-current=move || tournament_view(kind).then_some("page")
            >
                {label}
            </a>
        }
    };

    view! {
        <div node_ref=list class="flex flex-col gap-3 scroll-mt-20">
            <nav
                aria-label=move || t_string!(i18n, common.tournaments)
                class="flex gap-1 p-1 rounded-lg bg-muted"
            >
                {view_link(
                    TournamentView::Upcoming,
                    "tournaments/upcoming",
                    Signal::derive(move || t_string!(i18n, common.upcoming)),
                )}
                {view_link(
                    TournamentView::Current,
                    "tournaments",
                    Signal::derive(move || t_string!(i18n, profile.tournaments.current)),
                )}
                {view_link(
                    TournamentView::Finished,
                    "tournaments/finished",
                    Signal::derive(move || t_string!(i18n, common.finished)),
                )}
            </nav>
            // Without an outlet the router never writes a child route to the address bar.
            <Outlet />
            <Transition fallback=move || {
                view! {
                    <div role="status" aria-busy="true" class="flex flex-col gap-3">
                        <Skeleton class="w-full h-28" />
                        <Skeleton class="w-full h-28" />
                    </div>
                }
            }>
                <ErrorBoundary fallback=move |_| {
                    view! {
                        <div class=EMPTY_CLASS>
                            <p>{move || t_string!(i18n, tournaments.list.error)}</p>
                            <Button on:click=move |_| {
                                resource.refetch()
                            }>{move || t_string!(i18n, common.retry)}</Button>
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
                                            <TournamentsContent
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
    }
}

#[component]
fn TournamentsContent(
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
    let pages_before_last = finished_total
        .div_ceil(TOURNAMENT_BROWSE_PAGE_SIZE)
        .saturating_sub(1);

    view! {
        <div class="flex flex-col gap-3">
            <Show when=move || has_pending>
                <a
                    href="/tournaments/invitations"
                    class="flex gap-2 items-center p-3 rounded-md border outline-none focus-visible:ring-2 no-link-style type-small border-primary bg-card focus-visible:ring-ring"
                >
                    <Icon icon=icondata_lu::LuMail attr:class="size-4 shrink-0" />
                    <span class="font-semibold">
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
                    <Icon icon=icondata_lu::LuChevronRight attr:class="ml-auto size-4 shrink-0" />
                </a>
            </Show>
            {if no_tournaments {
                Either::Left(
                    view! { <Empty title=move || t_string!(i18n, profile.tournaments.none) /> },
                )
            } else {
                Either::Right(
                    view! {
                        {move || match shown_view() {
                            TournamentView::Upcoming => {
                                view! {
                                    <TournamentGroup
                                        empty=t_string!(i18n, profile.tournaments.no_upcoming)
                                            .to_string()
                                        cards=upcoming.get_value()
                                        viewer_status
                                        manage_link=organizes_upcoming
                                        now
                                    />
                                }
                                    .into_any()
                            }
                            TournamentView::Current => {
                                view! {
                                    <TournamentGroup
                                        empty=t_string!(i18n, profile.tournaments.no_current)
                                            .to_string()
                                        cards=current.get_value()
                                        viewer_status
                                        manage_link=organizes_current
                                        collapse_after=(CURRENT_ROWS_BEFORE_SHOW_ALL, show_all)
                                        now
                                    />
                                }
                                    .into_any()
                            }
                            TournamentView::Finished => {
                                view! {
                                    <TournamentGroup
                                        empty=t_string!(i18n, profile.tournaments.no_past)
                                            .to_string()
                                        cards=finished.get_value()
                                        viewer_status
                                        now
                                    />
                                }
                                    .into_any()
                            }
                        }}
                        {show_pagination
                            .then(|| {
                                view! {
                                    <PageControls
                                        page=Signal::stored(current_page.saturating_sub(1))
                                        last=Signal::stored(pages_before_last)
                                        on_change=Callback::new(move |page: usize| {
                                            on_page_change.run(page + 1)
                                        })
                                    />
                                }
                            })}
                        <p class="type-micro text-muted-foreground">
                            {t!(i18n, tournaments.list.times_shown_in_your_local_time)}
                        </p>
                    },
                )
            }}
        </div>
    }
}

#[component]
fn Empty(#[prop(into)] title: TextProp) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class=EMPTY_CLASS>
            <p>{move || title.get()}</p>
            <ButtonLink href="/tournaments" variant=ButtonVariant::Outline>
                {move || t_string!(i18n, tournaments.view_list)}
            </ButtonLink>
        </div>
    }
}

#[component]
fn TournamentGroup(
    empty: String,
    cards: Vec<ProfileTournamentCard>,
    viewer_status: ViewerStatusStyle,
    #[prop(optional)] manage_link: bool,
    #[prop(optional)] collapse_after: Option<(usize, RwSignal<bool>)>,
    now: Signal<DateTime<Utc>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let total = cards.len();
    let collapse = collapse_after.filter(|(limit, _)| total > *limit);
    let visible_count = move || match collapse {
        Some((limit, show_all)) if !show_all.get() => limit,
        _ => total,
    };
    let rows = StoredValue::new(cards);
    view! {
        <section class="flex flex-col gap-3">
            <Show when=move || manage_link>
                <ButtonLink
                    href="/tournaments/organize"
                    variant=ButtonVariant::Outline
                    class="self-start"
                >
                    {move || t_string!(i18n, profile.tournaments.manage_organizing)}
                </ButtonLink>
            </Show>
            {if total == 0 {
                Either::Left(view! { <Empty title=empty /> })
            } else {
                Either::Right(
                    view! {
                        <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                            {move || {
                                rows.with_value(|cards| {
                                    cards
                                        .iter()
                                        .take(visible_count())
                                        .map(|card| {
                                            view! {
                                                <ProfileTournamentItem
                                                    card=card.clone()
                                                    viewer_status
                                                    now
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
                                    <Button
                                        variant=ButtonVariant::Outline
                                        class="self-center"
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
                                    </Button>
                                }
                            })}
                    },
                )
            }}
        </section>
    }
}
