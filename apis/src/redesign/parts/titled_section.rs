use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn TitledSection(
    #[prop(into)] title: TextProp,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] actions: ViewFn,
    /// Shown right after the title.
    #[prop(optional, into)]
    badges: ViewFn,
    children: Children,
) -> impl IntoView {
    let title = StoredValue::new(title);
    let title_text = move || title.with_value(TextProp::get);
    view! {
        <section class=tw_merge!("flex min-w-0 flex-col gap-3", class) aria-label=title_text>
            <div class="flex gap-2 justify-between items-center">
                <div class="flex gap-1.5 items-center mr-auto min-w-0">
                    <h2 class="flex items-center pl-[3px] min-h-8 type-title text-heading">
                        {title_text}
                    </h2>
                    {move || badges.run()}
                </div>
                {move || actions.run()}
            </div>
            {children()}
        </section>
    }
}
