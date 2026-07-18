//! # skills — Discover, view, and manage agent skills
//!
//! WHY skills: Extensible domain knowledge modules that inject
//! context into the system prompt. Skills live in `~/.lingshu/skills/`
//! as directories with SKILL.md files.

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;
use std::path::{Path, PathBuf};

use lingshu_types::{ToolError, ToolSchema};

use crate::registry::{ToolContext, ToolHandler};
use lingshu_skills::ids::{
    check_missing_env_vars, ConditionalActivation, EnvVarSpec, SkillCredentialRequirement,
    SkillMeta, find_skill_dir, find_skill_dir_in_roots, parse_skill_frontmatter,
    resolve_skill_directories, skill_missing_env_specs as skills_missing_env_specs,
    skill_matches_platform, skill_matches_environment,
};

fn collect_available_skill_names(roots: &[PathBuf], limit: usize) -> Vec<String> {
    let mut names = Vec::new();
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let mut stack = vec![root.to_path_buf()];
        while let Some(path) = stack.pop() {
            if names.len() >= limit {
                break;
            }
            if let Ok(entries) = std::fs::read_dir(&path) {
                for entry in entries.flatten() {
                    if names.len() >= limit {
                        break;
                    }
                    let entry_path = entry.path();
                    if !entry_path.is_dir() {
                        continue;
                    }
                    let dir_name = entry_path.file_name().unwrap_or_default().to_string_lossy();
                    if dir_name.starts_with('.') {
                        continue;
                    }
                    if entry_path.join("SKILL.md").is_file() {
                        names.push(dir_name.to_string());
                    } else {
                        stack.push(entry_path);
                    }
                }
            }
        }
    }
    names.sort();
    names
}

pub fn find_skill_dir_public(skills_base: &Path, name: &str) -> Option<PathBuf> {
    find_skill_dir(skills_base, name)
}

pub fn skill_missing_env_specs(skill_dir: &Path) -> Vec<EnvVarSpec> {
    skills_missing_env_specs(skill_dir)
}

pub fn skill_missing_credential_files(skill_dir: &Path) -> Vec<SkillCredentialRequirement> {
    crate::skills::skill_missing_credential_files(skill_dir)
}

fn strip_frontmatter(content: &str) -> &str {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return content;
    }
    let after_first = &trimmed[3..];
    if let Some(end_pos) = after_first.find("\n---") {
        let remainder = &after_first[end_pos + 4..];
        remainder.trim_start_matches('\n').trim_start_matches('\r')
    } else {
        content
    }
}

fn normalize_skill_dir_for_prompt(skill_dir: &Path) -> String {
    let display = skill_dir.to_string_lossy().to_string();
    if cfg!(windows) {
        display.replace('\\', "/")
    } else {
        display
    }
}

