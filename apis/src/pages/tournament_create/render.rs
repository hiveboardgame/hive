use super::{TournamentCreate, TournamentCreateChooser, TournamentCreationKind};
use leptos::prelude::*;

pub(in crate::pages) fn render_tournament_creation(
    kind: Option<TournamentCreationKind>,
) -> AnyView {
    match kind {
        Some(kind) => view! { <TournamentCreate kind /> }.into_any(),
        None => view! { <TournamentCreateChooser /> }.into_any(),
    }
}
