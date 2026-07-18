pub use crate::adapters::descriptors::register_all_descriptors;
pub use crate::delivery::DeliveryRouter;
pub use crate::sender::GatewaySenderBridge;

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