fn render_skill_bundle(
    lingshu_home: &Path,
    skill_dir: &Path,
    skill_name: &str,
    session_id: Option<&str>,
) -> Option<(String, SkillMeta)> {
    let skill_path = skill_dir.join("SKILL.md");
    let content = std::fs::read_to_string(&skill_path).ok()?;
    let meta = parse_skill_frontmatter(&content);
    let normalized_dir = normalize_skill_dir_for_prompt(skill_dir);

    let preprocess_opts =
        crate::skills::preprocess_options_from_config(&lingshu_home.join("config.yaml"));
    let body = strip_frontmatter(&content).trim();
    let body =
        crate::skills::preprocess_skill_content(body, skill_dir, session_id, preprocess_opts);

    let mut output = format!("Base directory for this skill: {normalized_dir}\n\n{body}");

    for linked_file in &meta.read_files {
        if linked_file.contains("..") || (linked_file.contains('/') && linked_file.starts_with('/')) {
            continue;
        }
        let linked_path = skill_dir.join(linked_file);
        if let Ok(linked_content) = std::fs::read_to_string(&linked_path) {
            let linked = crate::skills::preprocess_skill_content(
                linked_content.trim(),
                skill_dir,
                session_id,
                preprocess_opts,
            );
            output.push_str(&format!("\n\n--- {} ---\n{}", linked_file, linked));
        }
    }

    let supporting_files = crate::skills::list_supporting_files(skill_dir);
    if !supporting_files.is_empty() {
        output.push_str("\n\n### Supporting Files\n\n");
        output.push_str(
            "Files bundled with this skill are available under the skill directory. \
Use them via normal file or terminal tools when the workflow requires them:\n",
        );
        for file in &supporting_files {
            output.push_str(&format!("- `{file}`\n"));
        }
    }

    let mut claude_fields = Vec::new();
    if let Some(when_to_use) = &meta.when_to_use {
        claude_fields.push(format!("- When to use: {when_to_use}"));
    }
    if !meta.arguments.is_empty() {
        claude_fields.push(format!("- Arguments: `{}`", meta.arguments.join("`, `")));
    }
    if let Some(argument_hint) = &meta.argument_hint {
        claude_fields.push(format!("- Argument hint: {argument_hint}"));
    }
    if !meta.allowed_tools.is_empty() {
        claude_fields.push(format!(
            "- Allowed tools: `{}`",
            meta.allowed_tools.join("`, `")
        ));
    }
    if !meta.user_invocable {
        claude_fields.push("- User invocable: false".to_string());
    }
    if meta.disable_model_invocation {
        claude_fields.push("- Disable model invocation: true".to_string());
    }
    if let Some(context) = &meta.execution_context {
        claude_fields.push(format!("- Execution context: {context}"));
    }
    if let Some(shell) = &meta.shell {
        claude_fields.push(format!("- Shell: {shell}"));
    }
    if !claude_fields.is_empty() {
        output.push_str("\n\n### Claude-Compatible Metadata\n\n");
        output.push_str(
            "Lingshu parses these metadata fields for compatibility. Inline `!`cmd`` expansion \
runs only when `skills.inline_shell` is enabled (command-scanned; default off).\n",
        );
        for field in &claude_fields {
            output.push_str(field);
            output.push('\n');
        }
    }

    if let Some(config_block) =
        crate::skills::format_skill_config_block(&content, &lingshu_home.join("config.yaml"))
    {
        output.push_str("\n\n");
        output.push_str(&config_block);
    }

    let heading = if output.starts_with("## Skill:") {
        output
    } else {
        format!("## Skill: {skill_name}\n\n{output}")
    };
    Some((heading, meta))
}

pub fn load_skill_prompt_bundle(
    lingshu_home: &Path,
    external_dirs: &[String],
    name: &str,
    session_id: Option<&str>,
) -> Option<String> {
    let skills_base = lingshu_home.join("skills");
    let roots = resolve_skill_directories(&skills_base, external_dirs);
    let skill_dir = find_skill_dir_in_roots(&roots, name)?;
    render_skill_bundle(lingshu_home, &skill_dir, name, session_id).map(|(rendered, _)| rendered)
}

fn should_show_by_condition(
    meta: &SkillMeta,
    available_toolsets: &[String],
    available_tools: &[String],
) -> bool {
    if !meta.fallback_for_toolsets.is_empty()
        && meta
            .fallback_for_toolsets
            .iter()
            .any(|t| available_toolsets.iter().any(|a| a.eq_ignore_ascii_case(t)))
    {
        return false;
    }

    if !meta.requires_toolsets.is_empty()
        && !meta
            .requires_toolsets
            .iter()
            .any(|t| available_toolsets.iter().any(|a| a.eq_ignore_ascii_case(t)))
    {
        return false;
    }

    if !meta.fallback_for_tools.is_empty()
        && meta
            .fallback_for_tools
            .iter()
            .any(|t| available_tools.iter().any(|a| a.eq_ignore_ascii_case(t)))
    {
        return false;
    }

    if !meta.requires_tools.is_empty()
        && !meta
            .requires_tools
            .iter()
            .any(|t| available_tools.iter().any(|a| a.eq_ignore_ascii_case(t)))
    {
        return false;
    }

    true
}

fn format_env_var_guidance(missing: &[EnvVarSpec]) -> String {
    let mut output = "\n\n### Missing Required Environment Variables\n\n".to_string();
    output.push_str("These variables are declared in the skill's SKILL.md but not set:\n\n");
    for spec in missing {
        if let Some(prompt) = &spec.prompt {
            output.push_str(&format!("- `{}`: {}\n", spec.name, prompt));
        } else {
            output.push_str(&format!("- `{}`\n", spec.name));
        }
    }
    output.push_str("\nSet them with `export VAR=value` or add to your shell configuration.\n");
    output
}

