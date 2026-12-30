use crate::{
    common::{localized_error_message, LinkedText},
    functions::users::player_profile::{ModerateProfileBio, ProfileResource, SaveProfileBio},
    i18n::*,
    providers::AuthContext,
    redesign::primitives::{
        button::{button_class, Button, ButtonSize, ButtonVariant},
        field::TEXTAREA_CLASS,
        sheet::Sheet,
    },
    security::csrf::ActionForm,
};
use leptos::prelude::*;
use leptos_icons::Icon;
use shared_types::{BioModeration, MAX_BIO_LENGTH};
use uuid::Uuid;

#[component]
pub fn ProfileBio(user_id: Uuid, details: ProfileResource) -> impl IntoView {
    let i18n = use_i18n();
    let auth = expect_context::<AuthContext>().user;
    let owner =
        Signal::derive(move || auth.with(|a| a.as_ref().is_some_and(|a| a.user.uid == user_id)));
    let admin = Signal::derive(move || auth.with(|a| a.as_ref().is_some_and(|a| a.user.admin)));
    // A flag change should leave an open bio draft in place.
    let about = Memo::new(move |_| {
        details.with(|result| {
            result.as_ref().map(|result| {
                result
                    .as_ref()
                    .map(|p| (p.bio.clone(), p.bio_restricted))
                    .map_err(|_| ())
            })
        })
    });
    view! {
        {move || {
            about
                .get()
                .map(|result| match result {
                    Ok((bio, restricted)) => {
                        view! {
                            <BioView
                                bio
                                restricted
                                owner
                                admin
                                user_id
                                on_saved=Callback::new(move |()| details.refetch())
                            />
                        }
                            .into_any()
                    }
                    Err(()) => {
                        view! {
                            <p role="alert" class="type-small text-muted-foreground">
                                {move || t_string!(i18n, profile.about.load_error)}
                                <button
                                    type="button"
                                    class="ml-1 underline"
                                    on:click=move |_| details.refetch()
                                >
                                    {move || t_string!(i18n, common.retry)}
                                </button>
                            </p>
                        }
                            .into_any()
                    }
                })
        }}
    }
}

#[component]
fn BioView(
    bio: String,
    restricted: bool,
    owner: Signal<bool>,
    admin: Signal<bool>,
    user_id: Uuid,
    on_saved: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let editing = RwSignal::new(false);
    let moderating = RwSignal::new(false);
    let has_bio = !bio.is_empty();
    let text = StoredValue::new(bio.clone());
    let close = Callback::new(move |()| {
        editing.set(false);
        moderating.set(false);
    });
    view! {
        <Show when=move || has_bio || owner.get() || admin.get()>
            <div class="flex flex-col gap-3">
                <Show when=move || has_bio>
                    <p class="font-normal whitespace-pre-wrap break-words type-small text-foreground">
                        <LinkedText body=text.get_value() />
                    </p>
                </Show>
                <Show when=move || owner.get() && restricted>
                    <p class="type-small text-muted-foreground">
                        {move || t_string!(i18n, profile.about.restricted)}
                    </p>
                </Show>
                <div class="flex flex-wrap gap-2 justify-end empty:hidden">
                    <Show when=move || owner.get() && !restricted>
                        <Button
                            variant=ButtonVariant::Outline
                            class="px-3 h-8 type-small"
                            on:click=move |_| editing.set(true)
                        >
                            <Icon
                                icon=if has_bio {
                                    icondata_lu::LuSquarePen
                                } else {
                                    icondata_lu::LuPlus
                                }
                                attr:class="size-4"
                            />
                            {move || {
                                if has_bio {
                                    t_string!(i18n, redesign.profile.edit)
                                } else {
                                    t_string!(i18n, redesign.profile.add_bio)
                                }
                            }}
                        </Button>
                    </Show>
                    <Show when=move || admin.get()>
                        <Button
                            variant=ButtonVariant::Outline
                            class="px-3 h-8 type-small"
                            on:click=move |_| moderating.set(true)
                        >
                            {move || t_string!(i18n, profile.about.moderate)}
                        </Button>
                    </Show>
                </div>
            </div>
        </Show>
        <Sheet
            open=editing
            title=move || t_string!(i18n, profile.about.title)
            close_label=move || t_string!(i18n, common.close)
        >
            <Show when=move || editing.get()>
                <BioEditor bio=text.get_value() on_saved on_close=close />
            </Show>
        </Sheet>
        <Sheet
            open=moderating
            title=move || t_string!(i18n, profile.about.moderate)
            close_label=move || t_string!(i18n, common.close)
        >
            <Show when=move || moderating.get()>
                <BioModerationForm
                    bio=text.get_value()
                    restricted
                    user_id
                    on_saved
                    on_close=close
                />
            </Show>
        </Sheet>
    }
}

