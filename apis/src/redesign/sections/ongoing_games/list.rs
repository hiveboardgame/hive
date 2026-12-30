use super::{
    card::OngoingGameCard,
    options::{ordered_games, OngoingSort},
    sort_sheet::OngoingSortSheet,
};
use crate::{
    hooks::ongoing_games::use_ongoing_games,
    i18n::*,
    providers::AuthContext,
    redesign::{
        parts::{list_controls::ListControls, titled_section::TitledSection},
        primitives::{
            chip::{Chip, ChipSize},
            scroller::Scroller,
            skeleton::Skeleton,
        },
    },
};
use leptos::prelude::*;
use leptos_use::use_interval;

#[component]
pub fn OngoingGames(#[prop(optional, into)] class: String) -> impl IntoView {
    let i18n = use_i18n();
    let ongoing = use_ongoing_games();
    let user = expect_context::<AuthContext>().user;
    let user_id = Signal::derive(move || user.with(|user| user.as_ref().map(|user| user.id)));
    let sort = RwSignal::new(OngoingSort::default());
    let sort_open = RwSignal::new(false);
    let sorted = Signal::derive(move || sort.get() != OngoingSort::default());
    let list = Memo::new(move |_| {
        let user_id = user_id.get();
        ongoing.with(|ongoing| ordered_games(ongoing.games(), user_id, &sort.get()))
    });
    let is_empty = Memo::new(move |_| list.with(Vec::is_empty));
    let is_loading = Memo::new(move |_| ongoing.with(|ongoing| !ongoing.is_loaded()));
    let tick = use_interval(1000).counter;
    view! {
        <Show when=move || user_id.get().is_some() && (is_loading.get() || !is_empty.get())>
            <TitledSection
                class=class.clone()
                title=move || t_string!(i18n, redesign.sections.ongoing_games)
                badges=move || {
                    let count = list.with(Vec::len);
                    (count > 0).then(|| view! { <Chip size=ChipSize::Small>{count}</Chip> })
                }
                actions=move || {
                    view! {
                        <ListControls on_sort=move |()| sort_open.set(true) filtered=false sorted />
                    }
                }
            >
                <Show
                    when=move || !is_empty.get()
                    fallback=|| view! { <Skeleton class="size-[300px]" /> }
                >
                    <Scroller
                        previous_label=move || t_string!(i18n, common.previous)
                        next_label=move || t_string!(i18n, common.next)
                    >
                        <For
                            each=move || list.get()
                            key=|game| (game.game_id.clone(), game.updated_at)
                            let(game)
                        >
                            <OngoingGameCard game user_id=user_id.get_untracked() tick />
                        </For>
                    </Scroller>
                </Show>
                <OngoingSortSheet open=sort_open sort />
            </TitledSection>
        </Show>
    }
}