fn format_credential_file_guidance(missing: &[SkillCredentialRequirement]) -> String {
    let mut output = "\n\n### Missing Credential Files\n\n".to_string();
    output.push_str("These files are required by the skill but not found:\n\n");
    for req in missing {
        if let Some(desc) = &req.description {
            output.push_str(&format!("- `{}`: {}\n", req.path, desc));
        } else {
            output.push_str(&format!("- `{}`\n", req.path));
        }
    }
    output.push_str("\nPlace these files in your Lingshu home directory.\n");
    output
}

pub struct SkillsListTool;

#[async_trait]
impl ToolHandler for SkillsListTool {
    fn name(&self) -> &'static str {
        "skills_list"
    }

    fn toolset(&self) -> &'static str {
        "skills"
    }

    fn emoji(&self) -> &'static str {
        "📚"
    }

    fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: "skills_list".into(),
            description: "List all available skills with descriptions and categories.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "description": "Filter by category (optional)"
                    }
                }
            }),
            strict: None,
        }
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        ctx: &ToolContext,
    ) -> Result<String, ToolError> {
        let filter_category = args
            .get("category")
            .and_then(|v| v.as_str())
            .map(|s| s.to_lowercase());

        let skills_dir = ctx.config.lingshu_home.join("skills");
        if !skills_dir.is_dir() {
            return Ok(
                "No skills directory found. Create ~/.lingshu/skills/<name>/SKILL.md".into(),
            );
        }

        let all_dirs = resolve_skill_directories(&skills_dir, &ctx.config.external_skill_dirs);

        let disabled_set: std::collections::HashSet<String> = ctx
            .config
            .disabled_skills
            .iter()
            .map(|s| s.to_lowercase())
            .collect();

        let mut skills: Vec<(String, SkillMeta)> = Vec::new();
        let mut seen_names = std::collections::HashSet::new();

        for scan_dir in &all_dirs {
            if !scan_dir.is_dir() {
                continue;
            }
            let mut stack = vec![scan_dir.to_path_buf()];
            while let Some(current_dir) = stack.pop() {
                let mut entries = match tokio::fs::read_dir(&current_dir).await {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                while let Some(entry) = entries
                    .next_entry()
                    .await
                    .map_err(|e| ToolError::Other(e.to_string()))?
                {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let dir_name_str = path.file_name().unwrap_or_default().to_string_lossy();
                    if dir_name_str.starts_with('.') {
                        continue;
                    }
                    let skill_md = path.join("SKILL.md");
                    if !skill_md.is_file() {
                        stack.push(path);
                        continue;
                    }
                    let dir_name = match path.file_name().and_then(|n| n.to_str()) {
                        Some(n) => n.to_string(),
                        None => continue,
                    };

                    if !seen_names.insert(dir_name.clone()) {
                        continue;
                    }

                    let meta = match tokio::fs::read_to_string(&skill_md).await {
                        Ok(content) => parse_skill_frontmatter(&content),
                        Err(_) => SkillMeta::default(),
                    };

                    let skill_name_lower = meta.name.as_deref().unwrap_or(&dir_name).to_lowercase();
                    if disabled_set.contains(&skill_name_lower)
                        || disabled_set.contains(&dir_name.to_lowercase())
                    {
                        continue;
                    }

                    if !meta.user_invocable {
                        continue;
                    }

                    if !crate::skills::skill_matches_platform(&meta.platforms) {
                        continue;
                    }
                    if !crate::skills::skill_matches_environment(&meta.environments) {
                        continue;
                    }

                    if let Some(ref cat) = filter_category {
                        if let Some(ref skill_cat) = meta.category {
                            if skill_cat.to_lowercase() != *cat {
                                continue;
                            }
                        } else {
                            continue;
                        }
                    }

                    if !should_show_by_condition(
                        &meta,
                        &ctx.config.parent_active_toolsets,
                        &[],
                    ) {
                        continue;
                    }

                    skills.push((dir_name, meta));
                }
            }
        }

        if skills.is_empty() {
            return Ok("No skills found. Create a skill by adding <name>/SKILL.md in the skills directory.".into());
        }

        skills.sort_by(|a, b| a.0.cmp(&b.0));

        let mut output = format!("Found {} skills:\n\n", skills.len());
        let mut current_category: Option<String> = None;
        for (name, meta) in &skills {
            let cat = meta.category.as_deref().unwrap_or("uncategorized");
            if current_category.as_deref() != Some(cat) {
                output.push_str(&format!("### {}\n", cat));
                current_category = Some(cat.to_string());
            }
            let display_name = meta.name.as_deref().unwrap_or(name.as_str());
            if let Some(desc) = meta.description.as_ref().or(meta.when_to_use.as_ref()) {
                output.push_str(&format!("- **{}**: {}\n", display_name, desc));
            } else {
                output.push_str(&format!("- **{}**\n", display_name));
            }
        }
        Ok(output)
    }
}

