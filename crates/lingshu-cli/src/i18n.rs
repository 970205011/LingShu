use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct I18n {
    messages: HashMap<&'static str, String>,
}

impl I18n {
    pub fn zh_cn() -> Self {
        let mut messages = HashMap::new();
        messages.insert("setup_welcome", "欢迎使用灵枢配置向导".to_string());
        messages.insert("setup_welcome_subtitle", "只需几步即可完成初始配置".to_string());
        messages.insert("setup_loading", "正在加载配置...".to_string());
        messages.insert("setup_current_model", "当前模型:".to_string());
        messages.insert("setup_current_provider", "当前提供者:".to_string());
        messages.insert("setup_current_vision", "当前视觉:".to_string());
        messages.insert("setup_vision_auto", "自动".to_string());
        messages.insert("setup_reconfigure_model", "重新配置模型 & 提供者".to_string());
        messages.insert("setup_reconfigure_tools", "重新配置工具集".to_string());
        messages.insert("setup_reconfigure_gateway", "重新配置网关".to_string());
        messages.insert("setup_reconfigure_agent", "重新配置代理".to_string());
        messages.insert("setup_exit", "退出".to_string());
        messages.insert("setup_choose_option", "请选择操作:".to_string());
        messages.insert("model_section_title", "📦 模型配置".to_string());
        messages.insert("model_section_subtitle", "选择默认的大语言模型和服务提供者".to_string());
        messages.insert("model_provider_detected", " [已检测到密钥]".to_string());
        messages.insert("model_no_key_needed", " [无需密钥]".to_string());
        messages.insert("model_custom_endpoint", "自定义 OpenAI 兼容端点".to_string());
        messages.insert("model_choose_provider", "选择您的 LLM 提供者".to_string());
        messages.insert("model_nous_hermes_hint", "提示: Nous Hermes 3 (NousResearch) 可通过 OpenRouter 获取".to_string());
        messages.insert("model_enter_custom_endpoint", "请输入自定义端点 URL:".to_string());
        messages.insert("model_enter_api_key_env", "请输入存放 API 密钥的环境变量名称:".to_string());
        messages.insert("model_api_key_env_hint", "例如: OPENAI_API_KEY".to_string());
        messages.insert("model_enter_model_name", "请输入模型名称:".to_string());
        messages.insert("model_confirm_custom", "确认使用自定义端点?".to_string());
        messages.insert("model_custom_saved", "✓ 自定义端点已保存".to_string());
        messages.insert("vision_section_title", "👁️ 视觉模型配置".to_string());
        messages.insert("vision_section_subtitle", "配置图像理解和生成能力".to_string());
        messages.insert("vision_provider_list", "可用的视觉提供者:".to_string());
        messages.insert("vision_auto_mode", "自动选择".to_string());
        messages.insert("vision_enter_provider", "请输入视觉提供者名称:".to_string());
        messages.insert("vision_enter_model", "请输入视觉模型名称:".to_string());
        messages.insert("vision_enter_base_url", "请输入基础 URL:".to_string());
        messages.insert("vision_enter_api_key_env", "请输入 API 密钥环境变量:".to_string());
        messages.insert("vision_configured", "✓ 视觉服务已配置".to_string());
        messages.insert("tools_section_title", "🔧 工具集配置".to_string());
        messages.insert("tools_section_subtitle", "选择启用的工具集".to_string());
        messages.insert("tools_available", "可用工具集:".to_string());
        messages.insert("tools_enter_custom", "输入自定义工具集名称，或留空完成:".to_string());
        messages.insert("tools_web_enabled", "Web 工具集已启用 — 是否现在配置搜索/提取后端?".to_string());
        messages.insert("tools_configure_web", "现在配置 Web 搜索 & 提取后端?".to_string());
        messages.insert("tools_web_setup_prompt", "配置 Web 工具后端".to_string());
        messages.insert("tools_web_search_backend", "搜索后端:".to_string());
        messages.insert("tools_web_extract_backend", "提取后端:".to_string());
        messages.insert("tools_configured", "✓ 工具集已配置".to_string());
        messages.insert("gateway_section_title", "🚪 网关配置".to_string());
        messages.insert("gateway_section_subtitle", "配置消息平台适配器".to_string());
        messages.insert("gateway_platform_list", "可用平台:".to_string());
        messages.insert("gateway_no_platforms", "未启用任何平台".to_string());
        messages.insert("gateway_configured", "✓ 网关已配置".to_string());
        messages.insert("agent_section_title", "🤖 代理配置".to_string());
        messages.insert("agent_section_subtitle", "配置代理行为和参数".to_string());
        messages.insert("agent_enter_platform", "请输入代理平台:".to_string());
        messages.insert("agent_configured", "✓ 代理已配置".to_string());
        messages.insert("embedding_section_title", "📝 嵌入服务配置".to_string());
        messages.insert("embedding_section_subtitle", "启用语义搜索功能".to_string());
        messages.insert("embedding_endpoint_hint", "常用端点:".to_string());
        messages.insert("embedding_enter_endpoint", "请输入嵌入服务端点:".to_string());
        messages.insert("embedding_enter_model", "请输入嵌入模型名称:".to_string());
        messages.insert("embedding_enter_dimension", "请输入嵌入维度:".to_string());
        messages.insert("embedding_enter_api_key", "请输入 API 密钥 (可选):".to_string());
        messages.insert("embedding_configured", "✓ 嵌入服务已配置".to_string());
        messages.insert("config_saved", "✓ 配置已保存".to_string());
        messages.insert("config_path", "配置路径:".to_string());
        messages.insert("error_loading_config", "加载配置失败".to_string());
        messages.insert("error_saving_config", "保存配置失败".to_string());
        messages.insert("error_invalid_input", "输入无效".to_string());
        messages.insert("yes", "是".to_string());
        messages.insert("no", "否".to_string());
        messages.insert("back", "返回".to_string());
        messages.insert("next", "下一步".to_string());
        messages.insert("finish", "完成".to_string());
        messages.insert("confirm", "确认".to_string());

        Self { messages }
    }

    pub fn get(&self, key: &'static str) -> &str {
        self.messages.get(key).map(|s| s.as_str()).unwrap_or(key)
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::zh_cn()
    }
}
