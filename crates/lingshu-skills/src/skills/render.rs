use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::preprocess::{preprocess_options_from_config, preprocess_skill_content};
use super::invocation_extras::list_supporting_files;
use super::shared::{parse_skill_frontmatter, resolve_skill_directories, find_skill_dir_in_roots, SkillMeta};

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

    let preprocess_opts = preprocess_options_from_config(&lingshu_home.join("config.yaml"));
    let body = strip_frontmatter(&content).trim();
    let body = preprocess_skill_content(body, skill_dir, session_id, preprocess_opts);

    let mut output = format!("Base directory for this skill: {normalized_dir}\n\n{body}");

    for linked_file in &meta.read_files {
        if linked_file.contains("..") || (linked_file.contains('/') && linked_file.starts_with('/')) {
            continue;
        }
        let linked_path = skill_dir.join(linked_file);
        if let Ok(linked_content) = std::fs::read_to_string(&linked_path) {
            let linked = preprocess_skill_content(
                linked_content.trim(),
                skill_dir,
                session_id,
                preprocess_opts,
            );
            output.push_str(&format!("\n\n--- {} ---\n{}", linked_file, linked));
        }
    }

    let supporting_files = list_supporting_files(skill_dir);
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
