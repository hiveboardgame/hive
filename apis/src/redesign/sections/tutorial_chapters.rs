use crate::{
    components::organisms::tutorial::LessonLinks,
    providers::tutorial::TutorialProgress,
    redesign::{
        layouts::sub_page::SubPage,
        primitives::button::{ButtonLink, ButtonSize},
    },
    tutorial::CHAPTERS,
};
use leptos::prelude::*;

#[component]
pub fn TutorialChapters(progress: TutorialProgress) -> impl IntoView {
    let chapters = CHAPTERS
        .iter()
        .map(|chapter| {
            let done = move || {
                chapter
                    .lessons
                    .iter()
                    .filter(|lesson| progress.is_complete(lesson.id))
                    .count()
            };
            let width = move || format!("width: {}%", done() * 100 / chapter.lessons.len().max(1));
            view! {
                <section class="flex flex-col gap-3 p-4 rounded-md border shadow-md border-border bg-card">
                    <div class="flex gap-2 justify-between items-baseline">
                        <h2 class="type-title text-heading">{chapter.title}</h2>
                        <span class="type-caption text-muted-foreground">
                            {move || format!("{}/{}", done(), chapter.lessons.len())}
                        </span>
                    </div>
                    <div class="overflow-hidden h-1.5 rounded-full bg-muted">
                        <div class="h-full rounded-full bg-primary" style=width></div>
                    </div>
                    <p class="text-xs">{chapter.summary}</p>
                    <div class="flex flex-col">
                        <LessonLinks chapter progress current=Signal::stored("") />
                    </div>
                </section>
            }
        })
        .collect_view();
    view! {
        <SubPage title="Learn Hive" back="/learn">
            <div class="flex flex-col gap-4">
                {chapters}
                {move || {
                    progress
                        .first_incomplete()
                        .map(|id| {
                            view! {
                                <ButtonLink
                                    href=format!("/tutorial?lesson={id}")
                                    size=ButtonSize::Default
                                    class="sticky shadow-lg bottom-[calc(0.75rem+env(safe-area-inset-bottom))]"
                                >
                                    {move || {
                                        if progress.completed_count() == 0 {
                                            "Start learning"
                                        } else {
                                            "Continue"
                                        }
                                    }}
                                </ButtonLink>
                            }
                        })
                }}
            </div>
        </SubPage>
    }
}
