use super::{
    challenge_entry::{challenge_entries, ChallengeEntry},
    challenge_sheet::ChallengeSheet,
    options::{shown_entries, ChallengeSort},
    row::OpenChallengeRow,
    sort_sheet::ChallengeSortSheet,
};
use crate::{
    i18n::*,
    providers::{challenges::ChallengeStateSignal, online_users::OnlineUsersSignal, AuthContext},
    redesign::{
        parts::{
            filter_sheet::FilterSheet,
            list_controls::ListControls,
            list_filter::ListFilter,
            page_controls::PageControls,
            titled_section::TitledSection,
        },
        primitives::skeleton::Skeleton,
    },
};
use leptos::prelude::*;
use shared_types::ChallengeId;

const PER_PAGE: usize = 5;

#[component]
pub fn OpenChallenges(#[prop(optional, into)] class: String) -> impl IntoView {
    let i18n = use_i18n();
    let challenges = expect_context::<ChallengeStateSignal>();
    let online_users = expect_context::<OnlineUsersSignal>().signal;
    let user = expect_context::<AuthContext>().user;
    let page = RwSignal::new(0usize);
    let selected = RwSignal::new(None::<ChallengeId>);
    let filter = RwSignal::new(ListFilter::default());
    let sort = RwSignal::new(ChallengeSort::default());
    let filter_open = RwSignal::new(false);
    let sort_open = RwSignal::new(false);
    let all_entries = Memo::new(move |_| {
        let viewer = user.with(|user| user.as_ref().map(|user| user.id));
        challenges.signal.with(|challenges| {
            online_users.with(|online_users| challenge_entries(challenges, online_users, viewer))
        })
    });
    let selected_entry = Memo::new(move |_| {
        let id = selected.get()?;
        all_entries.with(|entries| entries.iter().find(|entry| entry.contains(&id)).cloned())
    });
    let entries = Memo::new(move |_| {
        all_entries.with(|entries| shown_entries(entries, &filter.get(), &sort.get()))
    });
    Effect::watch(
        move || (filter.get(), sort.get()),
        move |_, _, _| page.set(0),
        false,
    );
    let filtered = Signal::derive(move || filter.get() != ListFilter::default());
    let sorted = Signal::derive(move || sort.get() != ChallengeSort::default());
    let last_page =
        Memo::new(move |_| entries.with(|entries| entries.len().saturating_sub(1) / PER_PAGE));
    Effect::new(move |_| {
        let last_page = last_page.get();
        if page.get_untracked() > last_page {
            page.set(last_page);
        }
    });
    let rows = move || {
        entries.with(|entries| {
            entries
                .iter()
                .skip(page.get() * PER_PAGE)
                .take(PER_PAGE)
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let is_empty = Memo::new(move |_| entries.with(Vec::is_empty));
    view! {
        <TitledSection
            class
            title=move || t_string!(i18n, redesign.sections.open_challenges)
            actions=move || {
                view! {
                    <ListControls
                        on_filter=move |()| filter_open.set(true)
                        on_sort=move |()| sort_open.set(true)
                        filtered
                        sorted
                    />
                }
            }
        >
            <div class="flex flex-col gap-2">
                <For each=rows key=ChallengeEntry::key let(entry)>
                    <OpenChallengeRow entry selected />
                </For>
                <Show when=move || is_empty.get()>
                    <Show
                        when=move || challenges.loaded.get()
                        fallback=|| {
                            (0..PER_PAGE)
                                .map(|_| view! { <Skeleton class="h-[52px]" /> })
                                .collect_view()
                        }
                    >
                        <p class="p-4 text-center rounded-md border border-dashed border-border type-small text-muted-foreground">
                            {move || {
                                if all_entries.with(Vec::is_empty) {
                                    t_string!(i18n, redesign.empty.open_challenges)
                                } else {
                                    t_string!(i18n, redesign.empty.filtered)
                                }
                            }}
                        </p>
                    </Show>
                </Show>
            </div>
            <Show when=move || last_page.get() != 0>
                <PageControls
                    page
                    last=last_page
                    on_change=Callback::new(move |next| page.set(next))
                />
            </Show>
            <ChallengeSheet entry=selected_entry selected />
            <FilterSheet open=filter_open filter />
            <ChallengeSortSheet open=sort_open sort />
        </TitledSection>
    }
}
