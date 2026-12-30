use crate::{
    common::{focus_after_render, localized_error_message, EXTRA_FLAGS, FLAG_CODES},
    functions::users::player_profile::{ProfileResource, SetProfileFlag},
    i18n::*,
    providers::AuthContext,
    redesign::{
        parts::flag_art::FlagArt,
        primitives::{
            button::{button_class, Button, ButtonSize, ButtonVariant},
            field::INPUT_CLASS,
            sheet::Sheet,
        },
    },
};
use leptos::prelude::*;
use leptos_icons::Icon;
use uuid::Uuid;

const COLUMNS: usize = 6;

fn region_names(locale: Locale) -> impl Fn(&str) -> String {
    use web_sys::js_sys::{
        Array,
        Intl::{DisplayNames, DisplayNamesOptions, DisplayNamesType},
    };

    let options = DisplayNamesOptions::new();
    options.set_type(DisplayNamesType::Region);
    let locales = Array::of1(&locale.to_string().into());
    let names = DisplayNames::new(&locales, &options);
    move |code| {
        names
            .of(code)
            .map(String::from)
            .unwrap_or_else(|| code.to_owned())
    }
}

// The extras get a row of their own above the countries, so up and down have to
// skip the empty cells at the end of it.
fn vertical_neighbour(index: usize, extras: usize, count: usize, down: bool) -> usize {
    let gap = if extras == 0 {
        0
    } else {
        COLUMNS - extras % COLUMNS
    } % COLUMNS;
    let cell = if index < extras { index } else { index + gap };
    let target = if down {
        cell + COLUMNS
    } else if cell >= COLUMNS {
        cell - COLUMNS
    } else {
        cell
    };
    let next = if target < extras {
        target
    } else if target < extras + gap {
        extras - 1
    } else {
        target - gap
    };
    next.min(count.saturating_sub(1))
}

