#![allow(hidden_glob_reexports)]
#![allow(dead_code)]

pub mod ids;
pub use ids::*;

pub(crate) mod attachment_cache;
pub(crate) mod auth;
pub(crate) mod commands;
pub(crate) mod media;
pub(crate) mod channel_directory;
pub(crate) mod clarify_wiring;
pub(crate) mod config;
pub(crate) mod delivery;
pub(crate) mod event_processor;
pub(crate) mod hooks;
pub(crate) mod interactions;
pub(crate) mod kanban_routes;
pub(crate) mod mirror;
pub(crate) mod pairing;
pub(crate) mod platform;
pub(crate) mod platform_handoff;
pub(crate) mod proxy;
pub(crate) mod run;
pub(crate) mod sender;
pub(crate) mod session;
pub(crate) mod stream_consumer;
pub(crate) mod voice_delivery;
pub(crate) mod webhook_subscriptions;

pub(crate) const ADAPTER_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(5);
pub(crate) const ADAPTER_MAX_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(60);