inventory::submit!(&SkillsListTool as &dyn ToolHandler);

pub struct SkillsCategoriesList;

#[async_trait]
impl ToolHandler for SkillsCategoriesList {
    fn name(&self) -> &'static str {
        "skills_categories"
    }

    fn toolset(&self) -> &'static str {
        "skills"
    }

    fn emoji(&self) -> &'static str {
        "📂"
    }

    fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: "skills_categories".into(),
            description: "List available skill categories with skill counts. Use to discover what categories exist before drilling into skills_list with a category filter.".into(),
            parameters: json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
            strict: None,
        }
    }

    async fn execute(
        &self,
        _args: serde_json::Value,
        ctx: &ToolContext,
    ) -> Result<String, ToolError> {
        let skills_dir = ctx.config.lingshu_home.join("skills");
        if !skills_dir.is_dir() {
            return Ok("No skills directory found.".into());
        }

        let mut categories: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();

        let mut stack = vec![(skills_dir.clone(), Vec::<String>::new())];
        while let Some((dir, path_parts)) = stack.pop() {
            let entries = match std::fs::read_dir(&dir) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let name = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                if name.starts_with('.') {
                    continue;
                }
                let skill_md = path.join("SKILL.md");
                if skill_md.is_file() {
                    if let Ok(content) = std::fs::read_to_string(&skill_md) {
                        let m = parse_skill_frontmatter(&content);
                        if !m.user_invocable {
                            continue;
                        }
                        if !crate::skills::skill_matches_platform(&m.platforms) {
                            continue;
                        }
                        if !crate::skills::skill_matches_environment(&m.environments) {
                            continue;
                        }
                    }
                    let category = if path_parts.is_empty() {
                        "uncategorized".to_string()
                    } else {
                        path_parts.join("/")
                    };
                    *categories.entry(category).or_insert(0) += 1;
                } else {
                    let mut child_parts = path_parts.clone();
                    child_parts.push(name);
                    stack.push((path, child_parts));
                }
            }
        }

        if categories.is_empty() {
            return Ok("No skill categories found.".into());
        }

        let mut output = format!("## Skill Categories ({} total)\n\n", categories.len());
        for (cat, count) in &categories {
            let plural = if *count == 1 { "skill" } else { "skills" };
            output.push_str(&format!("- **{cat}** ({count} {plural})\n"));
        }
        output.push_str(
            "\nUse `skills_list` with a category filter to see skills in a specific category.",
        );
        Ok(output)
    }
}

inventory::submit!(&SkillsCategoriesList as &dyn ToolHandler);

pub struct SkillViewTool;

#[derive(Deserialize)]
struct ViewArgs {
    name: String,
    #[serde(default)]
    file_path: Option<String>,
}

