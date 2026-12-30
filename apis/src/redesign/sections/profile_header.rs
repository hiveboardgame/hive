use crate::{
    components::atoms::{block_toggle_button::BlockToggleButton, profile_link::ProfileLink},
    functions::users::player_profile::get_player_details,
    i18n::*,
    providers::{AuthContext, DirectChallengeOpener},
    redesign::{
        parts::avatar::Avatar,
        primitives::{
            button::{Button, ButtonLink, ButtonVariant},
            chip::{Chip, ChipSize, ChipTone},
        },
        sections::{
            profile_bio::ProfileBio,
            profile_flag::ProfileFlag,
            profile_ratings::ProfileRatings,
        },
    },
    responses::UserResponse,
};
use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn ProfileHeader(user: UserResponse) -> impl IntoView {
    let i18n = use_i18n();
    let auth_user = expect_context::<AuthContext>().user;
    let direct_challenge = expect_context::<DirectChallengeOpener>();
    let user_id = user.uid;
    let is_bot = user.bot;
    let username = StoredValue::new(user.username.clone());
    let details = LocalResource::new(move || get_player_details(user_id));
    let viewing_someone_else = move || {
        auth_user.with(|viewer| {
            viewer
                .as_ref()
                .is_some_and(|viewer| viewer.user.uid != user_id)
        })
    };
    view! {
        <h2 class="-mb-2 type-title text-heading">
            {move || t_string!(i18n, redesign.profile.bio)}
        </h2>
        <section class="flex flex-col gap-2 p-2 rounded-md border border-border bg-card">
            <div class="flex gap-3 items-center">
                <div class="relative shrink-0">
                    <Avatar name=user.username.clone() bot=user.bot class="size-[47px]" />
                    <div class="flex absolute -bottom-1 -right-2">
                        <ProfileFlag user_id details />
                    </div>
                </div>
                <div class="flex flex-col flex-1 gap-0.5 min-w-0">
                    <div class="flex gap-1 items-center min-w-0 type-body">
                        <ProfileLink
                            patreon=user.patreon
                            bot=user.bot
                            chat_muted=user.chat_muted
                            username=user.username.clone()
                            deleted=user.deleted
                            extend_tw_classes="min-w-0 [&>span:first-child]:break-all [&>span:first-child]:whitespace-normal"
                        />
                    </div>
                    <p class="sm:hidden type-caption text-muted-foreground">
                        {move || t_string!(i18n, redesign.profile.location_soon)}
                    </p>
                </div>
                <span class="self-start truncate max-w-28 type-small text-muted-foreground">
                    {format!("@{}", user.username)}
                </span>
            </div>
            <Chip size=ChipSize::Small tone=ChipTone::Highlight class="self-start sm:hidden">
                {move || t_string!(i18n, redesign.profile.offline_soon)}
            </Chip>
            <ProfileBio user_id details />
            <Show when=viewing_someone_else>
                <div class="flex gap-2 justify-end">
                    <Show when=move || !is_bot>
                        <ButtonLink
                            href=format!("/message/dm/{}", username.get_value())
                            variant=ButtonVariant::Outline
                            class="px-3 h-8 type-small"
                        >
                            <Icon icon=icondata_lu::LuMessageCircle attr:class="size-4 shrink-0" />
                            {move || t_string!(i18n, messages.page.message_button)}
                        </ButtonLink>
                    </Show>
                    <Button
                        class="px-3 h-8 type-small"
                        on:click=move |_| direct_challenge.open(username.get_value())
                    >
                        <Icon icon=icondata_ri::RiSwordOthersLine attr:class="size-4 shrink-0" />
                        {move || t_string!(i18n, game.challenge)}
                    </Button>
                    <Show when=move || !is_bot>
                        <BlockToggleButton blocked_user_id=user_id redesigned=true />
                    </Show>
                </div>
            </Show>
        </section>
        <ProfileRatings user />
    }
}
