use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn MaskIcon(#[prop(into)] src: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let class = tw_merge!("inline-block size-4 shrink-0 bg-current", class);
    let style = format!(
        "mask: url({src}) center / contain no-repeat; -webkit-mask: url({src}) center / contain no-repeat;"
    );
    view! { <span aria-hidden="true" class=class style=style></span> }
}