#[async_trait]
impl ToolHandler for SkillViewTool {
    fn name(&self) -> &'static str {
        "skill_view"
    }

    fn toolset(&self) -> &'static str {
        "skills"
    }

    fn emoji(&self) -> &'static str {
        "🔍"
    }

    fn schema(&self) -> ToolSchema {
        ToolSchema {
            name: "skill_view".into(),
            description: "View a skill's content with linked files (progressive disclosure). Use file_path to load a specific supporting file.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Name of the skill to view"
                    },
                    "file_path": {
                        "type": "string",
                        "description": "Path to a linked file within the skill (e.g. 'references/api.md', 'templates/output.md'). Omit to load the main SKILL.md."
                    }
                },
                "required": ["name"]
            }),
            strict: None,
        }
    }

    async fn execute(
        &self,
        args: serde_json::Value,
        ctx: &ToolContext,
    ) -> Result<String, ToolError> {
        let args: ViewArgs = serde_json::from_value(args).map_err(|e| ToolError::InvalidArgs {
            tool: "skill_view".into(),
            message: e.to_string(),
        })?;

        if args.name.contains("..") {
            return Err(ToolError::PermissionDenied(
                "Invalid skill name — must not contain '..'".into(),
            ));
        }

        let skills_base = ctx.config.lingshu_home.join("skills");
        let external_dirs = ctx.config.external_skill_dirs.clone();
        let roots = resolve_skill_directories(&skills_base, &external_dirs);
        let skill_dir = match find_skill_dir_in_roots(&roots, &args.name) {
            Some(d) => d,
            None => {
                let available = collect_available_skill_names(&roots, 20);
                let hint = if available.is_empty() {
                    "No skills are installed. Use skills_list to check.".to_string()
                } else {
                    format!(
                        "Available skills: {}. Use skills_list for the full list.",
                        available.join(", ")
                    )
                };
                return Err(ToolError::NotFound(format!(
                    "Skill '{}' not found. {}",
                    args.name, hint
                )));
            }
        };

        if let Some(ref fp) = args.file_path {
            if fp.contains("..") {
                return Err(ToolError::PermissionDenied(
                    "Path traversal ('..') is not allowed in file_path".into(),
                ));
            }
            let target = skill_dir.join(fp);
            let canonical_skill = skill_dir
                .canonicalize()
                .unwrap_or_else(|_| skill_dir.clone());
            let canonical_target = target.canonicalize().unwrap_or_else(|_| target.clone());
            if !canonical_target.starts_with(&canonical_skill) {
                return Err(ToolError::PermissionDenied(
                    "file_path must resolve within the skill directory".into(),
                ));
            }
            if !target.is_file() {
                return Err(ToolError::NotFound(format!(
                    "File '{}' not found in skill '{}'",
                    fp, args.name
                )));
            }
            let content = tokio::fs::read_to_string(&target)
                .await
                .map_err(|e| ToolError::Other(format!("Cannot read file: {}", e)))?;
            return Ok(format!("## Skill: {} / {}\n\n{}", args.name, fp, content));
        }

        if !skill_dir.join("SKILL.md").is_file() {
            return Err(ToolError::NotFound(format!(
                "Skill '{}' not found — no SKILL.md at expected path",
                args.name
            )));
        }

        let (mut output, meta) = render_skill_bundle(
            &ctx.config.lingshu_home,
            &skill_dir,
            &args.name,
            Some(&ctx.session_id),
        )
        .ok_or_else(|| ToolError::Other("Cannot read skill".into()))?;

        crate::skills::bump_view(&ctx.config.lingshu_home, &args.name);
        crate::skills::bump_use(&ctx.config.lingshu_home, &args.name);

        if !meta.required_environment_variables.is_empty() {
            let names: Vec<&str> = meta
                .required_environment_variables
                .iter()
                .map(|spec| spec.name.as_str())
                .collect();
            crate::tools::backends::local::register_env_passthrough(names);
        }

        let missing_vars = check_missing_env_vars(&meta);
        if !missing_vars.is_empty() {
            output.push_str(&format_env_var_guidance(&missing_vars));
        }

        let missing_cred = crate::skills::missing_credential_files(
            &ctx.config.lingshu_home,
            &meta.required_credential_files,
        );
        if !missing_cred.is_empty() {
            output.push_str(&format_credential_file_guidance(&missing_cred));
        }

        Ok(output)
    }
}

