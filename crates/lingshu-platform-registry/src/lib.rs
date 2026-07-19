pub(crate) mod app;
pub mod ids;

pub use ids::*;

pub use app::feishu::{FeishuAdapter, FEISHU_DESCRIPTOR};
pub use app::webhook::{WebhookAdapter, WebhookPayload, WEBHOOK_DESCRIPTOR};
pub use app::dingtalk::{DingTalkAdapter, DINGTALK_DESCRIPTOR};
pub use app::email::{EmailAdapter, EMAIL_DESCRIPTOR};
pub use app::wecom::{WeComAdapter, WECOM_DESCRIPTOR};
pub use app::weixin::{WeixinAdapter, WEIXIN_DESCRIPTOR};
pub use app::homeassistant::{HomeAssistantAdapter, HOME_ASSISTANT_DESCRIPTOR};
pub use app::api_server::{ApiServerAdapter, API_SERVER_DESCRIPTOR};
pub use app::weixin_crypto;