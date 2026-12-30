use crate::{
    components::atoms::rating::{Rating, RatingValue},
    redesign::parts::avatar::Avatar,
};
use hive_lib::Color;
use leptos::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PlayerLabelSize {
    Compact,
    Card,
    #[default]
    Regular,
}

#[component]
pub fn PlayerLabel(
    #[prop(into)] name: String,
    #[prop(into)] rating: RatingValue,
    #[prop(optional)] bot: bool,
    #[prop(optional)] size: PlayerLabelSize,
    #[prop(optional)] align_end: bool,
    /// Gives a long name a second line, where it is what a row is chosen by.
    #[prop(optional)]
    wrap: bool,
    #[prop(optional, into)] note: MaybeProp<String>,
    #[prop(optional, into)] marker: ViewFn,
    /// Sits on the avatar's lower right corner.
    #[prop(optional, into)]
    badge: ViewFn,
) -> impl IntoView {
    let (text_class, avatar_class) = match size {
        PlayerLabelSize::Compact => ("type-small", "size-8"),
        PlayerLabelSize::Card => ("type-small", "size-9"),
        PlayerLabelSize::Regular => ("type-small", "size-10"),
    };
    let class = tw_merge!(
        "flex min-w-0 items-center gap-2",
        if align_end {
            "flex-row-reverse text-right"
        } else {
            ""
        }
    );
    let text = tw_merge!(
        "flex min-w-0 flex-col",
        text_class,
        if align_end {
            "items-end"
        } else {
            "items-start"
        }
    );
    view! {
        <span class=class>
            <span class="flex relative shrink-0">
                <Avatar name=name.clone() bot class=avatar_class />
                <span class="absolute -right-0.5 -bottom-0.5 empty:hidden">{badge.run()}</span>
            </span>
            <span class=text>
                <span class="flex gap-1 items-center max-w-full">
                    <span class=if wrap {
                        "font-medium break-all line-clamp-2"
                    } else {
                        "font-medium truncate"
                    }>{name}</span>
                    {marker.run()}
                </span>
                <span class="max-w-full truncate">
                    <Rating value=rating />
                    {move || {
                        note.get()
                            .map(|note| {
                                match note.chars().next() {
                                    Some('+') => ("ml-1 text-success", note),
                                    Some('-') => ("ml-1 text-red-500", note),
                                    _ => ("", format!(" · {note}")),
                                }
                            })
                            .map(|(class, note)| {
                                // A rating change is coloured; anything else follows a dot.
                                view! { <span class=class>{note}</span> }
                            })
                    }}
                </span>
            </span>
        </span>
    }
}

#[component]
pub fn OnlineDot(#[prop(into)] label: TextProp) -> impl IntoView {
    let label = StoredValue::new(label);
    let text = move || label.with_value(TextProp::get);
    view! {
        <span
            role="img"
            aria-label=text
            title=text
            class="rounded-full size-2 shrink-0 bg-success"
        ></span>
    }
}

#[component]
pub fn ColorDot(color: Color, to_move: bool, #[prop(into)] label: TextProp) -> impl IntoView {
    let label = StoredValue::new(label);
    let text = move || label.with_value(TextProp::get);
    let class = tw_merge!(
        "size-2.5 shrink-0 rounded-full border border-muted-foreground",
        match color {
            Color::White => "bg-white",
            Color::Black => "bg-black",
        },
        if to_move { "ring-2 ring-success" } else { "" }
    );
    view! { <span role="img" aria-label=text title=text class=class></span> }
}
