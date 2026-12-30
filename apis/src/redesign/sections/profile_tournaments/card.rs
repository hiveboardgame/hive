use crate::{
    common::{
        auth_page_url,
        format_tournament_clock,
        tournament_format_label,
        TournamentClockStyle,
    },
    components::molecules::tournament_row::{
        entrants_text,
        lifecycle_text,
        public_entry_text,
        viewer_note,
        ViewerNote,
        ViewerStatusStyle,
    },
    i18n::*,
    providers::AuthContext,
    redesign::primitives::chip::{Chip, ChipSize},
    responses::{ProfileTournamentCard, ProfileTournamentResult, TournamentCardProgress},
};
use chrono::{DateTime, Utc};
use leptos::{either::Either, prelude::*};
use shared_types::tournament::Format;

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
pub fn ProfileTournamentItem(
    card: ProfileTournamentCard,
    viewer_status: ViewerStatusStyle,
    now: Signal<DateTime<Utc>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>();
    let viewer = auth.identity.get_untracked();
    let role = role_label(&card);
    let result = result_label(&card);
    let tournament = StoredValue::new(card.card);
    let href = StoredValue::new(
        tournament.with_value(|card| format!("/tournament/{}", card.tournament_id.0)),
    );
    let kind = tournament.with_value(|card| {
        let format = tournament_format_label(i18n, card.summary.format);
        match card.summary.primary_clock {
            Some(clock) => format!(
                "{format} · {}",
                format_tournament_clock(i18n, clock, TournamentClockStyle::Compact)
            ),
            None => format.to_string(),
        }
    });
    let lifecycle = Memo::new(move |_| {
        let (status, detail) = tournament.with_value(|card| lifecycle_text(card, now.get()));
        if detail.is_empty() {
            status
        } else {
            format!("{status} · {detail}")
        }
    });
    let entry = tournament.with_value(public_entry_text);
    let entrants = tournament.with_value(entrants_text);
    let players = if entry.is_empty() {
        entrants
    } else {
        format!("{entrants} · {entry}")
    };
    let note = move || {
        if auth.identity.get() != viewer {
            return None;
        }
        tournament.with_value(|card| {
            if viewer_status == ViewerStatusStyle::Visitor
                && matches!(card.summary.progress, TournamentCardProgress::Complete)
            {
                return None;
            }
            let full = card.summary.format != Format::Arena
                && card
                    .seats
                    .is_some_and(|capacity| i64::from(card.players) >= i64::from(capacity));
            viewer_note(
                card.summary.access,
                card.summary.restrictions.invite_only,
                full,
                viewer_status,
            )
        })
    };
    let organizer_invited = tournament.with_value(|card| card.organizer_invited);
    let name = tournament.with_value(|card| card.name.clone());
    view! {
        <article class="flex relative flex-col gap-1.5 p-3 min-w-0 rounded-md border transition-colors border-border bg-card hover:bg-background-hover">
            <div class="flex gap-2 justify-between items-start">
                <h3 class="min-w-0 break-words type-title">{name.clone()}</h3>
                {result.map(|result| view! { <Chip size=ChipSize::Small>{result}</Chip> })}
            </div>
            <p class="type-small text-muted-foreground">{kind}</p>
            <p class="tabular-nums type-small">{lifecycle}</p>
            <p class="type-micro text-muted-foreground">{players}</p>
            <div class="flex flex-wrap gap-1.5 items-center empty:hidden">
                {role.map(|role| view! { <Chip size=ChipSize::Small>{role}</Chip> })}
                {move || {
                    note()
                        .map(|note| match note {
                            ViewerNote::Text(label) | ViewerNote::Invited(label) => {
                                Either::Left(view! { <Chip size=ChipSize::Small>{label}</Chip> })
                            }
                            ViewerNote::Login(label) => {
                                Either::Right(
                                    view! {
                                        <a
                                            class="relative z-20 underline type-small text-foreground"
                                            href=auth_page_url("/login", &href.get_value())
                                        >
                                            {label}
                                        </a>
                                    },
                                )
                            }
                        })
                }}
                {organizer_invited
                    .then(|| {
                        view! {
                            <Chip size=ChipSize::Small>
                                {move || t_string!(i18n, tournaments.ui.organizer_invitation)}
                            </Chip>
                        }
                    })}
            </div>
            <a
                class="absolute inset-0 z-10 rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring"
                href=href.get_value()
                aria-label=name
            ></a>
        </article>
    }
}
