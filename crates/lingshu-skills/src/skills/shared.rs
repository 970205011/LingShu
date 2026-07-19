use std::collections::HashMap;
use std::path::{Path, PathBuf};


use serde::Deserialize;

use super::credential_files::CredentialFileSpec;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConditionalActivation {
    #[serde(default)]
    pub fallback_for_toolsets: Vec<String>,
    #[serde(default)]
    pub requires_toolsets: Vec<String>,
    #[serde(default)]
    pub fallback_for_tools: Vec<String>,
    #[serde(default)]
    pub requires_tools: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SkillMeta {
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub environments: Vec<String>,
    #[serde(default)]
    pub read_files: Vec<String>,
    #[serde(default)]
    pub required_env_vars: Vec<EnvVarSpec>,
    #[serde(default)]
    pub required_credential_files: Vec<CredentialFileSpec>,
    #[serde(default)]
    pub fallback_for_toolsets: Vec<String>,
    #[serde(default)]
    pub requires_toolsets: Vec<String>,
    #[serde(default)]
    pub fallback_for_tools: Vec<String>,
    #[serde(default)]
    pub requires_tools: Vec<String>,
    #[serde(default)]
    pub arguments: Vec<String>,
    #[serde(default)]
    pub allowed_tools: Vec<String>,
    #[serde(default)]
    pub when_to_use: Option<String>,
    #[serde(default)]
    pub argument_hint: Option<String>,
    #[serde(default = "default_true")]
    pub user_invocable: bool,
    #[serde(default)]
    pub disable_model_invocation: bool,
    #[serde(default)]
    pub execution_context: Option<String>,
    #[serde(default)]
    pub shell: Option<String>,
    #[serde(default)]
    pub required_environment_variables: Vec<EnvVarSpec>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EnvVarSpec {
    pub name: String,
    pub prompt: Option<String>,
}

fn expand_path_with_env(path_str: &str) -> PathBuf {
    let mut result = path_str.to_string();

    if result.starts_with('~') && let Some(home) = dirs::home_dir() {
        result = result.replacen("~", home.to_string_lossy().as_ref(), 1);
    }

    while let Some(start) = result.find("${") {
        if let Some(end) = result[start..].find('}') {
            let var_name = &result[start + 2..start + end];
            let value = std::env::var(var_name).unwrap_or_default();
            result = format!("{}{}{}", &result[..start], value, &result[start + end + 1..]);
        } else {
            break;
        }
    }

    PathBuf::from(result)
}

pub fn resolve_skill_directories(base_dir: &Path, external_dirs: &[String]) -> Vec<PathBuf> {
    let mut dirs = vec![base_dir.to_path_buf()];

    for dir_str in external_dirs {
        let expanded = expand_path_with_env(dir_str);
        if expanded.is_dir() {
            dirs.push(expanded);
        }
    }

    dirs
}

fn parse_frontmatter(content: &str) -> (&str, &str) {
    if content.starts_with("---\n")
        && let Some(end) = content.find("\n---\n")
    {
        return (&content[4..end], &content[end + 5..]);
    }
    ("", content)
}

pub fn parse_skill_frontmatter(content: &str) -> SkillMeta {
    let (yaml, _) = parse_frontmatter(content);
    serde_yml::from_str(yaml).unwrap_or_default()
}

pub fn check_missing_env_vars(meta: &SkillMeta) -> Vec<EnvVarSpec> {
    meta.required_env_vars
        .iter()
        .filter(|spec| std::env::var(&spec.name).is_err())
        .cloned()
        .collect()
}

pub fn find_skill_dir_in_roots(roots: &[PathBuf], name: &str) -> Option<PathBuf> {
    for root in roots {
        let flat_path = root.join(name);
        if flat_path.join("SKILL.md").exists() {
            return Some(flat_path);
        }

        let mut stack = vec![root.to_path_buf()];
        while let Some(path) = stack.pop() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                for entry in entries.flatten() {
                    let entry_path = entry.path();
                    if !entry_path.is_dir() {
                        continue;
                    }
                    if let Some(filename) = entry_path.file_name().and_then(|n| n.to_str()) {
                        if filename.starts_with('.') {
                            continue;
                        }
                    }
                    let nested_path = entry_path.join(name);
                    if nested_path.join("SKILL.md").exists() {
                        return Some(nested_path);
                    }
                    stack.push(entry_path);
                }
            }
        }
    }
    None
}

pub fn find_skill_dir(skills_base: &Path, name: &str) -> Option<PathBuf> {
    let flat_path = skills_base.join(name);
    if flat_path.join("SKILL.md").exists() {
        return Some(flat_path);
    }

    if let Ok(entries) = std::fs::read_dir(skills_base) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                    if filename.starts_with('.') {
                        continue;
                    }
                }
                let nested_path = path.join(name);
                if nested_path.join("SKILL.md").exists() {
                    return Some(nested_path);
                }
            }
        }
    }
    None
}

pub fn find_skill_dir_public(skills_base: &Path, name: &str) -> Option<PathBuf> {
    find_skill_dir(skills_base, name)
}

pub fn is_bundled_skill(home: &Path, name: &str) -> bool {
    read_bundled_manifest(home).contains_key(name)
}

fn read_bundled_manifest(home: &Path) -> HashMap<String, String> {
    let manifest_path = home.join("skills").join("bundled.json");
    match std::fs::read_to_string(&manifest_path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

pub fn skill_missing_env_specs(skill_dir: &Path) -> Vec<EnvVarSpec> {
    let skill_path = skill_dir.join("SKILL.md");
    let content = match std::fs::read_to_string(&skill_path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let meta = parse_skill_frontmatter(&content);
    check_missing_env_vars(&meta)
}

pub fn skill_missing_credential_files(skill_dir: &Path) -> Vec<crate::skills::credential_files::SkillCredentialRequirement> {
    let skill_path = skill_dir.join("SKILL.md");
    let content = match std::fs::read_to_string(&skill_path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let meta = parse_skill_frontmatter(&content);
    let home = lingshu_types::lingshu_home();
    meta.required_credential_files
        .iter()
        .filter(|spec| !home.join(&spec.path).exists())
        .map(|spec| crate::skills::credential_files::SkillCredentialRequirement {
            path: spec.path.clone(),
            description: spec.description.clone(),
        })
        .collect()
}
