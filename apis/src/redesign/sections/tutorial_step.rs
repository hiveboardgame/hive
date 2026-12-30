use crate::{
    components::organisms::tutorial::{feedback_line, paragraph, tutorial_prompt},
    providers::tutorial::TutorialContext,
    redesign::primitives::button::{button_class, ButtonSize, ButtonVariant},
    tutorial::{find_lesson, lesson_count, lessons, neighbours, Lesson, Session},
};
use leptos::{html, prelude::*};
use leptos_icons::Icon;
use leptos_router::hooks::use_navigate;

/// The card docked under the board: what to do now, and the way through the lessons.
/// The tutorial is English only.
#[component]
pub fn TutorialStep(#[prop(into)] lesson_id: Signal<&'static str>) -> impl IntoView {
    let tutorial = expect_context::<TutorialContext>();
    let lesson = move || find_lesson(lesson_id.get());
    let text_only = move || lesson().is_some_and(Lesson::is_text_only);
    let title = move || lesson().map_or("", |lesson| lesson.title);
    let counter = move || {
        let id = lesson_id.get();
        let index = lessons().position(|lesson| lesson.id == id).unwrap_or(0);
        format!("{}/{}", index + 1, lesson_count())
    };
    let intro = move || {
        lesson()
            .map(|lesson| lesson.intro)
            .unwrap_or_default()
            .iter()
            .copied()
            .map(paragraph)
            .collect_view()
    };
    let session = tutorial.session;
    let finished =
        move || session.with(|session| session.as_ref().is_some_and(Session::is_finished));
    let prompt = move || session.with(|session| session.as_ref().and_then(Session::prompt));
    let outro = move || lesson().map_or("", |lesson| lesson.outro);
    let completion_tip = move || {
        session.with(|session| {
            session
                .as_ref()
                .and_then(Session::current_step)
                .map_or("", |step| step.completion_tip)
        })
    };
    let written_moves =
        move || session.with(|session| session.as_ref().and_then(Session::written_moves));
    let waits_for_continue = move || {
        !text_only()
            && session.with(|session| session.as_ref().is_some_and(Session::awaits_continue))
    };
    let continue_label = move || {
        session.with(|session| session.as_ref().map_or("Continue", Session::continue_label))
    };
    let needs_retry =
        move || session.with(|session| session.as_ref().is_some_and(Session::needs_retry));
    let restartable = move || !text_only() && session.with(Option::is_some);
    let previous = move || neighbours(lesson_id.get()).0.map(|lesson| lesson.id);
    let next_href = move || {
        neighbours(lesson_id.get()).1.map_or_else(
            || "/learn".to_string(),
            |next| format!("/tutorial?lesson={}", next.id),
        )
    };
    let next_label = move || {
        if neighbours(lesson_id.get()).1.is_some() {
            "Next"
        } else {
            "Finish"
        }
    };
    let navigate = StoredValue::new_local(use_navigate());
    let read_and_go = move |_| {
        tutorial.progress.complete(lesson_id.get_untracked());
        let href = untrack(next_href);
        navigate.with_value(|navigate| navigate(&href, Default::default()));
    };

    let body = NodeRef::<html::Div>::new();
    // A new lesson reads from the top; a new message within it has to be on screen.
    Effect::watch(
        move || {
            (
                lesson_id.get(),
                prompt(),
                feedback_line(tutorial).map(|(_, text)| text),
            )
        },
        move |current, previous, _| {
            let same_lesson = previous.is_some_and(|previous| previous.0 == current.0);
            request_animation_frame(move || {
                if let Some(body) = body.get_untracked() {
                    body.set_scroll_top(if same_lesson { body.scroll_height() } else { 0 });
                }
            });
        },
        false,
    );

    let primary = button_class(ButtonVariant::Primary, ButtonSize::Default, "no-link-style");
    let quiet = button_class(
        ButtonVariant::Primary,
        ButtonSize::Default,
        "bg-transparent text-foreground no-link-style hover:bg-muted",
    );
    let primary = StoredValue::new(primary);
    let quiet = StoredValue::new(quiet);

    view! {
        <section
            aria-label="Lesson instructions"
            class=move || {
                let height = if text_only() { "grow" } else { "shrink-0 h-[40%]" };
                format!(
                    "flex flex-col gap-3 p-4 m-2 min-h-0 rounded-md border shadow-md border-border bg-card font-body text-foreground {height}",
                )
            }
        >
            <div class="flex gap-2 items-center shrink-0">
                <h1 class="min-w-0 grow type-title text-heading">{title}</h1>
                <span class="shrink-0 type-caption text-muted-foreground">{counter}</span>
            </div>
            <div
                node_ref=body
                class="flex overflow-y-auto overscroll-contain flex-col gap-2 min-h-0 text-xs leading-4 grow"
            >
                {intro}
                <ShowLet some=move || tutorial.load_error.get() let:error>
                    <p role="status">{error}</p>
                </ShowLet>
                <Show when=move || {
                    finished() && !outro().is_empty()
                }>{move || paragraph(outro())}</Show>
                <ShowLet some=prompt let:prompt>
                    <div class="font-semibold">{tutorial_prompt(prompt)}</div>
                </ShowLet>
                <ShowLet some=move || feedback_line(tutorial) let:feedback>
                    <div class=format!("font-semibold {}", feedback.0) role="status">
                        {tutorial_prompt(&feedback.1)}
                    </div>
                </ShowLet>
                <Show when=move || finished() && !completion_tip().is_empty()>
                    <div>{move || tutorial_prompt(completion_tip())}</div>
                </Show>
                <ShowLet some=written_moves let:moves>
                    <ol class="pl-6 font-mono list-decimal">
                        {moves
                            .into_iter()
                            .map(|written| view! { <li>{written}</li> })
                            .collect_view()}
                    </ol>
                </ShowLet>
            </div>
            <div class="flex gap-2 justify-end items-center shrink-0">
                <Show when=restartable>
                    <button
                        type="button"
                        aria-label="Restart lesson"
                        title="Restart lesson"
                        class="flex justify-center items-center mr-auto rounded-md size-10 hover:bg-muted"
                        on:click=move |_| {
                            if let Some(lesson) = lesson() {
                                tutorial.load(lesson);
                            }
                        }
                    >
                        <Icon icon=icondata_lu::LuRotateCcw attr:class="size-4" />
                    </button>
                </Show>
                {move || match previous() {
                    Some(id) => {
                        view! {
                            <a href=format!("/tutorial?lesson={id}") class=quiet.get_value()>
                                "Previous"
                            </a>
                        }
                    }
                    None => {
                        view! {
                            <a href="/learn" class=quiet.get_value()>
                                "Skip guide"
                            </a>
                        }
                    }
                }}
                {move || {
                    if needs_retry() {
                        view! {
                            <button
                                type="button"
                                class=primary.get_value()
                                on:click=move |_| tutorial.try_again()
                            >
                                "Try again"
                            </button>
                        }
                            .into_any()
                    } else if waits_for_continue() {
                        view! {
                            <button
                                type="button"
                                class=primary.get_value()
                                on:click=move |_| tutorial.advance()
                            >
                                {continue_label}
                            </button>
                        }
                            .into_any()
                    } else if text_only() {
                        view! {
                            <button type="button" class=primary.get_value() on:click=read_and_go>
                                {next_label}
                            </button>
                        }
                            .into_any()
                    } else {
                        let class = if finished() { primary } else { quiet };
                        view! {
                            <a href=next_href class=class.get_value()>
                                {next_label}
                            </a>
                        }
                            .into_any()
                    }
                }}
            </div>
        </section>
    }
}
