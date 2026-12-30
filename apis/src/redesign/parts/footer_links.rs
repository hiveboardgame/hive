use crate::common::render_text_prop;
use leptos::prelude::*;

#[component]
pub fn FooterLinks(#[prop(into)] title: TextProp, children: Children) -> impl IntoView {
    view! {
        <div class="grid gap-1 content-start">
            <h3 class="font-semibold type-small text-heading">{render_text_prop(title)}</h3>
            <div class="flex flex-col items-start">{children()}</div>
        </div>
    }
}

#[component]
pub fn FooterLink(#[prop(into)] href: String, children: Children) -> impl IntoView {
    // Files under /assets are not app routes, so the router must leave them alone.
    let external = href.starts_with("https://") || href.starts_with("/assets/");
    view! {
        <a
            href=href.clone()
            class="inline-flex items-center py-1.5 rounded-sm transition-colors outline-none focus-visible:ring-2 no-link-style type-small text-muted-foreground hover:text-foreground focus-visible:ring-ring"
            rel=external.then_some("external noopener")
            target=external.then_some("_blank")
        >
            {children()}
        </a>
    }
}
