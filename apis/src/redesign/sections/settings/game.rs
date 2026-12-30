use crate::{
    common::{AnimationSpeed, MoveConfirm},
    functions::accounts::edit::EditTakeback,
    i18n::*,
    providers::{config::ConfigOpts, AuthContext, Config},
    redesign::{
        parts::{
            settings_list::{SettingsGroup, SettingsLink, SettingsRow, SettingsSwitch},
            speed_icon::SpeedIcon,
        },
        primitives::{
            button::{button_class, Button, ButtonSize, ButtonVariant},
            segmented::{Segment, Segmented},
            sheet::Sheet,
        },
    },
    security::csrf::ActionForm,
};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::{GameSpeed, Takeback};
use std::collections::HashMap;

const SPEEDS: [GameSpeed; 6] = [
    GameSpeed::Bullet,
    GameSpeed::Blitz,
    GameSpeed::Rapid,
    GameSpeed::Classic,
    GameSpeed::Correspondence,
    GameSpeed::Untimed,
];

#[component]
pub fn GameRows() -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    let change = move |apply: &dyn Fn(&mut ConfigOpts)| {
        set_cookie.update(|cookie| {
            if let Some(cookie) = cookie {
                apply(cookie);
            }
        });
    };
    let confirming = RwSignal::new(false);
    let takebacks = RwSignal::new(false);
    let animating = RwSignal::new(false);
    view! {
        <SettingsGroup title=move || t_string!(i18n, redesign.settings_page.game)>
            <SettingsSwitch
                label=move || t_string!(i18n, redesign.settings_page.auto_confirm)
                note=Signal::derive(move || Some(t_string!(i18n, redesign.soon).to_string()))
                checked=false
                disabled=true
                on_change=move |_: bool| {}
            />
            <SettingsSwitch
                label=move || t_string!(i18n, user_config.preselect)
                checked=Signal::derive(move || config.with(|c| c.allow_preselect))
                on_change=move |on| change(&|c| c.allow_preselect = on)
            />
            <SettingsSwitch
                label=move || t_string!(i18n, user_config.premove)
                checked=Signal::derive(move || config.with(|c| c.allow_premove))
                on_change=move |on| change(&|c| c.allow_premove = on)
            />
            <SettingsSwitch
                label=move || t_string!(i18n, user_config.drag_and_drop)
                checked=Signal::derive(move || config.with(|c| c.drag_and_drop))
                on_change=move |on| change(&|c| c.drag_and_drop = on)
            />
            <SettingsRow
                label=move || t_string!(i18n, redesign.settings_page.move_confirm)
                on_press=move |()| confirming.set(true)
            />
            <SettingsRow
                label=move || t_string!(i18n, redesign.settings_page.takebacks)
                on_press=move |()| takebacks.set(true)
            />
            <SettingsSwitch
                label=move || t_string!(i18n, redesign.settings_page.sound)
                checked=Signal::derive(move || config.with(|c| c.prefers_sound))
                on_change=move |on| change(&|c| c.prefers_sound = on)
            />
            <SettingsRow
                label=move || t_string!(i18n, redesign.settings_page.animations)
                on_press=move |()| animating.set(true)
            />
            <SettingsLink
                label=move || t_string!(i18n, redesign.settings_page.theme)
                href="/config?view=theme"
            />
        </SettingsGroup>
        <Sheet
            open=confirming
            title=move || t_string!(i18n, redesign.settings_page.move_confirm)
            close_label=move || t_string!(i18n, common.close)
        >
            <ConfirmForm open=confirming />
        </Sheet>
        <Sheet
            open=takebacks
            title=move || t_string!(i18n, redesign.settings_page.takebacks)
            close_label=move || t_string!(i18n, common.close)
        >
            <TakebackForm open=takebacks />
        </Sheet>
        <Sheet
            open=animating
            title=move || t_string!(i18n, redesign.settings_page.animations)
            close_label=move || t_string!(i18n, common.close)
        >
            <div class="grid gap-2">
                {AnimationSpeed::all()
                    .into_iter()
                    .map(|speed| {
                        view! {
                            <Button
                                variant=ButtonVariant::Outline
                                class="aria-pressed:bg-muted"
                                attr:aria-pressed=move || {
                                    config.with(|c| c.animation_speed == speed).to_string()
                                }
                                on:click=move |_| {
                                    change(&|c| c.animation_speed = speed);
                                    animating.set(false);
                                }
                            >
                                {move || match speed {
                                    AnimationSpeed::Off => {
                                        t_string!(i18n, user_config.animation_speed_off)
                                    }
                                    AnimationSpeed::Slow => {
                                        t_string!(i18n, user_config.animation_speed_slow)
                                    }
                                    AnimationSpeed::Normal => {
                                        t_string!(i18n, user_config.animation_speed_normal)
                                    }
                                    AnimationSpeed::Fast => {
                                        t_string!(i18n, user_config.animation_speed_fast)
                                    }
                                    AnimationSpeed::UltraFast => {
                                        t_string!(i18n, user_config.animation_speed_ultra_fast)
                                    }
                                }}
                            </Button>
                        }
                    })
                    .collect_view()}
            </div>
        </Sheet>
    }
}