inventory::submit!(&SkillViewTool as &dyn ToolHandler);

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn ctx_in(dir: &std::path::Path) -> ToolContext {
        let mut ctx = ToolContext::test_context();
        ctx.config.lingshu_home = dir.to_path_buf();
        ctx
    }

    #[tokio::test]
    async fn skills_list_empty() {
        let dir = TempDir::new().expect("tmpdir");
        let ctx = ctx_in(dir.path());
        let result = SkillsListTool.execute(json!({}), &ctx).await.expect("list");
        assert!(result.contains("No skills directory"));
    }

    #[tokio::test]
    async fn skills_list_finds_skills() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir.path().join("skills").join("my_skill");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        std::fs::write(skill_dir.join("SKILL.md"), "# My Skill").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillsListTool.execute(json!({}), &ctx).await.expect("list");
        assert!(result.contains("my_skill"));
        assert!(result.contains("1 skills"));
    }

    #[tokio::test]
    async fn skill_view_found() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir.path().join("skills").join("test_skill");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        std::fs::write(skill_dir.join("SKILL.md"), "# Test\nDescription here").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "test_skill"}), &ctx)
            .await
            .expect("view");
        assert!(result.contains("Description here"));
    }

    #[tokio::test]
    async fn skill_view_strips_frontmatter() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir.path().join("skills").join("fm_skill");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        let content = "---\ndescription: A test skill\ncategory: testing\n---\n# Body\nHello world";
        std::fs::write(skill_dir.join("SKILL.md"), content).expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "fm_skill"}), &ctx)
            .await
            .expect("view");
        assert!(result.contains("# Body"));
        assert!(result.contains("Hello world"));
        assert!(!result.contains("description: A test skill"));
    }

    #[tokio::test]
    async fn skill_view_loads_linked_files() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir.path().join("skills").join("linked_skill");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        let content = "---\nread_files:\n  - extra.md\n  - data.txt\n---\n# Main";
        std::fs::write(skill_dir.join("SKILL.md"), content).expect("write");
        std::fs::write(skill_dir.join("extra.md"), "Extra content here").expect("write");
        std::fs::write(skill_dir.join("data.txt"), "Data payload").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "linked_skill"}), &ctx)
            .await
            .expect("view");
        assert!(result.contains("# Main"));
        assert!(result.contains("Extra content here"));
        assert!(result.contains("Data payload"));
        assert!(result.contains("--- extra.md ---"));
        assert!(result.contains("--- data.txt ---"));
    }

    #[tokio::test]
    async fn skill_view_traversal_blocked() {
        let dir = TempDir::new().expect("tmpdir");
        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "../../../etc"}), &ctx)
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn skill_view_not_found_lists_available() {
        let dir = TempDir::new().expect("tmpdir");
        let s1 = dir.path().join("skills").join("alpha-skill");
        let s2 = dir.path().join("skills").join("beta-skill");
        std::fs::create_dir_all(&s1).expect("mkdir");
        std::fs::create_dir_all(&s2).expect("mkdir");
        std::fs::write(s1.join("SKILL.md"), "# Alpha").expect("write");
        std::fs::write(s2.join("SKILL.md"), "# Beta").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "nonexistent"}), &ctx)
            .await;
        let err = result.unwrap_err();
        let msg = format!("{}", err);
        assert!(msg.contains("nonexistent"));
        assert!(msg.contains("alpha-skill") || msg.contains("beta-skill"));
    }

    #[tokio::test]
    async fn skill_view_finds_nested_category_skill() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir.path().join("skills").join("media").join("gif-search");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        std::fs::write(skill_dir.join("SKILL.md"), "# GIF Search\nSearch for GIFs").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "gif-search"}), &ctx)
            .await
            .expect("view nested skill");
        assert!(result.contains("Search for GIFs"));
    }

    #[tokio::test]
    async fn skill_view_finds_deeply_nested_skill() {
        let dir = TempDir::new().expect("tmpdir");
        let skill_dir = dir
            .path()
            .join("skills")
            .join("mlops")
            .join("training")
            .join("axolotl");
        std::fs::create_dir_all(&skill_dir).expect("mkdir");
        std::fs::write(skill_dir.join("SKILL.md"), "# Axolotl\nFine-tuning tool").expect("write");

        let ctx = ctx_in(dir.path());
        let result = SkillViewTool
            .execute(json!({"name": "axolotl"}), &ctx)
            .await
            .expect("view deeply nested skill");
        assert!(result.contains("Fine-tuning tool"));
    }
}
