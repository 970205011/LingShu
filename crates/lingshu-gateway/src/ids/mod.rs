//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-gateway crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Design Principles
//!
//! 1. **Single Source of Truth**: All public types are defined here
//! 2. **Stable API**: Types here should be versioned and backward-compatible
//! 3. **Minimal Exposure**: Only necessary interfaces are exported
//! 4. **Decoupled**: Internal implementation details are hidden

pub use self::channel::{ChannelDirectory, load_directory};
pub use self::config::GatewayConfig;
pub use self::hooks::{HookContext, HookRegistry, HookResult, LoadedHookInfo};
pub use self::messages::{
    IncomingMessage, MessageAttachment, MessageAttachmentKind, MessageMetadata, OutgoingMessage,
    ResolvedTarget, WebhookDelivery,
};
pub use self::pairing::PairingStore;
pub use self::platform::{
    DeliveryExperience, PlatformAdapter, PlatformDescriptor, PlatformRegistry,
};
pub use self::run::Gateway;
pub use self::webhook::{
    CreateSubscriptionParams, WebhookSubscription, base_url, create_subscription,
    hmac_sha256_header, load_subscriptions, normalize_subscription_name, save_subscriptions,
    subscriptions_path,
};
pub use crate::platform::ChatType;

pub mod channel;
pub mod config;
pub mod hooks;
pub mod messages;
pub mod pairing;
pub mod platform;
pub mod run;
pub mod webhook;