#[component]
fn BioEditor(bio: String, on_saved: Callback<()>, on_close: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let action = ServerAction::<SaveProfileBio>::new();
    let text = RwSignal::new(bio);
    let too_long = move || text.with(|s| s.chars().count() > MAX_BIO_LENGTH);
    Effect::watch(
        action.version(),
        move |_, _, _| {
            if action.value().get_untracked().is_some_and(|r| r.is_ok()) {
                on_close.run(());
                on_saved.run(());
            }
        },
        false,
    );
    view! {
        <ActionForm action attr:class="flex flex-col gap-3 -mt-2">
            <textarea
                name="bio"
                rows="5"
                class=TEXTAREA_CLASS
                aria-label=move || t_string!(i18n, profile.about.title)
                prop:value=text
                on:input=move |e| text.set(event_target_value(&e))
                aria-describedby="bio-help bio-count"
            />
            <p id="bio-help" class="type-small text-muted-foreground">
                {move || t_string!(i18n, profile.about.links_hint)}
            </p>
            <p id="bio-count" class="type-small text-muted-foreground">
                {move || format!("{}/{MAX_BIO_LENGTH}", text.with(|s| s.chars().count()))}
            </p>
            <Show when=too_long>
                <p role="alert" class="type-small">
                    {move || t_string!(i18n, profile.about.too_long)}
                </p>
            </Show>
            {move || {
                action
                    .value()
                    .get()
                    .and_then(Result::err)
                    .map(|e| {
                        view! {
                            <p role="alert" class="type-small">
                                {localized_error_message(i18n, &e.to_string())}
                            </p>
                        }
                    })
            }}
            <div class="flex gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    class="flex-1"
                    on:click=move |_| on_close.run(())
                >
                    {move || t_string!(i18n, common.cancel)}
                </Button>
                <button
                    type="submit"
                    class=button_class(ButtonVariant::Primary, ButtonSize::Default, "flex-1")
                    disabled=move || action.pending().get() || too_long()
                >
                    {move || t_string!(i18n, common.save)}
                </button>
            </div>
        </ActionForm>
    }
}

#[component]
fn BioModerationForm(
    bio: String,
    restricted: bool,
    user_id: Uuid,
    on_saved: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let action = ServerAction::<ModerateProfileBio>::new();
    let moderate = move |operation| {
        action.dispatch(ModerateProfileBio { user_id, operation });
    };
    let text = RwSignal::new(bio);
    Effect::watch(
        action.version(),
        move |_, _, _| {
            if action.value().get_untracked().is_some_and(|r| r.is_ok()) {
                on_close.run(());
                on_saved.run(());
            }
        },
        false,
    );
    view! {
        <div class="flex flex-col gap-3 -mt-2">
            <p class="type-small text-muted-foreground">
                {move || t_string!(i18n, profile.about.moderation_help)}
            </p>
            <textarea
                rows="5"
                class=TEXTAREA_CLASS
                aria-label=move || t_string!(i18n, profile.about.replacement)
                prop:value=text
                on:input=move |e| text.set(event_target_value(&e))
            />
            <p class="type-small text-muted-foreground">
                {move || format!("{}/{MAX_BIO_LENGTH}", text.with(|s| s.chars().count()))}
            </p>
            {move || {
                action
                    .value()
                    .get()
                    .and_then(Result::err)
                    .map(|e| {
                        view! {
                            <p role="alert" class="type-small">
                                {localized_error_message(i18n, &e.to_string())}
                            </p>
                        }
                    })
            }}
            <fieldset disabled=move || action.pending().get() class="grid grid-cols-2 gap-2">
                <Button
                    class="col-span-2"
                    on:click=move |_| moderate(BioModeration::Replace(text.get_untracked()))
                    attr:disabled=move || text.with(|s| s.chars().count() > MAX_BIO_LENGTH)
                >
                    {move || t_string!(i18n, common.save)}
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    on:click=move |_| moderate(BioModeration::Clear)
                >
                    {move || t_string!(i18n, profile.about.clear)}
                </Button>
                <Show
                    when=move || !restricted
                    fallback=move || {
                        view! {
                            <Button
                                variant=ButtonVariant::Outline
                                on:click=move |_| moderate(BioModeration::Reinstate)
                            >
                                {move || t_string!(i18n, profile.about.reinstate)}
                            </Button>
                        }
                    }
                >
                    <Button
                        variant=ButtonVariant::Outline
                        class="text-red-500 dark:text-red-400"
                        on:click=move |_| moderate(BioModeration::Restrict)
                    >
                        {move || t_string!(i18n, profile.about.restrict)}
                    </Button>
                </Show>
            </fieldset>
        </div>
    }
}
