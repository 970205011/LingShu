use crate::ids::registrar::PlatformRegistrar;

pub struct PlatformRegistry {
    registrars: Vec<Box<dyn PlatformRegistrar>>,
}

impl PlatformRegistry {
    pub fn new() -> Self {
        Self {
            registrars: Vec::new(),
        }
    }

    pub fn register(&mut self, registrar: Box<dyn PlatformRegistrar>) {
        self.registrars.push(registrar);
    }

    pub fn get(&self, platform_id: &str) -> Option<&dyn PlatformRegistrar> {
        self.registrars
            .iter()
            .find(|r| r.platform_id() == platform_id)
            .map(|r| r.as_ref())
    }

    pub fn list(&self) -> Vec<(&str, &str)> {
        self.registrars
            .iter()
            .map(|r| (r.platform_id(), r.platform_name()))
            .collect()
    }
}

impl Default for PlatformRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn build_registry() -> PlatformRegistry {
    let mut registry = PlatformRegistry::new();
    registry.register(Box::new(crate::app::feishu::FeishuRegistrar::new()));
    registry.register(Box::new(crate::app::wecom::WeComRegistrar::new()));
    registry.register(Box::new(crate::app::weixin::WeixinRegistrar::new()));
    registry.register(Box::new(crate::app::dingtalk::DingTalkRegistrar::new()));
    registry.register(Box::new(crate::app::email::EmailRegistrar::new()));
    registry.register(Box::new(crate::app::webhook::WebhookRegistrar::new()));
    registry.register(Box::new(crate::app::api_server::ApiServerRegistrar::new()));
    registry.register(Box::new(crate::app::homeassistant::HomeAssistantRegistrar::new()));
    registry.register(Box::new(crate::app::whatsapp::WhatsAppRegistrar::new()));
    registry.register(Box::new(crate::app::telegram::TelegramRegistrar::new()));
    registry.register(Box::new(crate::app::discord::DiscordRegistrar::new()));
    registry.register(Box::new(crate::app::slack::SlackRegistrar::new()));
    registry
}
