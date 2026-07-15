use lingshu_types::Platform;

use crate::platform::{DeliveryExperience, PlatformDescriptor, PlatformRegistry};

pub static FEISHU_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Feishu,
    id: "feishu",
    name: "Feishu",
    emoji: "💼",
    delivery_experience: DeliveryExperience::LiveEdits,
    attachments: "images and files",
    routing: "users, chats, threads",
    max_chars: 8000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static WECOM_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Wecom,
    id: "wecom",
    name: "WeCom",
    emoji: "💬",
    delivery_experience: DeliveryExperience::FinalMessage,
    attachments: "images and files",
    routing: "users and groups",
    max_chars: 4000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static WEIXIN_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Weixin,
    id: "weixin",
    name: "Weixin",
    emoji: "💬",
    delivery_experience: DeliveryExperience::FinalMessage,
    attachments: "images and files",
    routing: "users and groups",
    max_chars: 4000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static DINGTALK_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::DingTalk,
    id: "dingtalk",
    name: "DingTalk",
    emoji: "🔔",
    delivery_experience: DeliveryExperience::FinalMessage,
    attachments: "images only",
    routing: "1:1 and group chats",
    max_chars: 6000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static EMAIL_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Email,
    id: "email",
    name: "Email",
    emoji: "📧",
    delivery_experience: DeliveryExperience::FullMessage,
    attachments: "files and inline text",
    routing: "inboxes and threads",
    max_chars: 50_000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static HOMEASSISTANT_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::HomeAssistant,
    id: "homeassistant",
    name: "Home Assistant",
    emoji: "🏠",
    delivery_experience: DeliveryExperience::FullMessage,
    attachments: "text only",
    routing: "configured notify surfaces",
    max_chars: 10_000,
    supports_allowlist: true,
    supports_home_channel: true,
};

pub static WEBHOOK_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Webhook,
    id: "webhook",
    name: "Webhook",
    emoji: "🔗",
    delivery_experience: DeliveryExperience::WebCallback,
    attachments: "text only",
    routing: "HTTP webhook consumers",
    max_chars: 65_536,
    supports_allowlist: false,
    supports_home_channel: false,
};

pub static API_SERVER_DESCRIPTOR: PlatformDescriptor = PlatformDescriptor {
    platform: Platform::Api,
    id: "api_server",
    name: "API Server",
    emoji: "🚀",
    delivery_experience: DeliveryExperience::ClientControlled,
    attachments: "JSON payloads",
    routing: "OpenAI-compatible HTTP clients",
    max_chars: 100_000,
    supports_allowlist: false,
    supports_home_channel: false,
};

pub fn register_all_descriptors() {
    PlatformRegistry::register(&FEISHU_DESCRIPTOR);
    PlatformRegistry::register(&WECOM_DESCRIPTOR);
    PlatformRegistry::register(&WEIXIN_DESCRIPTOR);
    PlatformRegistry::register(&DINGTALK_DESCRIPTOR);
    PlatformRegistry::register(&EMAIL_DESCRIPTOR);
    PlatformRegistry::register(&HOMEASSISTANT_DESCRIPTOR);
    PlatformRegistry::register(&WEBHOOK_DESCRIPTOR);
    PlatformRegistry::register(&API_SERVER_DESCRIPTOR);
}
