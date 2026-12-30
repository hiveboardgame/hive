use crate::{
    components::{
        molecules::live_timer::LiveTimer,
        organisms::{
            board::Board,
            reserve::{Alignment, Reserve},
            tutorial::TutorialGameControls,
        },
    },
    hiveground::HivegroundInteraction,
    providers::{
        game_state::{GameStateStore, GameStateStoreFields},
        tutorial::TutorialContext,
    },
    redesign::{parts::avatar::Avatar, primitives::float_button::FLOAT_BUTTON_CLASS},
    tutorial::{find_lesson, Lesson},
};
use hive_lib::{Board as HiveBoard, Color};
use leptos::prelude::*;
use leptos_icons::Icon;

/// The lesson's board, laid out like the phone game screen: it fills the space
/// above the card and the reserves float over it.
#[component]
pub fn TutorialBoard(
    #[prop(into)] lesson_id: Signal<&'static str>,
    learner: Signal<Color>,
    interaction: HivegroundInteraction,
    history_board: Memo<HiveBoard>,
    /// Shown instead of the board by lessons that have none.
    #[prop(into)]
    placeholder: ViewFn,
) -> impl IntoView {
    let tutorial = expect_context::<TutorialContext>();
    let placeholder = StoredValue::new(placeholder);
    let lesson = move || find_lesson(lesson_id.get());
    let opponent = Signal::derive(move || learner.get().opposite_color());
    let text_only = move || lesson().is_some_and(Lesson::is_text_only);
    let has_board =
        move || tutorial.session.with(Option::is_some) && lesson().is_some_and(Lesson::has_board);
    let reserves = move || {
        has_board()
            && lesson().is_some_and(|lesson| !lesson.uses_blank_tiles() && lesson.guide().is_none())
    };
    let clocked = move || lesson().is_some_and(|lesson| lesson.clock().is_some());
    let controls = move || clocked() || lesson_id.get() == "online.controls";
    let state = expect_context::<GameStateStore>().state();
    let opponent_to_move =
        move || clocked() && state.with(|state| state.turn_color) == opponent.get();
    // Kept clear of the floating bars, so the hive is never under them.
    let board_area = move || {
        let top = match (has_board(), controls()) {
            (true, true) => "top-[6.75rem]",
            (true, false) => "top-[3.5rem]",
            (false, _) => "top-0",
        };
        let bottom = match (reserves(), clocked()) {
            (true, true) => "bottom-[8.25rem]",
            (true, false) => "bottom-[5rem]",
            (false, _) => "bottom-0",
        };
        format!("flex absolute inset-x-0 {top} {bottom}")
    };

    view! {
        <div class=move || {
            let height = if text_only() { "h-14 shrink-0" } else { "grow" };
            format!("relative min-h-0 hg-board-screen font-body text-foreground {height}")
        }>
            <Show when=move || !text_only()>
                <div class=board_area>
                    <Show when=has_board fallback=move || placeholder.with_value(ViewFn::run)>
                        <Board
                            interaction
                            history_board
                            fit_on=tutorial.generation
                            fit_options=Signal::stored((0.9, 20.0))
                        />
                    </Show>
                </div>
            </Show>
            <div class="flex absolute inset-x-2 z-20 flex-col gap-2 pointer-events-none top-[calc(0.5rem+env(safe-area-inset-top))]">
                <div class="flex gap-2 items-start">
                    <a
                        href="/tutorial"
                        class=format!("{FLOAT_BUTTON_CLASS} no-link-style pointer-events-auto")
                        aria-label="All lessons"
                    >
                        <Icon icon=icondata_lu::LuChevronLeft attr:class="size-6" />
                    </a>
                    // A stand-in opponent, the tutor, so that a lesson looks like a real game.
                    <Show when=has_board>
                        <div class="flex overflow-hidden flex-1 items-center min-w-0 h-11 rounded-xl pointer-events-auto glass">
                            <Avatar name="Tutor" class="rounded-r-none rounded-l-xl size-[42px]" />
                            <span
                                class="flex flex-col justify-center px-1 h-[42px] min-w-[85px]"
                                class=("bg-(--hg-turn)", opponent_to_move)
                                class=("text-white", opponent_to_move)
                            >
                                <span class="type-small">"Tutor"</span>
                                <span class="flex gap-1 justify-between items-baseline">
                                    <span class="opacity-70 type-small">"1500?"</span>
                                    <span class="text-base tabular-nums leading-5 font-heading">
                                        <Clock side=opponent timed=Signal::derive(clocked) />
                                    </span>
                                </span>
                            </span>
                            <div class="flex-1 min-w-0 h-full">
                                <Show when=reserves>
                                    <Reserve
                                        alignment=Alignment::Overlapped
                                        color=opponent
                                        interaction
                                        history_board
                                    />
                                </Show>
                            </div>
                        </div>
                    </Show>
                </div>
                <Show when=controls>
                    <div class="flex self-end w-48 rounded-xl pointer-events-auto glass">
                        <TutorialGameControls />
                    </div>
                </Show>
            </div>
            <Show when=reserves>
                <div class="flex absolute bottom-0 inset-x-2 z-20 flex-col gap-2 items-start pointer-events-none">
                    <Show when=clocked>
                        <div class="flex gap-2 items-center pr-3.5 pl-1 h-11 rounded-3xl pointer-events-auto glass">
                            <Avatar name="You" class="size-9" />
                            <span class="text-2xl font-semibold tabular-nums leading-7 font-heading">
                                <Clock side=learner timed=Signal::derive(clocked) />
                            </span>
                        </div>
                    </Show>
                    <div class="flex justify-center p-0.5 w-full rounded-xl pointer-events-auto h-[4.5rem] glass">
                        <Reserve
                            alignment=Alignment::FixedRow
                            color=learner
                            interaction
                            history_board
                        />
                    </div>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn Clock(side: Signal<Color>, timed: Signal<bool>) -> impl IntoView {
    view! {
        <Show
            when=move || timed.get()
            fallback=|| view! { <Icon icon=icondata_bi::BiInfiniteRegular attr:class="size-5" /> }
        >
            <span class="[&>div]:!px-1 [&>div]:rounded-md [&>div]:!font-heading [&>div]:!text-[length:inherit] [&>div]:!resize-none">
                <LiveTimer side compact=true />
            </span>
        </Show>
    }
}
