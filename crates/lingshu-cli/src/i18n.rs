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

    pub fn zh_cn() -> Self {
        Self::from_yaml_content(include_str!("../locales/zh-CN/setup.yml"))
    }

    pub fn get(&self, key: &'static str) -> &str {
        self.translations.get(key).map(|s| s.as_str()).unwrap_or(key)
    }

    pub fn get_provider<'a>(&'a self, provider: &'a str) -> Cow<'a, str> {
        let key = format!("providers.{}", provider);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(provider))
    }

    pub fn get_toolset<'a>(&'a self, toolset: &'a str) -> Cow<'a, str> {
        let key = format!("toolsets.{}", toolset);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(toolset))
    }

    pub fn get_platform<'a>(&'a self, platform: &'a str) -> Cow<'a, str> {
        let key = format!("platforms.{}", platform);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(platform))
    }

    pub fn get_section_label<'a>(&'a self, section: &'a str) -> Cow<'a, str> {
        let key = format!("setup.section_{}", section);
        self.translations.get(&key).map(|s| Cow::Borrowed(s.as_str())).unwrap_or(Cow::Borrowed(section))
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::zh_cn()
    }
}
