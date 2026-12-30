use crate::{
    components::{
        atoms::login_button::LoginButton,
        organisms::{
            darkmode_toggle::{DarkModeToggle, DarkModeToggleVariant},
            dropdowns::locale::LocaleDropdown,
        },
    },
    hooks::reload_on_new_release::UpdateAvailable,
    i18n::*,
    providers::AuthContext,
    redesign::{primitives::mask_icon::MaskIcon, sections::account_menu::AccountMenu},
};
use leptos::{either::Either, prelude::*};

#[component]
pub fn AppHeader() -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>();
    let update_available = expect_context::<UpdateAvailable>().0;
    view! {
        <header
            data-app-header
            class="w-full pt-[env(safe-area-inset-top)] bg-card shadow-[0_4px_8px_rgb(0_0_0/0.25)]"
        >
            <div class="flex gap-2 justify-between items-center px-3 mx-auto w-full max-w-6xl h-[60px]">
                <a href="/" class="no-link-style" aria-label=move || t_string!(i18n, header.home)>
                    <MaskIcon
                        src="/assets/redesign/hive-wordmark.svg"
                        class="h-9 w-[61px] text-logo"
                    />
                </a>
                <div class="flex items-center min-w-0 h-10">
                    {move || match auth.user.get() {
                        Some(user) => {
                            Either::Left(
                                view! { <AccountMenu username=user.username update_available /> },
                            )
                        }
                        None => {
                            Either::Right(
                                view! {
                                    <LocaleDropdown />
                                    <DarkModeToggle variant=DarkModeToggleVariant::Header />
                                    <LoginButton class="ui-header-login-button no-link-style" />
                                },
                            )
                        }
                    }}
                </div>
            </div>
        </header>
    }
}
