use leptos::prelude::*;
use tw_merge::tw_merge;

// Listed in full so that Tailwind finds them.
const BACKGROUNDS: [&str; 8] = [
    "bg-(--hg-avatar-1)",
    "bg-(--hg-avatar-2)",
    "bg-(--hg-avatar-3)",
    "bg-(--hg-avatar-4)",
    "bg-(--hg-avatar-5)",
    "bg-(--hg-avatar-6)",
    "bg-(--hg-avatar-7)",
    "bg-(--hg-avatar-8)",
];

fn background_for(name: &str) -> &'static str {
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    BACKGROUNDS[(hash % BACKGROUNDS.len() as u64) as usize]
}

/// A plain face, the same for everyone, on a colour picked by name. Bots get a robot head.
#[component]
pub fn Avatar(
    #[prop(into)] name: String,
    #[prop(optional)] bot: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = tw_merge!("block size-8 shrink-0 overflow-hidden rounded-full", class);
    let background = background_for(&name);
    view! {
        <span class=format!("{class} {background}") aria-hidden="true">
            <svg viewBox="0 0 40 40" class="size-full text-(--hg-avatar-face)">
                <path fill="currentColor" d="M5 40c1-9 7-13 15-13s14 4 15 13z" />
                {if bot {
                    view! {
                        <path stroke="currentColor" stroke-width="2" d="M20 10V6" />
                        <circle fill="currentColor" cx="20" cy="5.5" r="2" />
                        <rect fill="currentColor" x="10.5" y="9.5" width="19" height="15" rx="3" />
                        <rect x="14.5" y="14" width="3" height="3" fill="var(--hg-avatar-ink)" />
                        <rect x="22.5" y="14" width="3" height="3" fill="var(--hg-avatar-ink)" />
                        <rect x="16" y="20" width="8" height="1.6" fill="var(--hg-avatar-ink)" />
                    }
                        .into_any()
                } else {
                    view! {
                        <circle fill="currentColor" cx="20" cy="16" r="9.5" />
                        <circle cx="16.5" cy="15" r="1.4" fill="var(--hg-avatar-ink)" />
                        <circle cx="23.5" cy="15" r="1.4" fill="var(--hg-avatar-ink)" />
                        <path
                            stroke="var(--hg-avatar-ink)"
                            stroke-width="1.5"
                            stroke-linecap="round"
                            d="M17 20h6"
                        />
                    }
                        .into_any()
                }}
            </svg>
        </span>
    }
}
