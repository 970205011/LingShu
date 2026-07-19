use once_cell::sync::OnceCell;
use serde_yml::Value;
use std::borrow::Cow;
use std::collections::HashMap;

static I18N: OnceCell<HashMap<String, String>> = OnceCell::new();

fn load_translations(content: &str) -> HashMap<String, String> {
    let mut translations = HashMap::new();
    if let Ok(value) = serde_yml::from_str::<Value>(content) {
        merge_value(&mut translations, "", &value);
    }
    translations
}

fn merge_value(translations: &mut HashMap<String, String>, prefix: &str, value: &Value) {
    match value {
        Value::String(s) => {
            if !prefix.is_empty() {
                translations.insert(prefix.to_string(), s.clone());
            }
        }
        Value::Mapping(map) => {
            for (key, val) in map {
                if let Value::String(key_str) = key {
                    let new_prefix = if prefix.is_empty() {
                        key_str.clone()
                    } else {
                        format!("{}.{}", prefix, key_str)
                    };
                    merge_value(translations, &new_prefix, val);
                }
            }
        }
        Value::Sequence(seq) => {
            for (index, val) in seq.iter().enumerate() {
                let new_prefix = format!("{}.{}", prefix, index);
                merge_value(translations, &new_prefix, val);
            }
        }
        _ => {}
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