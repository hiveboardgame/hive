use crate::{
    i18n::*,
    redesign::primitives::{
        button::{Button, ButtonVariant},
        sheet::Sheet,
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn OptionsSheet(
    open: RwSignal<bool>,
    #[prop(into)] title: TextProp,
    #[prop(into)] changed: Signal<bool>,
    #[prop(into)] on_reset: Callback<()>,
    /// For choices that wait for Apply; without it they take effect as made.
    #[prop(optional, into)]
    on_apply: Option<Callback<()>>,
    #[prop(optional, into)] cannot_apply: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Sheet open title close_label=move || t_string!(i18n, common.close)>
            <div class="flex flex-col gap-2 -mt-2">{children()}</div>
            <div class="grid gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    attr:disabled=move || !changed.get()
                    on:click=move |_| on_reset.run(())
                >
                    <Icon icon=icondata_lu::LuRefreshCw attr:class="size-4" />
                    {move || t_string!(i18n, redesign.controls.reset)}
                </Button>
                <Button
                    attr:disabled=move || cannot_apply.get()
                    on:click=move |_| {
                        if let Some(on_apply) = on_apply {
                            on_apply.run(());
                        }
                        open.set(false);
                    }
                >
                    <Icon icon=icondata_lu::LuSave attr:class="size-4" />
                    {move || t_string!(i18n, redesign.controls.apply)}
                </Button>
            </div>
        </Sheet>
    }
}

#[component]
pub fn ChoiceGroup(#[prop(into)] title: TextProp, children: Children) -> impl IntoView {
    let title = StoredValue::new(title);
    let title_text = move || title.with_value(TextProp::get);
    view! {
        <section
            role="group"
            aria-label=title_text
            class="flex flex-col gap-2 pt-2 pb-1 border-b last:border-b-0 border-border"
        >
            <h3 class="px-2 pb-1 uppercase type-micro text-muted-foreground">{title_text}</h3>
            {children()}
        </section>
    }
}