#[component]
pub fn ProfileFlag(user_id: Uuid, details: ProfileResource) -> impl IntoView {
    let i18n = use_i18n();
    let identity = expect_context::<AuthContext>().identity;
    let can_edit = move || {
        identity.get().and_then(|viewer| viewer.user_id()) == Some(user_id)
            && details.with(|result| matches!(result, Some(Ok(_))))
    };
    let flag = Memo::new(move |_| details.with(|r| r.as_ref()?.as_ref().ok()?.flag.clone()));
    let action = ServerAction::<SetProfileFlag>::new();
    let open = RwSignal::new(false);
    let highlighted = RwSignal::new(String::new());
    let active = RwSignal::new(0usize);
    let mounted = ArcRwSignal::new(true);
    let focus_guard = StoredValue::new(mounted.clone());
    on_cleanup({
        let mounted = mounted.clone();
        move || mounted.set(false)
    });
    Effect::new(move |_| {
        if open.get() {
            focus_after_render("#profile-flag-search".into(), mounted.clone());
        }
    });
    let search = RwSignal::new(String::new());

    Effect::watch(
        action.version(),
        move |_, _, _| {
            if let Some(Ok(value)) = action.value().get_untracked() {
                details.update(|result| {
                    if let Some(Ok(profile)) = result {
                        profile.flag = value;
                    }
                });
                open.set(false);
                focus_after_render("#profile-flag".into(), focus_guard.get_value());
                search.set(String::new());
            }
        },
        false,
    );

    let flag_name = move |code: &str| match code {
        "rainbow" => t_string!(i18n, redesign.flag.rainbow).to_string(),
        "transgender" => t_string!(i18n, redesign.flag.transgender).to_string(),
        "black" => t_string!(i18n, redesign.flag.black).to_string(),
        "pirate" => t_string!(i18n, redesign.flag.pirate).to_string(),
        "chequered" => t_string!(i18n, redesign.flag.chequered).to_string(),
        _ => region_names(i18n.get_locale())(code),
    };
    let name = Memo::new(move |_| flag.get().map(|code| flag_name(&code)));
    let art = move || flag.get().map(|code| view! { <FlagArt code /> });
    let options = Memo::new(move |_| {
        let name = region_names(i18n.get_locale());
        let mut countries: Vec<_> = FLAG_CODES.iter().map(|&code| (code, name(code))).collect();
        countries.sort_by(|a, b| a.1.cmp(&b.1));
        let extras = EXTRA_FLAGS.iter().map(|&code| (code, flag_name(code)));
        extras.chain(countries).collect::<Vec<_>>()
    });
    let filtered = Memo::new(move |_| {
        let query = search.get().trim().to_lowercase();
        options.with(|flags| {
            flags
                .iter()
                .filter(|(code, name)| {
                    code.to_ascii_lowercase().contains(&query)
                        || name.to_lowercase().contains(&query)
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let extras_shown = Memo::new(move |_| {
        filtered.with(|flags| {
            flags
                .iter()
                .filter(|(code, _)| EXTRA_FLAGS.contains(code))
                .count()
        })
    });
    let pending = move || action.pending().get();

    view! {
        <Show
            when=can_edit
            fallback=move || {
                view! {
                    <span class="text-lg" title=name>
                        {art}
                    </span>
                }
            }
        >
            <button
                type="button"
                id="profile-flag"
                class=button_class(
                    ButtonVariant::Outline,
                    ButtonSize::Icon,
                    "size-6 overflow-hidden rounded-full bg-card text-sm",
                )
                aria-haspopup="dialog"
                aria-label=move || {
                    let current = name
                        .get()
                        .unwrap_or_else(|| t_string!(i18n, profile.flag.none).to_string());
                    format!("{}: {current}", t_string!(i18n, profile.flag.choose))
                }
                on:click=move |_| open.set(true)
            >
                {move || match art() {
                    Some(art) => art.into_any(),
                    None => {
                        view! {
                            <Icon
                                icon=icondata_lu::LuGlobe
                                attr:class="size-5 text-muted-foreground"
                            />
                        }
                            .into_any()
                    }
                }}
            </button>
            <Sheet
                open
                title=move || t_string!(i18n, profile.flag.choose)
                close_label=move || t_string!(i18n, common.close)
            >
                <Show when=move || open.get()>
                    <div class="flex flex-col gap-3 -mt-2">
                        <input
                            id="profile-flag-search"
                            type="search"
                            class=INPUT_CLASS
                            aria-label=move || t_string!(i18n, profile.flag.search)
                            placeholder=move || t_string!(i18n, profile.flag.search)
                            on:keydown=move |event| {
                                if event.key() == "ArrowDown" {
                                    event.prevent_default();
                                    focus_after_render(
                                        "#profile-flag-option-0".into(),
                                        focus_guard.get_value(),
                                    );
                                }
                            }
                            prop:value=search
                            on:input=move |event| {
                                search.set(event_target_value(&event));
                                active.set(0);
                                highlighted.set(String::new());
                            }
                        />
                        <Show when=move || flag.with(Option::is_some)>
                            <Button
                                variant=ButtonVariant::Outline
                                class="w-full"
                                attr:disabled=pending
                                on:click=move |_| {
                                    action.dispatch(SetProfileFlag { flag: None });
                                }
                            >
                                <Icon icon=icondata_lu::LuX attr:class="size-4" />
                                {move || t_string!(i18n, redesign.flag.remove)}
                            </Button>
                        </Show>
                        <div class="grid overflow-y-auto grid-cols-6 gap-1 min-h-0 max-h-[40dvh]">
                            <ForEnumerate
                                each=move || filtered.get()
                                key=|item| item.clone()
                                children=move |index, (code, name)| {
                                    let name = StoredValue::new(name);
                                    view! {
                                        <button
                                            id=move || format!("profile-flag-option-{}", index.get())
                                            tabindex=move || {
                                                if active.get() == index.get() { 0 } else { -1 }
                                            }
                                            on:focus=move |_| {
                                                active.set(index.get_untracked());
                                                highlighted.set(name.get_value());
                                            }
                                            on:keydown=move |event| {
                                                let count = filtered.with_untracked(Vec::len);
                                                let index = index.get_untracked();
                                                let next = match event.key().as_str() {
                                                    "ArrowRight" => {
                                                        Some((index + 1).min(count.saturating_sub(1)))
                                                    }
                                                    "ArrowLeft" => Some(index.saturating_sub(1)),
                                                    "ArrowDown" | "ArrowUp" => {
                                                        Some(
                                                            vertical_neighbour(
                                                                index,
                                                                extras_shown.get_untracked(),
                                                                count,
                                                                event.key() == "ArrowDown",
                                                            ),
                                                        )
                                                    }
                                                    "Home" => Some(0),
                                                    "End" => Some(count.saturating_sub(1)),
                                                    _ => None,
                                                };
                                                if let Some(next) = next {
                                                    event.prevent_default();
                                                    focus_after_render(
                                                        format!("#profile-flag-option-{next}"),
                                                        focus_guard.get_value(),
                                                    );
                                                }
                                            }
                                            type="button"
                                            class="grid place-items-center h-11 text-xl rounded-md transition-colors cursor-pointer outline-none focus-visible:ring-2 disabled:opacity-50 aria-pressed:bg-muted hover:bg-background-hover focus-visible:ring-ring"
                                            class:col-start-1=move || index.get() == extras_shown.get()
                                            on:pointerenter=move |_| highlighted.set(name.get_value())
                                            title=name.get_value()
                                            aria-label=name.get_value()
                                            aria-pressed=move || {
                                                flag.with(|flag| flag.as_deref() == Some(code)).to_string()
                                            }
                                            disabled=pending
                                            on:click=move |_| {
                                                action
                                                    .dispatch(SetProfileFlag {
                                                        flag: Some(code.into()),
                                                    });
                                            }
                                        >
                                            <FlagArt code=code.to_string() />
                                        </button>
                                    }
                                }
                            />
                        </div>
                        <p
                            role="status"
                            aria-live="polite"
                            class="min-h-5 type-small text-muted-foreground"
                        >
                            {highlighted}
                        </p>
                        {move || {
                            action
                                .value()
                                .get()
                                .and_then(Result::err)
                                .map(|err| {
                                    view! {
                                        <p role="alert" class="type-small">
                                            {localized_error_message(i18n, &err.to_string())}
                                        </p>
                                    }
                                })
                        }}
                    </div>
                </Show>
            </Sheet>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::vertical_neighbour;

    #[test]
    fn up_and_down_stay_in_their_column_across_the_extras_row() {
        assert_eq!(vertical_neighbour(0, 5, 20, true), 5);
        assert_eq!(vertical_neighbour(5, 5, 20, false), 0);
        assert_eq!(vertical_neighbour(10, 5, 20, false), 4);
        assert_eq!(vertical_neighbour(3, 0, 20, true), 9);
        assert_eq!(vertical_neighbour(3, 0, 20, false), 3);
        assert_eq!(vertical_neighbour(18, 5, 20, true), 19);
    }
}
