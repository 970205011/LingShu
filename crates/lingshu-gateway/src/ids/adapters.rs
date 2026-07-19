pub use crate::delivery::DeliveryRouter;
pub use crate::sender::GatewaySenderBridge;

pub mod api_server {
    pub use lingshu_platform_registry::ApiServerAdapter;
}

pub mod dingtalk {
    pub use lingshu_platform_registry::DingTalkAdapter;
}

pub mod email {
    pub use lingshu_platform_registry::EmailAdapter;
}

pub mod feishu {
    pub use lingshu_platform_registry::FeishuAdapter;
}

pub mod homeassistant {
    pub use lingshu_platform_registry::HomeAssistantAdapter;
}

pub mod webhook {
    pub use lingshu_platform_registry::WebhookAdapter;
}

pub mod wecom {
    pub use lingshu_platform_registry::WeComAdapter;
}

pub mod weixin {
    pub use lingshu_platform_registry::WeixinAdapter;
}

pub mod weixin_crypto {
    pub use lingshu_platform_registry::weixin_crypto::*;
}

pub fn register_all_descriptors() {
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::FEISHU_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::DINGTALK_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::EMAIL_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::WECOM_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::WEIXIN_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::WEBHOOK_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::HOME_ASSISTANT_DESCRIPTOR);
    crate::platform::PlatformRegistry::register(&lingshu_platform_registry::API_SERVER_DESCRIPTOR);
}