/// Choices are collected here and only saved by Apply.
#[component]
fn ConfirmForm(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let Config(config, set_cookie) = expect_context();
    let draft = RwSignal::new(HashMap::<GameSpeed, MoveConfirm>::new());
    let chosen = move |speed: GameSpeed| {
        draft
            .with(|draft| draft.get(&speed).cloned())
            .or_else(|| config.with(|c| c.confirm_mode.get(&speed).cloned()))
    };
    view! {
        <div class="flex flex-col gap-2">
            {SPEEDS
                .into_iter()
                .map(|speed| {
                    let name = move || match speed {
                        GameSpeed::Bullet => t_string!(i18n, game.speeds.bullet),
                        GameSpeed::Blitz => t_string!(i18n, game.speeds.blitz),
                        GameSpeed::Rapid => t_string!(i18n, game.speeds.rapid),
                        GameSpeed::Classic => t_string!(i18n, game.speeds.classic),
                        GameSpeed::Correspondence => t_string!(i18n, game.speeds.correspondence),
                        _ => t_string!(i18n, game.speeds.untimed),
                    };
                    let option = move |mode: MoveConfirm, icon: icondata_core::Icon| {
                        let mode = StoredValue::new(mode);
                        view! {
                            <Segment
                                selected=Signal::derive(move || {
                                    chosen(speed) == Some(mode.get_value())
                                })
                                on_select=move |()| {
                                    draft
                                        .update(|draft| {
                                            draft.insert(speed, mode.get_value());
                                        })
                                }
                                label=move || match mode.get_value() {
                                    MoveConfirm::Clock => {
                                        t_string!(i18n, user_config.click_on_your_clock)
                                    }
                                    MoveConfirm::Double => t_string!(i18n, user_config.double_click),
                                    MoveConfirm::Single => t_string!(i18n, user_config.single_click),
                                }
                            >
                                {(mode.get_value() == MoveConfirm::Double)
                                    .then_some(view! { <span class="type-small">"x2"</span> })}
                                <Icon icon attr:class="size-4" />
                            </Segment>
                        }
                    };
                    view! {
                        <div class="flex gap-2 justify-between items-center">
                            <span class="flex flex-1 gap-2 items-center px-2 h-8 rounded-md border border-border type-small">
                                <SpeedIcon speed class="size-4" />
                                {name}
                            </span>
                            <Segmented label=name>
                                {option(MoveConfirm::Single, icondata_tb::TbHandFingerOutline)}
                                {option(MoveConfirm::Double, icondata_tb::TbHandFingerOutline)}
                                {option(MoveConfirm::Clock, icondata_bi::BiStopwatchRegular)}
                            </Segmented>
                        </div>
                    }
                })
                .collect_view()}
            <Button on:click=move |_| {
                set_cookie
                    .update(|cookie| {
                        if let Some(cookie) = cookie {
                            cookie.confirm_mode.extend(draft.get_untracked());
                        }
                    });
                open.set(false);
            }>
                <Icon icon=icondata_lu::LuSave attr:class="size-4" />
                {move || t_string!(i18n, redesign.settings_page.apply)}
            </Button>
        </div>
    }
}

#[component]
fn TakebackForm(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let action = ServerAction::<EditTakeback>::new();
    let auth_context = expect_context::<AuthContext>();
    let user = auth_context.user;
    let draft = RwSignal::new(None::<Takeback>);
    let chosen = move || {
        draft
            .get()
            .or_else(|| user.with(|u| u.as_ref().map(|u| u.user.takeback.clone())))
    };
    Effect::watch(
        action.version(),
        move |_, _, _| {
            if action
                .value()
                .get_untracked()
                .is_some_and(|result| result.is_ok())
            {
                auth_context.refresh_account();
                open.set(false);
            }
        },
        false,
    );
    let option = move |takeback: Takeback| {
        let takeback = StoredValue::new(takeback);
        view! {
            <Segment
                selected=Signal::derive(move || chosen() == Some(takeback.get_value()))
                on_select=move |()| draft.set(Some(takeback.get_value()))
                label=move || match takeback.get_value() {
                    Takeback::Always => t_string!(i18n, user_config.allow_takeback_buttons.always),
                    Takeback::CasualOnly => {
                        t_string!(i18n, user_config.allow_takeback_buttons.casual_only)
                    }
                    Takeback::Never => t_string!(i18n, user_config.allow_takeback_buttons.never),
                }
            >
                {move || match takeback.get_value() {
                    Takeback::Always => t_string!(i18n, user_config.allow_takeback_buttons.always),
                    Takeback::CasualOnly => {
                        t_string!(i18n, user_config.allow_takeback_buttons.casual_only)
                    }
                    Takeback::Never => t_string!(i18n, user_config.allow_takeback_buttons.never),
                }}
            </Segment>
        }
    };
    view! {
        <ActionForm action=action attr:class="flex flex-col gap-3">
            <p class="type-small text-muted-foreground">
                {move || {
                    t_string!(
                        i18n, user_config.settings.if_either_player_has_takebacks_disabled_game_controls_will
                    )
                }}
            </p>
            <input
                type="hidden"
                name="takeback"
                value=move || match chosen() {
                    Some(Takeback::CasualOnly) => "CasualOnly",
                    Some(Takeback::Never) => "Never",
                    _ => "Always",
                }
            />
            <div class="flex justify-center">
                <Segmented label=move || {
                    t_string!(i18n, redesign.settings_page.takebacks)
                }>
                    {option(Takeback::Always)} {option(Takeback::CasualOnly)}
                    {option(Takeback::Never)}
                </Segmented>
            </div>
            <button
                type="submit"
                class=button_class(ButtonVariant::Primary, ButtonSize::Default, "w-full")
            >
                <Icon icon=icondata_lu::LuSave attr:class="size-4" />
                {move || t_string!(i18n, redesign.settings_page.apply)}
            </button>
        </ActionForm>
    }
}
