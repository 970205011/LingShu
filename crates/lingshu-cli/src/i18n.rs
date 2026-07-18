use std::borrow::Cow;
use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct TranslationFile {
    setup: Option<HashMap<String, String>>,
    model: Option<HashMap<String, String>>,
    vision: Option<HashMap<String, String>>,
    tools: Option<HashMap<String, String>>,
    gateway: Option<HashMap<String, String>>,
    agent: Option<HashMap<String, String>>,
    embedding: Option<HashMap<String, String>>,
    common: Option<HashMap<String, String>>,
    providers: Option<HashMap<String, String>>,
    toolsets: Option<HashMap<String, String>>,
    platforms: Option<HashMap<String, String>>,
    platform_description: Option<HashMap<String, String>>,
    platform_instructions: Option<HashMap<String, Vec<String>>>,
    platform_state: Option<HashMap<String, String>>,
    platform_detail: Option<HashMap<String, String>>,
    web: Option<HashMap<String, String>>,
    secret: Option<HashMap<String, String>>,
    env_field: Option<HashMap<String, String>>,
    feishu: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone)]
pub struct I18n {
    translations: HashMap<String, String>,
}

impl I18n {
    fn from_yaml_content(content: &str) -> Self {
        let mut translations = HashMap::new();

        if let Ok(file) = serde_yml::from_str::<TranslationFile>(content) {
            Self::merge_section(&mut translations, "setup", &file.setup);
            Self::merge_section(&mut translations, "model", &file.model);
            Self::merge_section(&mut translations, "vision", &file.vision);
            Self::merge_section(&mut translations, "tools", &file.tools);
            Self::merge_section(&mut translations, "gateway", &file.gateway);
            Self::merge_section(&mut translations, "agent", &file.agent);
            Self::merge_section(&mut translations, "embedding", &file.embedding);
            Self::merge_section(&mut translations, "common", &file.common);
            Self::merge_section(&mut translations, "providers", &file.providers);
            Self::merge_section(&mut translations, "toolsets", &file.toolsets);
            Self::merge_section(&mut translations, "platforms", &file.platforms);
            Self::merge_section(&mut translations, "platform_description", &file.platform_description);
            Self::merge_instructions(&mut translations, &file.platform_instructions);
            Self::merge_section(&mut translations, "platform_state", &file.platform_state);
            Self::merge_section(&mut translations, "platform_detail", &file.platform_detail);
            Self::merge_section(&mut translations, "web", &file.web);
            Self::merge_section(&mut translations, "secret", &file.secret);
            Self::merge_section(&mut translations, "env_field", &file.env_field);
            Self::merge_section(&mut translations, "feishu", &file.feishu);
        }

        Self { translations }
    }

    fn merge_section(translations: &mut HashMap<String, String>, prefix: &str, section: &Option<HashMap<String, String>>) {
        if let Some(section) = section {
            for (key, value) in section {
                let full_key = format!("{}.{}", prefix, key);
                translations.insert(full_key, value.clone());
            }
        }
    }

    fn merge_instructions(translations: &mut HashMap<String, String>, instructions: &Option<HashMap<String, Vec<String>>>) {
        if let Some(instructions) = instructions {
            for (platform_id, steps) in instructions {
                for (index, step) in steps.iter().enumerate() {
                    let full_key = format!("platform_instructions.{}.{}", platform_id, index);
                    translations.insert(full_key, step.clone());
                }
            }
        }
    }

    pub fn zh_cn() -> Self {
        Self::from_yaml_content(include_str!("../locales/zh-CN/setup.yml"))
    }

    pub fn en_us() -> Self {
        Self::from_yaml_content(include_str!("../locales/en-US/setup.yml"))
    }

    /// Create an I18n instance for the requested language tag.
    ///
    /// Supported tags: `zh-CN`, `zh`, `en-US`, `en`.
    /// Unknown tags fall back to `zh-CN`.
    pub fn for_language(lang: &str) -> Self {
        match lang.to_ascii_lowercase().as_str() {
            "zh-cn" | "zh" | "zh_cn" | "zho" | "cmn" => Self::zh_cn(),
            "en-us" | "en" | "en_us" | "eng" => Self::en_us(),
            _ => Self::en_us(),
        }
    }

    /// Detect language from the `LINGSHU_LANG` or `LANG` environment variable.
    /// Falls back to `zh-CN` if no supported language is detected.
    pub fn from_env() -> Self {
        if let Ok(lang) = std::env::var("LINGSHU_LANG").or_else(|_| std::env::var("LANG")) {
            // LANG often contains a suffix like `.UTF-8`; strip it.
            let lang = lang.split('.').next().unwrap_or(&lang);
            Self::for_language(lang)
        } else {
            Self::zh_cn()
        }
    }

    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.translations.get(key).map(|s| s.as_str()).unwrap_or(key)
    }

    pub fn get_toolset<'a>(&'a self, toolset: &'a str) -> Cow<'a, str> {
        let key = format!("toolsets.{}", toolset);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(toolset))
    }

    pub fn get_platform<'a>(&'a self, platform: &'a str) -> Cow<'a, str> {
        let key = format!("platforms.{}", platform);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(platform))
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::zh_cn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zh_cn_has_setup_welcome() {
        let i18n = I18n::zh_cn();
        assert_eq!(i18n.get("setup.welcome"), "欢迎使用灵枢配置向导");
    }

    #[test]
    fn en_us_has_setup_welcome() {
        let i18n = I18n::en_us();
        assert_eq!(i18n.get("setup.welcome"), "Welcome to Lingshu Setup Wizard");
    }

    #[test]
    fn for_language_selects_correct_locale() {
        assert_eq!(I18n::for_language("en-US").get("setup.welcome"), "Welcome to Lingshu Setup Wizard");
        assert_eq!(I18n::for_language("zh-CN").get("setup.welcome"), "欢迎使用灵枢配置向导");
        assert_eq!(I18n::for_language("fr").get("setup.welcome"), "Welcome to Lingshu Setup Wizard");
    }

    #[test]
    fn from_env_handles_lang_with_charset() {
        unsafe {
            std::env::set_var("LINGSHU_LANG", "en_US.UTF-8");
        }
        let i18n = I18n::from_env();
        assert_eq!(i18n.get("setup.welcome"), "Welcome to Lingshu Setup Wizard");
        unsafe {
            std::env::remove_var("LINGSHU_LANG");
        }
    }
}
