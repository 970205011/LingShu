//! # lingshu-gateway
//!
//! Multi-platform messaging gateway (Feishu, WeCom, Weixin, DingTalk, etc.).
//!
//! ```text
//!   lingshu-gateway
//!     ├── adapters/          — Platform adapters (feishu, wecom, weixin, etc.)
//!     ├── platform.rs        — PlatformAdapter trait, IncomingMessage, OutgoingMessage
//!     ├── session.rs         — SessionManager with DashMap, session lifecycle
//!     ├── delivery.rs        — DeliveryRouter, message splitting
//!     ├── hooks.rs           — GatewayHook trait, HookRegistry, event matching
//!     ├── config.rs          — GatewayConfig (serde YAML)
//!     └── run.rs             — Gateway runner, axum HTTP server, dispatch loop
//! ```

#![deny(clippy::unwrap_used)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::useless_conversion,
        clippy::field_reassign_with_default
    )
)]

pub mod adapters;
pub use adapters::descriptors::{register_all_descriptors, FEISHU_DESCRIPTOR, WECOM_DESCRIPTOR, WEIXIN_DESCRIPTOR, DINGTALK_DESCRIPTOR, EMAIL_DESCRIPTOR, HOMEASSISTANT_DESCRIPTOR, WEBHOOK_DESCRIPTOR, API_SERVER_DESCRIPTOR};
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
