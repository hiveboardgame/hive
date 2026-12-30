use super::{
    card::LiveGameCard,
    options::{is_whc, shown_live_games, LiveSort},
    sort_sheet::LiveSortSheet,
};
use crate::{
    common::TvInterest,
    i18n::*,
    providers::{games::GamesSignal, websocket::use_tv_subscription},
    redesign::{
        parts::{
            filter_sheet::FilterSheet,
            list_controls::ListControls,
            list_filter::ListFilter,
            titled_section::TitledSection,
        },
        primitives::{
            chip::{Chip, ChipSize, ChipTone},
            scroller::Scroller,
        },
    },
};
use leptos::prelude::*;

#[component]
pub fn LiveGames(#[prop(optional, into)] class: String) -> impl IntoView {
    let i18n = use_i18n();
    let games = expect_context::<GamesSignal>();
    use_tv_subscription(TvInterest::Lobby);
    let filter = RwSignal::new(ListFilter::default());
    let sort = RwSignal::new(LiveSort::default());
    let filter_open = RwSignal::new(false);
    let sort_open = RwSignal::new(false);
    let any_live = Memo::new(move |_| {
        games
            .live
            .with(|live| live.live_games.values().any(|game| !game.finished))
    });
    let list = Memo::new(move |_| {
        games.live.with(|live| {
            shown_live_games(
                live.live_games.values().cloned(),
                &filter.get(),
                &sort.get(),
            )
        })
    });
    let counts = Memo::new(move |_| {
        games.live.with(|live| {
            let running = live.live_games.values().filter(|game| !game.finished);
            running.fold((0_usize, 0_usize), |(whc, all), game| {
                (whc + usize::from(is_whc(game)), all + 1)
            })
        })
    });
    let is_empty = Memo::new(move |_| list.with(Vec::is_empty));
    let filtered = Signal::derive(move || filter.get() != ListFilter::default());
    let sorted = Signal::derive(move || sort.get() != LiveSort::default());
    view! {
        <Show when=move || any_live.get()>
            <TitledSection
                class=class.clone()
                title=move || t_string!(i18n, redesign.sections.live_games)
                badges=move || {
                    let (whc, all) = counts.get();
                    view! {
                        {(whc > 0)
                            .then(|| {
                                view! {
                                    <Chip size=ChipSize::Small tone=ChipTone::Highlight>
                                        <span title=move || {
                                            t_string!(i18n, redesign.live.whc_count)
                                        }>{whc}</span>
                                    </Chip>
                                }
                            })}
                        <Chip size=ChipSize::Small>
                            <span title=move || {
                                t_string!(i18n, redesign.live.live_count)
                            }>{all}</span>
                        </Chip>
                    }
                }
                actions=move || {
                    if counts.get().0 > 0 && !filtered.get() {
                        // The championship view only sorts, unless a filter is still on.
                        view! {
                            <ListControls on_sort=move |()| sort_open.set(true) filtered sorted />
                        }
                            .into_any()
                    } else {
                        view! {
                            <ListControls
                                on_filter=move |()| filter_open.set(true)
                                on_sort=move |()| sort_open.set(true)
                                filtered
                                sorted
                            />
                        }
                            .into_any()
                    }
                }
            >
                <Show
                    when=move || !is_empty.get()
                    fallback=move || {
                        view! {
                            <p class="p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground">
                                {move || t_string!(i18n, redesign.empty.filtered_games)}
                            </p>
                        }
                    }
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
                            <LiveGameCard game />
                        </For>
                    </Scroller>
                </Show>
                <FilterSheet open=filter_open filter with_pairing=true />
                <LiveSortSheet open=sort_open sort />
            </TitledSection>
        </Show>
    }
}
