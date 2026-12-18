pub mod account;
pub mod admin;
pub mod admin_push_metrics;
pub mod admin_telemetry;
pub mod analysis;
pub mod archive;
pub mod challenge_bot;
pub mod challenge_create;
pub mod challenge_view;
pub mod config;
#[cfg(feature = "ssr")]
mod donate;
pub mod external_link;
pub mod faq;
pub mod forgot_password;
pub mod game_search;
pub mod home;
mod information;
pub mod login;
pub mod messages;
pub mod notifications;
pub mod play;
#[cfg(feature = "ssr")]
mod privacy;
pub mod profile_view;
pub mod puzzles;
pub mod register;
pub mod reset_password;
#[cfg(feature = "ssr")]
mod resources;
pub(crate) mod route_views;
pub mod rules;
pub mod rules_summary;
pub mod strategy;
#[cfg(feature = "ssr")]
mod terms;
pub mod top_players;
pub mod tournament;
pub mod tournament_create;
pub mod tournaments;
pub mod tutorial;
