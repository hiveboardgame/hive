use crate::{i18n::*, redesign::primitives::field::INPUT_CLASS};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn PasswordField(
    #[prop(into)] label: TextProp,
    #[prop(into)] placeholder: TextProp,
    name: &'static str,
    id: &'static str,
    autocomplete: &'static str,
    value: RwSignal<String>,
    #[prop(into, optional)] on_blur: Option<Callback<()>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let visible = RwSignal::new(false);
    let label = StoredValue::new(label);
    let placeholder = StoredValue::new(placeholder);
    view! {
        <div class="flex flex-col gap-1">
            <label for=id class="type-caption">
                {move || label.with_value(TextProp::get)}
            </label>
            <div class="relative">
                <input
                    id=id
                    name=name
                    type=move || if visible.get() { "text" } else { "password" }
                    autocomplete=autocomplete
                    placeholder=move || placeholder.with_value(TextProp::get)
                    class=format!("{INPUT_CLASS} pr-11")
                    prop:value=value
                    on:input=move |event| value.set(event_target_value(&event))
                    on:blur=move |_| {
                        if let Some(on_blur) = on_blur {
                            on_blur.run(());
                        }
                    }
                />
                <button
                    type="button"
                    class="grid absolute inset-y-0 right-0 place-items-center w-11 rounded-md cursor-pointer outline-none focus-visible:ring-2 text-muted-foreground focus-visible:ring-ring"
                    aria-pressed=move || visible.get().to_string()
                    aria-label=move || {
                        if visible.get() {
                            t_string!(i18n, redesign.settings_page.hide_password)
                        } else {
                            t_string!(i18n, redesign.settings_page.show_password)
                        }
                    }
                    on:click=move |_| visible.update(|v| *v = !*v)
                >
                    <Show
                        when=move || visible.get()
                        fallback=|| view! { <Icon icon=icondata_lu::LuEye attr:class="size-4" /> }
                    >
                        <Icon icon=icondata_lu::LuEyeOff attr:class="size-4" />
                    </Show>
                </button>
            </div>
        </div>
    }
}
