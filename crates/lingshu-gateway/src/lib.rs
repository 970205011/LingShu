//! # lingshu-gateway
//!
//! Multi-platform messaging gateway (Feishu, WeCom, Weixin, DingTalk, etc.).
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_gateway::ids::*;
//! ```
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-gateway
//!     ├── ids/                — Public interface definitions (IDS)
//!     │   ├── config.rs       — GatewayConfig
//!     │   ├── messages.rs     — IncomingMessage, OutgoingMessage
//!     │   ├── platform.rs     — PlatformAdapter, PlatformRegistry
//!     │   └── run.rs          — Gateway runner
//!     ├── adapters/           — Platform adapters (internal)
//!     │   ├── descriptors.rs  — Platform descriptors (registered at startup)
//!     │   └── ...             — Individual platform implementations
//!     └── internal/           — Core runtime (internal)
//!         ├── session.rs      — SessionManager
//!         ├── delivery.rs     — DeliveryRouter
//!         ├── hooks.rs        — HookRegistry
//!         └── run.rs          — Gateway runner
//! ```
//!
//! ## Adding a New Platform
//!
//! 1. Define descriptor in `adapters/descriptors.rs`
//! 2. Register in `register_all_descriptors()`
//! 3. Implement `PlatformAdapter` trait in a new adapter file
//! 4. Export from lib.rs (legacy) or keep internal

#![deny(clippy::unwrap_used)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::useless_conversion,
        clippy::field_reassign_with_default
    )
)]

pub mod ids;
pub use ids::*;

pub mod adapters;
pub mod attachment_cache;
pub mod auth;
pub mod channel_directory;
pub mod clarify_wiring;
pub mod config;
pub mod delivery;
pub mod event_processor;
pub mod hooks;
pub mod interactions;
pub mod kanban_routes;
pub mod mirror;
pub mod pairing;
pub mod platform;
pub mod platform_handoff;
pub mod proxy;
pub mod run;
pub mod sender;
pub mod session;
pub mod stream_consumer;
pub mod voice_delivery;
pub mod webhook_subscriptions;

pub use adapters::descriptors::register_all_descriptors;

pub mod api_server {
    pub use crate::adapters::api_server::*;
}
pub mod dingtalk {
    pub use crate::adapters::dingtalk::*;
}
pub mod email {
    pub use crate::adapters::email::*;
}
pub mod feishu {
    pub use crate::adapters::feishu::*;
}
pub mod homeassistant {
    pub use crate::adapters::homeassistant::*;
}
pub mod webhook {
    pub use crate::adapters::webhook::*;
}
pub mod wecom {
    pub use crate::adapters::wecom::*;
}
pub mod weixin {
    pub use crate::adapters::weixin::*;
}
pub mod weixin_crypto {
    pub use crate::adapters::weixin_crypto::*;
}

pub(crate) const ADAPTER_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(5);
pub(crate) const ADAPTER_MAX_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(60);
