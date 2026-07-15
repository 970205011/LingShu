//! # IDS 验收测试
//!
//! 验证 lingshu-gateway 的公共接口（IDS）是否正确工作。
//! 这些测试确保对外暴露的接口符合预期，且内部实现不影响外部契约。

use lingshu_gateway::ids::*;
use lingshu_types::Platform;

#[test]
fn platform_registry_can_register_and_query_descriptors() {
    lingshu_gateway::register_all_descriptors();

    let feishu = PlatformRegistry::get("feishu");
    assert!(feishu.is_some());
    assert_eq!(feishu.unwrap().name, "Feishu");
    assert_eq!(feishu.unwrap().emoji, "💼");
    assert!(feishu.unwrap().supports_allowlist);
}

#[test]
fn platform_registry_can_list_all_descriptors() {
    lingshu_gateway::register_all_descriptors();

    let all = PlatformRegistry::all();
    assert!(all.len() >= 8);

    let ids: Vec<&str> = all.iter().map(|d| d.id).collect();
    assert!(ids.contains(&"feishu"));
    assert!(ids.contains(&"wecom"));
    assert!(ids.contains(&"weixin"));
    assert!(ids.contains(&"dingtalk"));
    assert!(ids.contains(&"email"));
    assert!(ids.contains(&"homeassistant"));
    assert!(ids.contains(&"webhook"));
    assert!(ids.contains(&"api_server"));
}

#[test]
fn platform_registry_can_query_emoji() {
    lingshu_gateway::register_all_descriptors();

    assert_eq!(PlatformRegistry::emoji("feishu"), "💼");
    assert_eq!(PlatformRegistry::emoji("wecom"), "💬");
    assert_eq!(PlatformRegistry::emoji("weixin"), "💬");
    assert_eq!(PlatformRegistry::emoji("dingtalk"), "🔔");
    assert_eq!(PlatformRegistry::emoji("email"), "📧");
    assert_eq!(PlatformRegistry::emoji("unknown"), "✉");
}

#[test]
fn platform_registry_can_query_delivery_line() {
    lingshu_gateway::register_all_descriptors();

    let line = PlatformRegistry::delivery_line("feishu");
    assert!(line.contains("live edits"));
    assert!(line.contains("images and files"));
    assert!(line.contains("users, chats, threads"));
}

#[test]
fn platform_registry_can_query_supports_allowlist() {
    lingshu_gateway::register_all_descriptors();

    assert!(PlatformRegistry::supports_allowlist("feishu"));
    assert!(PlatformRegistry::supports_allowlist("wecom"));
    assert!(PlatformRegistry::supports_allowlist("email"));
    assert!(!PlatformRegistry::supports_allowlist("webhook"));
}

#[test]
fn platform_registry_can_query_supports_home_channel() {
    lingshu_gateway::register_all_descriptors();

    assert!(PlatformRegistry::supports_home_channel("feishu"));
    assert!(PlatformRegistry::supports_home_channel("wecom"));
    assert!(PlatformRegistry::supports_home_channel("email"));
    assert!(!PlatformRegistry::supports_home_channel("api_server"));
}

#[test]
fn platform_registry_can_query_by_platform() {
    lingshu_gateway::register_all_descriptors();

    let feishu = PlatformRegistry::get_by_platform(Platform::Feishu);
    assert!(feishu.is_some());
    assert_eq!(feishu.unwrap().id, "feishu");
}

#[test]
fn ids_types_are_accessible() {
    let _config: GatewayConfig = Default::default();
    let _descriptor: &PlatformDescriptor;
    let _registry = PlatformRegistry;
}
