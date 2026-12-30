use crate::{
    common::{
        password_error_message,
        password_requirements_message,
        use_return_path,
        validate_password,
    },
    functions::accounts::{delete::DeleteAccount, edit::EditAccount},
    i18n::*,
    providers::AuthContext,
    pwa,
    redesign::{
        parts::{
            password_field::PasswordField,
            settings_list::{SettingsGroup, SettingsRow},
        },
        primitives::{
            button::{button_class, ButtonSize, ButtonVariant},
            sheet::Sheet,
        },
    },
    security::csrf::ActionForm,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_icons::Icon;

const GREY: &str = "w-full bg-muted text-foreground hover:bg-background-hover";

#[component]
pub fn AccountRows() -> impl IntoView {
    let i18n = use_i18n();
    let account_action = ServerAction::<EditAccount>::new();
    let delete_action = ServerAction::<DeleteAccount>::new();
    let auth_session = expect_context::<AuthContext>().session_actions();
    let pathname = use_return_path();
    let current_password = RwSignal::new(String::new());
    let new_password = RwSignal::new(String::new());
    let confirm_password = RwSignal::new(String::new());
    let delete_password = RwSignal::new(String::new());
    let changing = RwSignal::new(false);
    let deleting = RwSignal::new(false);

    let password_validation =
        Memo::new(move |_| validate_password(&new_password(), &confirm_password()));
    let password_invalid = move || password_validation.get().is_err();
    let password_blurred = RwSignal::new(false);
    let password_error = move || {
        password_validation
            .get()
            .err()
            .filter(|error| error.is_ready_to_display(password_blurred(), &confirm_password()))
    };

    let form_invalid = move || current_password.with(String::is_empty) || password_invalid();

    let display_account_error = move || {
        account_action
            .value()
            .with(|a| a.as_ref().is_some_and(|v| v.is_err()))
    };
    let display_delete_error = move || {
        delete_action
            .value()
            .with(|a| a.as_ref().is_some_and(|v| v.is_err()))
    };
    let delete_form_invalid = move || delete_password.with(String::is_empty);
    Effect::watch(
        account_action.version(),
        move |_, _, _| {
            if let Some(Ok(account)) = account_action.value().get_untracked() {
                auth_session.accept_same_user_refresh(account);
            }
        },
        false,
    );
    Effect::watch(
        delete_action.version(),
        move |_, _, _| {
            if delete_action
                .value()
                .get_untracked()
                .is_some_and(|result| result.is_ok())
            {
                spawn_local(pwa::clear_local_subscription());
                auth_session.accept_anonymous();
            }
        },
        false,
    );

    view! {
        <SettingsGroup title=move || t_string!(i18n, redesign.settings_page.account)>
            <SettingsRow
                label=move || t_string!(i18n, common.account.change_password)
                icon=icondata_lu::LuKey
                on_press=move |()| changing.set(true)
            />
            <SettingsRow
                label=move || t_string!(i18n, user_config.delete_account.title)
                icon=icondata_lu::LuTrash2
                on_press=move |()| deleting.set(true)
            />
        </SettingsGroup>
        <Sheet
            open=changing
            title=move || t_string!(i18n, common.account.change_password)
            close_label=move || t_string!(i18n, common.close)
        >
            <ActionForm action=account_action attr:class="flex flex-col gap-3">
                <PasswordField
                    label=move || t_string!(i18n, common.current_password)
                    name="password"
                    id="old_password"
                    placeholder=move || {
                        t_string!(i18n, redesign.settings_page.current_password_hint)
                    }
                    autocomplete="current-password"
                    value=current_password
                />
                <PasswordField
                    label=move || t_string!(i18n, common.new_password)
                    name="new_password"
                    id="new_password"
                    placeholder=move || t_string!(i18n, redesign.settings_page.new_password_hint)
                    autocomplete="new-password"
                    value=new_password
                    on_blur=move |()| password_blurred.set(true)
                />
                <p class="type-small text-muted-foreground">
                    {move || password_requirements_message(i18n)}
                </p>
                <PasswordField
                    label=move || t_string!(i18n, common.confirm_password)
                    name="new_password_confirmation"
                    id="confirm_password"
                    placeholder=move || t_string!(i18n, redesign.settings_page.new_password_hint)
                    autocomplete="new-password"
                    value=confirm_password
                />
                <Show when=move || password_error().is_some() && !new_password().is_empty()>
                    <p role="alert" class="text-red-600 dark:text-red-400 type-small">
                        {move || password_error().map(|error| password_error_message(i18n, error))}
                    </p>
                </Show>
                <input type="hidden" name="pathname" value=pathname />
                <button
                    type="submit"
                    disabled=form_invalid
                    class=button_class(ButtonVariant::Primary, ButtonSize::Default, GREY)
                >
                    <Icon icon=icondata_lu::LuKey attr:class="size-4" />
                    {move || t_string!(i18n, common.account.change_password)}
                </button>
                <Show when=display_account_error>
                    <p role="alert" class="text-red-600 dark:text-red-400 type-small">
                        {move || t_string!(i18n, common.account.password_update_failed)}
                    </p>
                </Show>
            </ActionForm>
        </Sheet>
        <Sheet
            open=deleting
            title=move || t_string!(i18n, user_config.delete_account.title)
            close_label=move || t_string!(i18n, common.close)
        >
            <p class="type-small text-muted-foreground">
                {move || t_string!(i18n, user_config.delete_account.description)}
            </p>
            <ActionForm action=delete_action attr:class="flex flex-col gap-3">
                <PasswordField
                    label=move || t_string!(i18n, common.current_password)
                    name="password"
                    id="delete_password"
                    placeholder=move || {
                        t_string!(i18n, redesign.settings_page.current_password_hint)
                    }
                    autocomplete="current-password"
                    value=delete_password
                />
                <button
                    type="submit"
                    disabled=delete_form_invalid
                    class=button_class(ButtonVariant::Primary, ButtonSize::Default, GREY)
                >
                    <Icon icon=icondata_lu::LuTrash2 attr:class="size-4" />
                    {move || t_string!(i18n, user_config.delete_account.button)}
                </button>
                <Show when=display_delete_error>
                    <p role="alert" class="text-red-600 dark:text-red-400 type-small">
                        {move || t_string!(i18n, user_config.delete_account.error)}
                    </p>
                </Show>
            </ActionForm>
        </Sheet>
    }
}
