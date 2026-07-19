pub mod adapter;
pub mod common;
pub mod registry;
pub mod registrar;

pub use adapter::{
    ChatType, ClarifyPrompt, DeliveryExperience, IncomingMessage, MessageAttachment,
    MessageAttachmentKind, MessageMetadata, OutgoingMessage, PlatformAdapter, PlatformDescriptor,
    ResolvedTarget, WebhookDelivery, platform_env_prefix,
};
pub use common::{PlatformCapabilities, PlatformType, RegistrationResult, UserInfo};
pub use registry::{PlatformRegistry, build_registry};
pub use registrar::PlatformRegistrar;