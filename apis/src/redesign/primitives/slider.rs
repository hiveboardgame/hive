use leptos::prelude::*;

#[component]
pub fn Slider(
    #[prop(into)] value: Signal<i32>,
    #[prop(into)] on_change: Callback<i32>,
    min: i32,
    max: i32,
    step: i32,
    #[prop(into)] label: TextProp,
) -> impl IntoView {
    view! {
        <input
            type="range"
            class="ui-range"
            min=min
            max=max
            step=step
            aria-label=move || label.get()
            prop:value=move || value.get()
            on:input=move |event| {
                if let Ok(new) = event_target_value(&event).parse() {
                    on_change.run(new);
                }
            }
        />
    }
}

/// Two thumbs on one track; neither passes the other.
#[component]
pub fn RangeSlider(
    #[prop(into)] lower: Signal<i32>,
    #[prop(into)] upper: Signal<i32>,
    #[prop(into)] on_lower: Callback<i32>,
    #[prop(into)] on_upper: Callback<i32>,
    min: i32,
    max: i32,
    step: i32,
    #[prop(into)] lower_label: TextProp,
    #[prop(into)] upper_label: TextProp,
) -> impl IntoView {
    let percent = move |value: i32| f64::from(value - min) * 100.0 / f64::from(max - min);
    let input = move |value: Signal<i32>, on_change: Callback<i32>, label: TextProp| {
        view! {
            <input
                type="range"
                class="hg-range-thumb"
                min=min
                max=max
                step=step
                aria-label=move || label.get()
                prop:value=move || value.get()
                on:input=move |event| {
                    if let Ok(new) = event_target_value(&event).parse() {
                        on_change.run(new);
                    }
                }
            />
        }
    };
    view! {
        <div class="relative h-[18px]">
            <span class="absolute inset-x-0 h-2 rounded-full top-[5px] bg-muted"></span>
            <span
                class="absolute h-2 bg-white rounded-full top-[5px]"
                style:left=move || format!("{}%", percent(lower.get()))
                style:right=move || format!("{}%", 100.0 - percent(upper.get()))
            ></span>
            {input(lower, on_lower, lower_label)}
            {input(upper, on_upper, upper_label)}
        </div>
    }
}
