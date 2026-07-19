use once_cell::sync::OnceCell;
use serde::Deserialize;
use serde_yml::Value;
use std::borrow::Cow;
use std::collections::HashMap;

static I18N: OnceCell<HashMap<String, String>> = OnceCell::new();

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
    env_field: Option<HashMap<String, Value>>,
    types: Option<HashMap<String, String>>,
    core: Option<HashMap<String, String>>,
    tools_progress: Option<HashMap<String, String>>,
    feishu: Option<HashMap<String, String>>,
    tui: Option<HashMap<String, String>>,
}

fn load_translations(content: &str) -> HashMap<String, String> {
    let mut translations = HashMap::new();
    if let Ok(file) = serde_yml::from_str::<TranslationFile>(content) {
        merge_section(&mut translations, "setup", &file.setup);
        merge_section(&mut translations, "model", &file.model);
        merge_section(&mut translations, "vision", &file.vision);
        merge_section(&mut translations, "tools", &file.tools);
        merge_section(&mut translations, "gateway", &file.gateway);
        merge_section(&mut translations, "agent", &file.agent);
        merge_section(&mut translations, "embedding", &file.embedding);
        merge_section(&mut translations, "common", &file.common);
        merge_section(&mut translations, "providers", &file.providers);
        merge_section(&mut translations, "toolsets", &file.toolsets);
        merge_section(&mut translations, "platforms", &file.platforms);
        merge_section(&mut translations, "platform_description", &file.platform_description);
        merge_instructions(&mut translations, &file.platform_instructions);
        merge_section(&mut translations, "platform_state", &file.platform_state);
        merge_section(&mut translations, "platform_detail", &file.platform_detail);
        merge_section(&mut translations, "web", &file.web);
        merge_section(&mut translations, "secret", &file.secret);
        merge_env_field(&mut translations, &file.env_field);
        merge_section(&mut translations, "types", &file.types);
        merge_section(&mut translations, "core", &file.core);
        merge_section(&mut translations, "tools_progress", &file.tools_progress);
        merge_section(&mut translations, "feishu", &file.feishu);
        merge_section(&mut translations, "tui", &file.tui);
    }
    translations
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

fn merge_env_field(translations: &mut HashMap<String, String>, section: &Option<HashMap<String, Value>>) {
    if let Some(section) = section {
        for (key, value) in section {
            match value {
                Value::String(s) => {
                    let full_key = format!("env_field.{}", key);
                    translations.insert(full_key, s.clone());
                }
                Value::Mapping(map) => {
                    for (sub_key, sub_value) in map {
                        if let (Value::String(sub_str), Value::String(sub_key_str)) =
                            (sub_value, sub_key)
                        {
                            let full_key = format!("env_field.{}.{}", key, sub_key_str);
                            translations.insert(full_key, sub_str.clone());
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn init_translations(lang: &str) {
    let translations = match lang.to_ascii_lowercase().as_str() {
        "zh-cn" | "zh" | "zh_cn" | "zho" | "cmn" => load_translations(include_str!("../locales/zh-CN/setup.yml")),
        "en-us" | "en" | "en_us" | "eng" => load_translations(include_str!("../locales/en-US/setup.yml")),
        _ => load_translations(include_str!("../locales/zh-CN/setup.yml")),
    };
    I18N.set(translations).ok();
}

pub fn init_translations_from_env() {
    if let Ok(lang) = std::env::var("LINGSHU_LANG").or_else(|_| std::env::var("LANG")) {
        let lang = lang.split('.').next().unwrap_or(&lang);
        init_translations(lang);
    } else {
        init_translations("zh-CN");
    }
}

pub fn translate(key: &str) -> &'static str {
    I18N.get()
        .and_then(|t| t.get(key).map(|s| s.as_str()))
        .unwrap_or_else(|| {
            static UNKNOWN_KEY: &str = "<missing translation>";
            UNKNOWN_KEY
        })
}

pub fn translate_or(key: &str, fallback: &'static str) -> &'static str {
    I18N.get()
        .and_then(|t| t.get(key).map(|s| s.as_str()))
        .unwrap_or(fallback)
}

#[derive(Debug, Clone)]
pub struct I18n {
    translations: HashMap<String, String>,
}

impl I18n {
    fn from_yaml_content(content: &str) -> Self {
        Self {
            translations: load_translations(content),
        }
    }

    pub fn zh_cn() -> Self {
        Self::from_yaml_content(include_str!("../locales/zh-CN/setup.yml"))
    }

    pub fn en_us() -> Self {
        Self::from_yaml_content(include_str!("../locales/en-US/setup.yml"))
    }

    pub fn for_language(lang: &str) -> Self {
        match lang.to_ascii_lowercase().as_str() {
            "zh-cn" | "zh" | "zh_cn" | "zho" | "cmn" => Self::zh_cn(),
            "en-us" | "en" | "en_us" | "eng" => Self::en_us(),
            _ => Self::en_us(),
        }
    }

    pub fn from_env() -> Self {
        if let Ok(lang) = std::env::var("LINGSHU_LANG").or_else(|_| std::env::var("LANG")) {
            let lang = lang.split('.').next().unwrap_or(&lang);
            Self::for_language(lang)
        } else {
            Self::zh_cn()
        }
    }

    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.translations.get(key).map(|s| s.as_str()).unwrap_or(key)
    }

    pub fn get_or<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.translations.get(key).map(|s| s.as_str()).unwrap_or(fallback)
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