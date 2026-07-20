//! # setup — Interactive setup wizard with reconfiguration support
//!
//! Supports first-run and reconfiguration workflows:
//!
//! ```text
//! lingshu setup                 ← full wizard (reconfigure menu if existing)
//! lingshu setup model           ← reconfigure model & provider only
//! lingshu setup tools           ← reconfigure toolsets
//! lingshu setup web             ← web search/extract backend picker
//! lingshu setup gateway         ← configure messaging platforms
//! lingshu setup agent           ← agent settings (iterations, etc.)
//! lingshu setup --force         ← overwrite config from scratch
//! ```
//!
//! WHY reconfiguration: Users frequently need to change providers,
//! update API keys, or enable new platforms. Telling them to delete
//! their config is a poor UX — hermes-agent has a full reconfigure
//! menu and we should too.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use dialoguer::{Confirm, Input, Password, Select, theme::ColorfulTheme};
use dirs::home_dir;

use crate::vision_models::{
    available_vision_model_options, canonical_provider, current_model_supports_vision,
    parse_selection_spec,
};
use lingshu_i18n::I18n;

/// Environment variable → provider name mappings.
///
/// Each entry is (env_var, provider_id, display_name).
/// WHY a slice not a HashMap: order matters — we check in priority order.
fn list_providers_from_catalog() -> Vec<(String, String, String)> {
    let mut providers = Vec::new();
    let provider_ids = lingshu_llm::ModelCatalog::provider_ids();
    
    for provider_id in provider_ids {
        let label = lingshu_llm::ModelCatalog::provider_label(&provider_id);
        let api_key_env = lingshu_llm::ModelCatalog::provider_api_key_env(&provider_id);
        
        providers.push((api_key_env.unwrap_or_default(), provider_id, label));
    }
    
    providers
}

fn list_local_providers() -> Vec<(String, String)> {
    let catalog = lingshu_llm::ids::model::ModelCatalog::get();
    catalog.providers
        .iter()
        .filter(|(_, provider)| provider.local)
        .map(|(name, provider)| (name.clone(), provider.label.clone()))
        .collect()
}

/// Represents a provider selected in the interactive setup wizard.
///
/// For built-in providers only `provider_id` and `model` are populated.
/// For custom OpenAI-compatible endpoints `base_url` and `api_key_env`
/// are also filled so they can be persisted into the runtime config.
#[derive(Debug, Clone)]
struct ProviderSelection {
    provider_id: String,
    model: String,
    base_url: Option<String>,
    api_key_env: Option<String>,
}

/// Internal enum mapping each selectable menu item to its provider.
#[derive(Debug, Clone)]
enum ProviderMenuItem {
    Remote { env_var: String, provider_id: String, name: String },
    Local { provider_id: String, name: String },
    Custom,
}

/// Available setup sections and their labels.
const SETUP_SECTIONS: &[(&str, &str)] = &[
    ("model", "Model & Provider"),
    ("embedding", "Vector Embedding"),
    ("tools", "Toolsets"),
    ("web", "Web Search & Extract"),
    ("gateway", "Messaging Platforms"),
    ("agent", "Agent Settings"),
    ("workspace", "Workspace"),
];

/// Default model per provider — delegates to `ModelCatalog`.
fn default_model(provider: &str) -> String {
    lingshu_core::ModelCatalog::default_model_for(provider)
        .unwrap_or_else(|| "ollama/gemma4:latest".to_string())
}

/// Returns the default lingshu home directory (~/.lingshu/).
pub fn lingshu_home() -> PathBuf {
    home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".lingshu")
}

// ─── Shared wizard helpers ────────────────────────────────────────────

/// Consistent dialoguer theme for all setup prompts.
/// WHY: Parity with gateway_setup — same look and feel throughout.
fn wizard_theme() -> ColorfulTheme {
    ColorfulTheme::default()
}

/// Convert a dialoguer error to `io::Error` for uniform error handling.
fn dialoguer_to_io(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

/// Arrow-key selectable menu. Parity with `gateway_setup::prompt_select`.
fn prompt_select(question: &str, items: &[&str], default: usize) -> io::Result<usize> {
    Select::with_theme(&wizard_theme())
        .with_prompt(question)
        .items(items)
        .default(default)
        .interact()
        .map_err(dialoguer_to_io)
}

/// Strip BiDi-override and other control code-points that can spoof terminal
/// output. Shared with gateway_setup; inlined here to avoid a pub export.
fn sanitize_input(s: String) -> String {
    s.chars()
        .filter(|c| {
            !matches!(*c as u32,
                0x00..=0x08 | 0x0B..=0x0C | 0x0E..=0x1F | 0x7F
                | 0x202A..=0x202E | 0x2066..=0x2069)
        })
        .collect()
}

/// Prompt the user for the UI language.
/// Display is bilingual because the user has not selected a language yet.
fn prompt_language() -> io::Result<String> {
    let languages = ["English (en-US)", "简体中文 (zh-CN)"];
    let idx = prompt_select("Select language / 选择语言", &languages, 0)?;
    Ok(if idx == 0 { "en-US".into() } else { "zh-CN".into() })
}

/// Main entry point — dispatches to the right workflow based on options.
///
/// Called from `main.rs` with the parsed CLI args.
pub async fn run_with_options(section: Option<&str>, force: bool) -> anyhow::Result<()> {
    let home = lingshu_home();
    let config_path = home.join("config.yaml");
    let is_existing = config_path.exists();

    // Section-specific reconfiguration
    if let Some(sec) = section {
        if !SETUP_SECTIONS.iter().any(|(k, _)| *k == sec) {
            let valid: Vec<&str> = SETUP_SECTIONS.iter().map(|(k, _)| *k).collect();
            anyhow::bail!(
                "Unknown setup section: {sec}\nAvailable: {}",
                valid.join(", ")
            );
        }
        if !is_existing {
            println!("{}\n", I18n::from_env().get("common.no_config_found"));
            return run_fresh_setup(&home, &config_path).await;
        }
        return run_section(sec, &home, &config_path).await;
    }

    // --force: treat as fresh, even if config exists
    if force {
        println!("{}\n", I18n::from_env().get("common.force_overwrite"));
        return run_fresh_setup(&home, &config_path).await;
    }

    // Existing config → show reconfiguration menu
    if is_existing {
        return run_reconfigure_menu(&home, &config_path).await;
    }

    // No config → fresh setup
    run_fresh_setup(&home, &config_path).await
}

/// Backward-compatible entry point (used by tests).
#[allow(dead_code)]
pub async fn run() -> anyhow::Result<()> {
    run_with_options(None, false).await
}

// ─── Fresh Setup ──────────────────────────────────────────────────────

async fn run_fresh_setup(home: &Path, config_path: &Path) -> anyhow::Result<()> {
    let language = if config_path.exists() {
        let current = load_current_config(config_path);
        current.language
    } else {
        prompt_language().map_err(|e| anyhow::anyhow!("language selection: {e}"))?
    };
    let i18n = I18n::for_language(&language);
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║         {}       ║", i18n.get("setup.welcome"));
    println!("╚══════════════════════════════════════════════════════╝\n");
    println!("{}", i18n.get("model.section_title"));
    println!("{}", i18n.get("model.section_subtitle"));
    println!();
    println!("{}: lingshu setup", i18n.get("setup.reconfigure_model"));
    println!("{}:     {}\n", i18n.get("common.config_path"), config_path.display());

    let selection = choose_provider_interactively(&language)?;
    let chosen_provider = selection.provider_id.clone();
    let model = selection.model.clone();

    let mut config = CurrentConfig {
        model: Some(selection.model),
        provider: Some(selection.provider_id),
        base_url: selection.base_url,
        api_key_env: selection.api_key_env,
        max_iterations: 90,
        streaming: true,
        max_tokens: None,
        temperature: None,
        toolsets: vec![
            "core".into(),
            "web".into(),
            "terminal".into(),
            "memory".into(),
            "skills".into(),
        ],
        gateway_platforms: Vec::new(),
        gateway_host: "127.0.0.1".to_string(),
        gateway_port: 8080,
        save_trajectories: false,
        skip_memory: false,
        skip_context: false,
        vision_provider: None,
        vision_model: None,
        vision_base_url: None,
        vision_api_key_env: None,
        embedding_enabled: false,
        embedding_endpoint: None,
        embedding_model: None,
        embedding_api_key: None,
        embedding_dimension: None,
        language,
        raw: serde_yml::Value::Mapping(Default::default()),
    };

    if prompt_yes_no(
        "Configure vision routing now? (recommended if you use image analysis often)",
        !current_model_supports_vision(&model),
    )? {
        configure_vision_backend(&mut config)?;
    }

    // Configure embedding service (optional)
    if prompt_yes_no(
        "Configure embedding service for vector search? (improves semantic search)",
        false,
    )? {
        configure_embedding(&mut config)?;
    }

    save_current_config(home, config_path, &config)?;

    let i18n = I18n::for_language(&config.language);
    println!("\n✅  {} ({chosen_provider} / {model})", i18n.get("model.configured"));
    println!("   {} {}", i18n.get("common.config_path"), config_path.display());

    println!("\n──────────────────────────────────────────────────────────");
    println!("{} {}\n", i18n.get("gateway.section_title"), i18n.get("gateway.section_subtitle"));
    println!("  {}", i18n.get("common.tip_nous_hermes"));
    println!("  {}\n", i18n.get("common.skip_tip"));

    if prompt_yes_no(i18n.get("gateway.configure_web"), false)? {
        crate::gateway_setup::configure_for_path(config_path, None)
            .await
            .map_err(|e| anyhow::anyhow!("gateway setup: {e}"))?;
    } else {
        println!("  {}", i18n.get("common.skipped"));
    }

    println!("\n============================================================");
    println!("  {}", i18n.get("common.setup_complete"));
    println!("============================================================");
    println!("  {}", i18n.get("common.quick_start"));
    println!("    lingshu                      - 交互式聊天");
    println!("    lingshu -q \"explain Rust async\"  - 无头查询");
    println!("    lingshu doctor               - 验证配置");
    println!("    lingshu gateway configure    - 添加消息平台");
    println!("    lingshu migrate              - 从 hermes-agent 导入");
    println!();
    println!("  {}", i18n.get("common.tip_nous_hermes"));
    println!("    model: nousresearch/hermes-3-llama-3.1-405b");
    println!("    访问 https://openrouter.ai/nousresearch 查看所有模型变体。\n");

    Ok(())
}

// ─── Reconfigure Menu ─────────────────────────────────────────────────

async fn run_reconfigure_menu(home: &Path, config_path: &Path) -> anyhow::Result<()> {
    let current = load_current_config(config_path);
    let i18n = I18n::for_language(&current.language);
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║         {}            ║", i18n.get("setup.reconfigure_title"));
    println!("╚══════════════════════════════════════════════════════╝\n");
    println!("{} {}\n", i18n.get("setup.config_loaded"), config_path.display());

    let language_display = if current.language == "zh-CN" { "简体中文" } else { "English" };
    println!("  {} {}", i18n.get("setup.current_language"), language_display);
    if let Some(ref model) = current.model {
        println!("  {} {}", i18n.get("setup.current_model"), model);
    }
    if let Some(ref provider) = current.provider {
        println!("  {} {}", i18n.get("setup.current_provider"), provider);
    }
    match (
        current.vision_provider.as_deref(),
        current.vision_model.as_deref(),
    ) {
        (Some(provider), Some(model)) => println!("  {} {}/{}", i18n.get("setup.current_vision"), provider, model),
        _ => println!("  {} {}", i18n.get("setup.current_vision"), i18n.get("setup.vision_auto")),
    }
    println!();

    let menu = [
        i18n.get("setup.reconfigure_language"),
        i18n.get("setup.reconfigure_model"),
        i18n.get("setup.reconfigure_embedding"),
        i18n.get("setup.reconfigure_tools"),
        i18n.get("setup.reconfigure_web"),
        i18n.get("setup.reconfigure_gateway"),
        i18n.get("setup.reconfigure_agent"),
        i18n.get("setup.reconfigure_workspace"),
        i18n.get("setup.full_setup"),
        i18n.get("setup.exit"),
    ];

    let choice = prompt_select(i18n.get("setup.what_configure"), &menu, 9)
        .map_err(anyhow::Error::from)?;

    match choice {
        0 => {
            let new_language = prompt_language().map_err(|e| anyhow::anyhow!("language selection: {e}"))?;
            if new_language != current.language {
                let mut updated = current.clone();
                updated.language = new_language.clone();
                save_current_config(home, config_path, &updated)?;
                let new_i18n = I18n::for_language(&new_language);
                let display = if new_language == "zh-CN" { "简体中文" } else { "English" };
                println!("{}", new_i18n.get("setup.language_changed").replace("{language}", display));
            } else {
                println!("{}", i18n.get("setup.language_unchanged"));
            }
        }
        1 => run_section("model", home, config_path).await?,
        2 => run_section("embedding", home, config_path).await?,
        3 => run_section("tools", home, config_path).await?,
        4 => run_section("web", home, config_path).await?,
        5 => run_section("gateway", home, config_path).await?,
        6 => run_section("agent", home, config_path).await?,
        7 => run_section("workspace", home, config_path).await?,
        8 => {
            println!();
            run_fresh_setup(home, config_path).await?;
        }
        _ => {
            println!("{}", i18n.get("setup.no_changes"));
        }
    }

    Ok(())
}

// ─── Section-specific Reconfiguration ─────────────────────────────────

async fn run_section(section: &str, home: &Path, config_path: &Path) -> anyhow::Result<()> {
    let mut current = load_current_config(config_path);
    let i18n = I18n::for_language(&current.language);
    let label = SETUP_SECTIONS
        .iter()
        .find(|(k, _)| *k == section)
        .map(|(_, l)| *l)
        .unwrap_or(section);

    println!("\n◆ {}\n", i18n.get("setup.section_title"));

    match section {
        "model" => setup_model_section(&mut current)?,
        "embedding" => setup_embedding_section(&mut current)?,
        "tools" => {
            let run_web_wizard = setup_tools_section(&mut current)?;
            save_current_config(home, config_path, &current)?;
            if run_web_wizard {
                crate::web_setup::run(config_path)?;
            }
            return Ok(());
        }
        "web" => {
            save_current_config(home, config_path, &current)?;
            crate::web_setup::run(config_path)?;
            return Ok(());
        }
        "gateway" => setup_gateway_section(&mut current, config_path).await?,
        "agent" => setup_agent_section(&mut current)?,
        "workspace" => setup_workspace_section(&mut current)?,
        _ => anyhow::bail!("Unknown section: {section}"),
    }

    // Write back the updated config
    save_current_config(home, config_path, &current)?;
    println!("\n✅ {label} configuration updated!");
    println!("  Config: {}", config_path.display());

    Ok(())
}

/// Setup the model & provider section.
fn setup_model_section(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);
    if let Some(ref provider) = config.provider {
        println!("  {}", i18n.get("model.current_provider").replace("{provider}", provider));
    }
    if let Some(ref model) = config.model {
        println!("  {}", i18n.get("model.current_model").replace("{model}", model));
    }
    println!();

    let choice = prompt_yes_no(i18n.get("model.change_provider"), true)?;
    if choice {
        let selection = choose_provider_interactively(&config.language)?;
        config.provider = Some(selection.provider_id);
        config.model = Some(selection.model);
        if selection.base_url.is_some() {
            config.base_url = selection.base_url;
        }
        if selection.api_key_env.is_some() {
            config.api_key_env = selection.api_key_env;
        }
        println!("  {}", i18n.get("model.provider_updated"));
    }

    // Allow changing model even if provider unchanged
    let change_model = prompt_yes_no(i18n.get("model.change_model"), !choice)?;
    if change_model {
        let current = config.model.as_deref().unwrap_or("(none)");
        let input = prompt_line(&format!("  {}", i18n.get("model.enter_model_prompt").replace("{current}", current)))?;
        let trimmed = input.trim();
        if !trimmed.is_empty() {
            config.model = Some(trimmed.to_string());
        }
    }

    // Configure custom base URL for OpenAI-compatible endpoints
    let current_base_url = config.base_url.as_deref().unwrap_or("(default)");
    let change_base_url = prompt_yes_no(&format!("{} ({})", i18n.get("model.configure_base_url"), current_base_url), false)?;
    if change_base_url {
        let input = prompt_line(&format!("  {}", i18n.get("model.base_url_prompt").replace("{current}", "https://api.openai.com/v1")))?;
        let trimmed = input.trim();
        if !trimmed.is_empty() {
            config.base_url = Some(trimmed.to_string());
        } else {
            config.base_url = None;
        }
    }

    // Configure custom API key environment variable
    let current_api_key_env = config.api_key_env.as_deref().unwrap_or("(default)");
    let change_api_key_env = prompt_yes_no(&format!("{} ({})", i18n.get("model.configure_api_key"), current_api_key_env), false)?;
    if change_api_key_env {
        let input = prompt_line(&format!("  {}", i18n.get("model.api_key_env_prompt2").replace("{current}", "OPENAI_API_KEY")))?;
        let trimmed = input.trim();
        if !trimmed.is_empty() {
            if is_valid_env_var_name(trimmed) {
                config.api_key_env = Some(trimmed.to_string());
            } else {
                println!("  ! Invalid environment variable name. Using default OPENAI_API_KEY.");
                config.api_key_env = Some("OPENAI_API_KEY".to_string());
            }
        } else {
            config.api_key_env = None;
        }
    }

    let current_vision = match (
        config.vision_provider.as_deref(),
        config.vision_model.as_deref(),
    ) {
        (Some(provider), Some(model)) => format!("{provider}/{model}"),
        _ => "auto".to_string(),
    };
    println!("  {}", i18n.get("model.current_vision").replace("{mode}", &current_vision));
    if prompt_yes_no(i18n.get("model.configure_vision"), false)? {
        configure_vision_backend(config)?;
    }

    // Max iterations
    let change_iter = prompt_yes_no(i18n.get("model.change_max_iterations"), false)?;
    if change_iter {
        let current = config.max_iterations;
        let input = prompt_line(&format!("  {}", i18n.get("model.max_iterations_prompt").replace("{current}", &current.to_string())))?;
        if let Ok(n) = input.trim().parse::<u32>() {
            config.max_iterations = n;
        }
    }

    // Max tokens
    let current_max_tokens = config.max_tokens.map(|n| n.to_string()).unwrap_or_else(|| "auto".to_string());
    let change_max_tokens = prompt_yes_no(&format!("{} ({})", i18n.get("model.change_max_tokens"), current_max_tokens), false)?;
    if change_max_tokens {
        let input = prompt_line(&format!("  {}", i18n.get("model.max_tokens_prompt").replace("{default}", "4096")))?;
        if let Ok(n) = input.trim().parse::<u32>() {
            config.max_tokens = Some(n);
        } else if input.trim().is_empty() {
            config.max_tokens = None;
        }
    }

    // Temperature
    let current_temp = config.temperature.map(|n| format!("{:.2}", n)).unwrap_or_else(|| "auto".to_string());
    let change_temp = prompt_yes_no(&format!("{} ({})", i18n.get("model.change_temperature"), current_temp), false)?;
    if change_temp {
        let input = prompt_line(&format!("  {}", i18n.get("model.temperature_prompt").replace("{default}", "0.7")))?;
        if let Ok(n) = input.trim().parse::<f32>() {
            if n >= 0.0 && n <= 2.0 {
                config.temperature = Some(n);
            } else {
                println!("  ! Temperature must be between 0.0 and 2.0. Using default.");
                config.temperature = None;
            }
        } else if input.trim().is_empty() {
            config.temperature = None;
        }
    }

    // Streaming toggle
    let change_streaming = prompt_yes_no(&format!("{} ({})", i18n.get("model.change_streaming"), if config.streaming { "enabled" } else { "disabled" }), false)?;
    if change_streaming {
        config.streaming = prompt_yes_no(i18n.get("model.streaming_prompt"), config.streaming)?;
    }

    Ok(())
}

fn configure_vision_backend(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);
    let current_model = config.model.as_deref().unwrap_or("unknown");
    let current_supports_vision = current_model_supports_vision(current_model);
    println!();
    println!("  {}", i18n.get("vision.title"));
    if current_supports_vision {
        println!("  {}", i18n.get("vision.supports_vision"));
    } else {
        println!("  {}", i18n.get("vision.no_vision"));
        println!("    {}", i18n.get("vision.recommend_dedicated"));
    }

    let choices = [
        i18n.get("vision.auto_choice"),
        i18n.get("vision.dedicated_choice"),
        i18n.get("vision.custom_choice"),
    ];
    let default_idx = if current_supports_vision { 0 } else { 1 };
    let choice = prompt_select(i18n.get("vision.choose_routing"), &choices, default_idx)
        .map_err(|e| anyhow::anyhow!("vision routing selection: {e}"))?;

    match choice {
        0 => {
            config.vision_provider = None;
            config.vision_model = None;
            config.vision_base_url = None;
            config.vision_api_key_env = None;
            println!("  {}", i18n.get("vision.routing_auto"));
        }
        1 => {
            let options = available_vision_model_options();
            let mut labels: Vec<String> = options
                .iter()
                .map(|option| format!("{}  —  {}", option.selection_spec, option.detail))
                .collect();
            labels.push(i18n.get("vision.enter_manually").to_string());
            let idx = prompt_select(
                i18n.get("vision.select_dedicated"),
                &labels
                    .iter()
                    .map(|label| label.as_str())
                    .collect::<Vec<_>>(),
                0,
            )
            .map_err(|e| anyhow::anyhow!("vision model selection: {e}"))?;

            let selected = if idx < options.len() {
                options[idx].selection_spec.clone()
            } else {
                let current = match (
                    config.vision_provider.as_deref(),
                    config.vision_model.as_deref(),
                ) {
                    (Some(provider), Some(model)) => format!("{provider}/{model}"),
                    _ => String::new(),
                };
                let prompt = if current.is_empty() {
                    "  Vision model [provider/model]: ".to_string()
                } else {
                    format!("  {}", i18n.get("vision.vision_model_prompt").replace("{current}", &current))
                };
                let input = prompt_line(&prompt)?;
                let manual = if input.trim().is_empty() && !current.is_empty() {
                    current
                } else {
                    input.trim().to_string()
                };
                if manual.is_empty() {
                    anyhow::bail!("{}", i18n.get("vision.vision_model_empty"));
                }
                manual
            };

            let (provider, model) = parse_selection_spec(&selected)
                .ok_or_else(|| anyhow::anyhow!("invalid vision model '{selected}'"))?;
            config.vision_provider = Some(canonical_provider(&provider));
            config.vision_model = Some(model);
            config.vision_base_url = None;
            config.vision_api_key_env = None;
            println!("  {}", i18n.get("vision.vision_model_configured").replace("{selected}", &selected));
        }
        2 => {
            let base_url = prompt_line(&format!("  {}", i18n.get("vision.base_url_prompt")))?;
            let base_url = if base_url.trim().is_empty() {
                "https://api.openai.com/v1".to_string()
            } else {
                sanitize_input(base_url.trim().to_string())
            };
            let provider = prompt_line(&format!("  {}", i18n.get("vision.provider_label_prompt")))?;
            let provider = if provider.trim().is_empty() {
                "openai".to_string()
            } else {
                sanitize_input(provider.trim().to_string())
            };
            let model = prompt_line(&format!("  {}", i18n.get("vision.vision_model_prompt2")))?;
            let model = if model.trim().is_empty() {
                "gpt-4o".to_string()
            } else {
                sanitize_input(model.trim().to_string())
            };
            let api_key_env = prompt_line(&format!("  {}", i18n.get("vision.api_key_env_prompt")))?;
            let api_key_env = if api_key_env.trim().is_empty() {
                Some("OPENAI_API_KEY".to_string())
            } else {
                Some(sanitize_input(api_key_env.trim().to_string()))
            };
            config.vision_provider = Some(canonical_provider(&provider));
            config.vision_model = Some(model);
            config.vision_base_url = Some(base_url);
            config.vision_api_key_env = api_key_env;
            println!("  {}", i18n.get("vision.custom_configured"));
        }
        _ => unreachable!("dialoguer select returned out-of-range index"),
    }

    Ok(())
}

/// Setup the toolsets section. Returns true when the web setup wizard should run next.
fn setup_tools_section(config: &mut CurrentConfig) -> anyhow::Result<bool> {
    let i18n = I18n::for_language(&config.language);
    let had_web = config.toolsets.iter().any(|t| t == "web");
    let available = [
        "core", "web", "terminal", "memory", "skills", "browser", "voice",
    ];
    let available_labels: Vec<String> = available.iter().map(|ts| i18n.get_toolset(ts).to_string()).collect();
    let enabled_labels: Vec<String> = config.toolsets.iter().map(|ts| i18n.get_toolset(ts).to_string()).collect();
    println!("  {}", i18n.get("tools.available_list").replace("{list}", &available_labels.join(", ")));
    println!("  {}", i18n.get("tools.currently_enabled").replace("{list}", &enabled_labels.join(", ")));
    println!();

    let change = prompt_yes_no(i18n.get("tools.reconfigure"), true)?;
    if change {
        let mut enabled = Vec::new();
        for ts in &available {
            let is_on = config.toolsets.iter().any(|t| t == ts);
            let on = prompt_yes_no(&format!("  {}", i18n.get("tools.enable_toolset").replace("{toolset}", ts)), is_on)?;
            if on {
                enabled.push(ts.to_string());
            }
        }
        config.toolsets = enabled;
    }

    let has_web = config.toolsets.iter().any(|t| t == "web");
    if !has_web {
        return Ok(false);
    }
    let run_wizard = if !had_web {
        prompt_yes_no(i18n.get("tools.web_enabled_first"), true)?
    } else {
        prompt_yes_no(i18n.get("tools.web_configure_now"), false)?
    };
    Ok(run_wizard)
}

/// Setup the gateway / messaging platforms section.
///
/// WHY delegates to gateway_setup: the gateway wizard already has rich
/// per-platform flows (token prompts, allowed users, home channels).
/// Calling it from here eliminates duplication (DRY) and keeps both
/// code-paths automatically in sync.
///
/// WHY full catalog: we now use `gateway_catalog::collect_platform_diagnostics`
/// so the wizard always reflects the actual set of supported adapters.
async fn setup_gateway_section(config: &mut CurrentConfig, config_path: &Path) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);
    // Load AppConfig for rich status display from the full platform catalog.
    let app_config = if config_path.exists() {
        lingshu_core::AppConfig::load_from(config_path).unwrap_or_default()
    } else {
        lingshu_core::AppConfig::default()
    };

    // Show all platforms using the full catalog (not a hardcoded subset).
    let diagnostics = crate::gateway_catalog::collect_platform_diagnostics(&app_config);
    println!("  {}", i18n.get("gateway.platform_status"));
    println!("  ────────────────");
    for d in &diagnostics {
        let platform_name = i18n.get_platform(d.id).to_string();
        println!("    {:<10} {:<20} {}", platform_name, d.state.label(), d.detail);
    }
    println!();
    println!(
        "  {}",
        i18n.get("gateway.gateway_bind").replace("{host}", &app_config.gateway.host).replace("{port}", &app_config.gateway.port.to_string())
    );
    println!();

    let action = prompt_select(
        i18n.get("gateway.what_do"),
        &[
            i18n.get("gateway.configure_detail"),
            i18n.get("gateway.quick_toggle"),
            i18n.get("gateway.update_host_port"),
            i18n.get("gateway.done_skip"),
        ],
        0,
    )?;

    match action {
        0 => {
            // Launch the full gateway configure wizard (DRY — reuses gateway_setup).
            // configure_for_path saves the config itself; we reload raw afterwards
            // so that save_current_config does not clobber the detailed platform
            // configs written by the gateway wizard.
            crate::gateway_setup::configure_for_path(config_path, None).await?;
            let reloaded = load_current_config(config_path);
            config.gateway_platforms = reloaded.gateway_platforms;
            config.gateway_host = reloaded.gateway_host;
            config.gateway_port = reloaded.gateway_port;
            config.raw = reloaded.raw;
        }
        1 => {
            // Quick toggle using the full catalog — no more hardcoded 7-platform list.
            let mut enabled = Vec::new();
            for d in &diagnostics {
                if d.id == "api_server" || d.id == "webhook" {
                    // env-only adapters: skip yes/no toggle — gateway configure handles them
                    continue;
                }
                let is_on = config.gateway_platforms.iter().any(|p| p == d.id);
                let platform_name = i18n.get_platform(d.id).to_string();
                let on = prompt_yes_no(&format!("  {}", i18n.get("gateway.enable_platform").replace("{platform}", &platform_name)), is_on)?;
                if on {
                    enabled.push(d.id.to_string());
                }
            }
            config.gateway_platforms = enabled;
            println!();
            println!("  {}", i18n.get("gateway.for_tokens"));
            println!("    lingshu gateway configure");
        }
        2 => {
            let new_host = prompt_line(&format!("  {}", i18n.get("gateway.host_prompt").replace("{host}", &config.gateway_host)))?;
            let trimmed = new_host.trim();
            if !trimmed.is_empty() {
                config.gateway_host = trimmed.to_string();
            }
            let new_port = prompt_line(&format!("  {}", i18n.get("gateway.port_prompt").replace("{port}", &config.gateway_port.to_string())))?;
            if let Ok(p) = new_port.trim().parse::<u16>()
                && p > 0
            {
                config.gateway_port = p;
            }
        }
        _ => {
            println!("  {}", i18n.get("gateway.skipped"));
        }
    }

    Ok(())
}

/// Setup the agent settings section.
fn setup_agent_section(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);
    println!("  {}", i18n.get("agent.streaming").replace("{value}", &config.streaming.to_string()));
    println!("  {}", i18n.get("agent.save_trajectories").replace("{value}", &config.save_trajectories.to_string()));
    println!("  {}", i18n.get("agent.skip_memory").replace("{value}", &config.skip_memory.to_string()));
    println!("  {}", i18n.get("agent.skip_context").replace("{value}", &config.skip_context.to_string()));
    println!();

    let streaming = prompt_yes_no(i18n.get("agent.enable_streaming"), config.streaming)?;
    config.streaming = streaming;

    let trajectories = prompt_yes_no(i18n.get("agent.enable_trajectories"), config.save_trajectories)?;
    config.save_trajectories = trajectories;

    let memory = prompt_yes_no(i18n.get("agent.enable_memory"), !config.skip_memory)?;
    config.skip_memory = !memory;

    let context = prompt_yes_no(i18n.get("agent.load_context"), !config.skip_context)?;
    config.skip_context = !context;

    Ok(())
}

/// Setup the vector embedding section.
fn setup_embedding_section(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);

    println!("  {}", i18n.get("embedding.current_status").replace("{status}", if config.embedding_enabled { i18n.get("common.enabled") } else { i18n.get("common.disabled") }));
    if config.embedding_enabled {
        if let Some(ref endpoint) = config.embedding_endpoint {
            println!("  {}", i18n.get("embedding.current_endpoint").replace("{endpoint}", endpoint));
        }
        if let Some(ref model) = config.embedding_model {
            println!("  {}", i18n.get("embedding.current_model").replace("{model}", model));
        }
        if let Some(dimension) = config.embedding_dimension {
            println!("  {}", i18n.get("embedding.current_dimension").replace("{dimension}", &dimension.to_string()));
        }
    }
    println!();

    let enable = prompt_yes_no(i18n.get("embedding.enable"), config.embedding_enabled)?;

    if enable {
        if config.embedding_enabled {
            if prompt_yes_no(i18n.get("embedding.reconfigure"), false)? {
                configure_embedding(config)?;
            }
        } else {
            configure_embedding(config)?;
        }
    } else {
        config.embedding_enabled = false;
        config.embedding_endpoint = None;
        config.embedding_model = None;
        config.embedding_api_key = None;
        config.embedding_dimension = None;
        println!("  {}", i18n.get("embedding.disabled"));
    }

    Ok(())
}

/// Setup the workspace section.
fn setup_workspace_section(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);

    let current_home = std::env::var("LINGSHU_HOME").unwrap_or_else(|_| {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".lingshu")
            .to_string_lossy()
            .to_string()
    });

    println!("  {}", i18n.get("workspace.current_home").replace("{path}", &current_home));
    println!();

    let change_home = prompt_yes_no(i18n.get("workspace.change_home"), false)?;
    if change_home {
        let new_home = prompt_line(&format!("  {}", i18n.get("workspace.home_prompt").replace("{default}", &current_home)))?;
        let trimmed = new_home.trim();
        if !trimmed.is_empty() {
            unsafe {
                std::env::set_var("LINGSHU_HOME", trimmed);
            }
            println!("  {}", i18n.get("workspace.home_changed").replace("{path}", trimmed));
            println!("  {}", i18n.get("workspace.restart_required"));
        }
    }

    Ok(())
}

// ─── Config Load/Save Helpers ─────────────────────────────────────────

/// Simplified view of the config for the setup wizard.
///
/// WHY not AppConfig directly: setup.rs lives in lingshu-cli and we
/// want a lightweight YAML round-trip that preserves unknown keys.
#[derive(Clone)]
struct CurrentConfig {
    model: Option<String>,
    provider: Option<String>,
    base_url: Option<String>,
    api_key_env: Option<String>,
    max_iterations: u32,
    streaming: bool,
    max_tokens: Option<u32>,
    temperature: Option<f32>,
    toolsets: Vec<String>,
    gateway_platforms: Vec<String>,
    gateway_host: String,
    gateway_port: u16,
    save_trajectories: bool,
    skip_memory: bool,
    skip_context: bool,
    vision_provider: Option<String>,
    vision_model: Option<String>,
    vision_base_url: Option<String>,
    vision_api_key_env: Option<String>,
    /// Embedding configuration (optional)
    embedding_enabled: bool,
    embedding_endpoint: Option<String>,
    embedding_model: Option<String>,
    embedding_api_key: Option<String>,
    embedding_dimension: Option<usize>,
    /// UI language tag
    language: String,
    /// Raw YAML for round-tripping fields we don't edit.
    raw: serde_yml::Value,
}

fn load_current_config(config_path: &Path) -> CurrentConfig {
    let raw: serde_yml::Value = if config_path.exists() {
        let content = std::fs::read_to_string(config_path).unwrap_or_default();
        serde_yml::from_str(&content).unwrap_or(serde_yml::Value::Mapping(Default::default()))
    } else {
        serde_yml::Value::Mapping(Default::default())
    };

    let model = raw
        .get("model")
        .and_then(|m| m.get("default_model").or_else(|| m.get("default")))
        .and_then(|v| v.as_str())
        .map(String::from);

    let provider = raw
        .get("model")
        .and_then(|m| m.get("provider"))
        .and_then(|v| v.as_str())
        .map(String::from)
        .or_else(|| {
            raw.get("provider")
                .and_then(|v| v.as_str())
                .map(String::from)
        });

    let base_url = raw
        .get("model")
        .and_then(|m| m.get("base_url"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let api_key_env = raw
        .get("model")
        .and_then(|m| m.get("api_key_env"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let max_iterations = raw
        .get("model")
        .and_then(|m| m.get("max_iterations"))
        .and_then(|v| v.as_u64())
        .unwrap_or(90) as u32;

    let streaming = raw
        .get("model")
        .and_then(|m| m.get("streaming"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let max_tokens = raw
        .get("model")
        .and_then(|m| m.get("max_tokens"))
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);

    let temperature = raw
        .get("model")
        .and_then(|m| m.get("temperature"))
        .and_then(|v| v.as_f64())
        .map(|n| n as f32);

    let toolsets = raw
        .get("tools")
        .and_then(|t| t.get("enabled_toolsets"))
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                "core".into(),
                "web".into(),
                "terminal".into(),
                "memory".into(),
                "skills".into(),
            ]
        });

    let gateway_platforms = raw
        .get("gateway")
        .and_then(|g| g.get("enabled_platforms"))
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let gateway_host = raw
        .get("gateway")
        .and_then(|g| g.get("host"))
        .and_then(|v| v.as_str())
        .unwrap_or("127.0.0.1")
        .to_string();

    let gateway_port = raw
        .get("gateway")
        .and_then(|g| g.get("port"))
        .and_then(|v| v.as_u64())
        .unwrap_or(8080) as u16;

    let save_trajectories = raw
        .get("agent")
        .and_then(|a| a.get("save_trajectories"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let skip_memory = raw
        .get("agent")
        .and_then(|a| a.get("skip_memory"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let skip_context = raw
        .get("agent")
        .and_then(|a| a.get("skip_context_files"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let vision_provider = raw
        .get("auxiliary")
        .and_then(|aux| aux.get("provider"))
        .and_then(|v| v.as_str())
        .map(canonical_provider);

    let vision_model = raw
        .get("auxiliary")
        .and_then(|aux| aux.get("model"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let vision_base_url = raw
        .get("auxiliary")
        .and_then(|aux| aux.get("base_url"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let vision_api_key_env = raw
        .get("auxiliary")
        .and_then(|aux| aux.get("api_key_env"))
        .and_then(|v| v.as_str())
        .map(String::from);

    // Load embedding config
    let embedding_enabled = raw
        .get("embedding")
        .and_then(|e| e.get("enabled"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let embedding_endpoint = raw
        .get("embedding")
        .and_then(|e| e.get("primary"))
        .and_then(|p| p.get("endpoint"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let embedding_model = raw
        .get("embedding")
        .and_then(|e| e.get("primary"))
        .and_then(|p| p.get("model"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let embedding_api_key = raw
        .get("embedding")
        .and_then(|e| e.get("primary"))
        .and_then(|p| p.get("api_key"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let embedding_dimension = raw
        .get("embedding")
        .and_then(|e| e.get("primary"))
        .and_then(|p| p.get("dimension"))
        .and_then(|v| v.as_u64())
        .map(|d| d as usize);

    let language = raw
        .get("display")
        .and_then(|d| d.get("language"))
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_else(|| "en-US".to_string());

    CurrentConfig {
        model,
        provider,
        base_url,
        api_key_env,
        max_iterations,
        streaming,
        max_tokens,
        temperature,
        toolsets,
        gateway_platforms,
        gateway_host,
        gateway_port,
        save_trajectories,
        skip_memory,
        skip_context,
        vision_provider,
        vision_model,
        vision_base_url,
        vision_api_key_env,
        embedding_enabled,
        embedding_endpoint,
        embedding_model,
        embedding_api_key,
        embedding_dimension,
        language,
        raw,
    }
}

/// Configure embedding service for vector search
fn configure_embedding(config: &mut CurrentConfig) -> anyhow::Result<()> {
    let i18n = I18n::for_language(&config.language);
    println!("\n{}", i18n.get("embedding.title"));
    println!("   {}\n", i18n.get("embedding.subtitle"));

    // Endpoint
    println!("{}", i18n.get("embedding.common_endpoints"));
    println!("  {}", i18n.get("embedding.siliconflow"));
    println!("  {}", i18n.get("embedding.openai"));
    println!("  {}\n", i18n.get("embedding.ollama"));

    let endpoint = prompt_input(
        i18n.get("embedding.endpoint_prompt"),
        Some("https://api.siliconflow.cn/v1/embeddings"),
    )?;
    config.embedding_endpoint = Some(endpoint);

    // Model
    println!("\n{}", i18n.get("embedding.common_models"));
    println!("  {}", i18n.get("embedding.bge_model"));
    println!("  {}", i18n.get("embedding.openai_model"));
    println!("  {}\n", i18n.get("embedding.nomic_model"));

    let model = prompt_input(
        i18n.get("embedding.model_prompt"),
        Some("BAAI/bge-reranker-v2-m3"),
    )?;
    config.embedding_model = Some(model);

    // Dimension
    let dimension_str = prompt_input(
        i18n.get("embedding.dimension_prompt"),
        Some("1024"),
    )?;
    config.embedding_dimension = dimension_str.parse().ok();

    // API Key
    println!("\n{}", i18n.get("embedding.api_key_hint"));
    let api_key = prompt_input_optional(i18n.get("embedding.api_key_prompt"))?;
    config.embedding_api_key = api_key;

    config.embedding_enabled = true;

    println!("\n{}", i18n.get("embedding.configured"));
    Ok(())
}

fn save_current_config(
    home: &Path,
    config_path: &Path,
    config: &CurrentConfig,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(home)?;
    std::fs::create_dir_all(home.join("memories"))?;
    std::fs::create_dir_all(home.join("skills"))?;

    // Build YAML from current values, preserving any unknown keys
    let mut root = match &config.raw {
        serde_yml::Value::Mapping(m) => m.clone(),
        _ => serde_yml::Mapping::new(),
    };

    // Model section
    let mut model_map = root
        .get(serde_yml::Value::String("model".into()))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();

    if let Some(ref m) = config.model {
        model_map.insert(
            serde_yml::Value::String("default".into()),
            serde_yml::Value::String(m.clone()),
        );
    }
    model_map.insert(
        serde_yml::Value::String("max_iterations".into()),
        serde_yml::Value::Number(config.max_iterations.into()),
    );
    model_map.insert(
        serde_yml::Value::String("streaming".into()),
        serde_yml::Value::Bool(config.streaming),
    );
    if let Some(max_tokens) = config.max_tokens {
        model_map.insert(
            serde_yml::Value::String("max_tokens".into()),
            serde_yml::Value::Number(max_tokens.into()),
        );
    }
    if let Some(temp) = config.temperature {
        model_map.insert(
            serde_yml::Value::String("temperature".into()),
            serde_yml::Value::Number(serde_yml::Number::from(temp as f64)),
        );
    }
    if let Some(ref base_url) = config.base_url {
        model_map.insert(
            serde_yml::Value::String("base_url".into()),
            serde_yml::Value::String(base_url.clone()),
        );
    }
    if let Some(ref api_key_env) = config.api_key_env {
        model_map.insert(
            serde_yml::Value::String("api_key_env".into()),
            serde_yml::Value::String(api_key_env.clone()),
        );
    }
    root.insert(
        serde_yml::Value::String("model".into()),
        serde_yml::Value::Mapping(model_map),
    );

    // Provider
    if let Some(ref p) = config.provider {
        root.insert(
            serde_yml::Value::String("provider".into()),
            serde_yml::Value::String(p.clone()),
        );
    }

    // Tools section
    let mut tools_map = root
        .get(serde_yml::Value::String("tools".into()))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();
    tools_map.insert(
        serde_yml::Value::String("enabled_toolsets".into()),
        serde_yml::Value::Sequence(
            config
                .toolsets
                .iter()
                .map(|t| serde_yml::Value::String(t.clone()))
                .collect(),
        ),
    );
    root.insert(
        serde_yml::Value::String("tools".into()),
        serde_yml::Value::Mapping(tools_map),
    );

    // Gateway section
    let mut gw_map = root
        .get(serde_yml::Value::String("gateway".into()))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();
    gw_map.insert(
        serde_yml::Value::String("enabled_platforms".into()),
        serde_yml::Value::Sequence(
            config
                .gateway_platforms
                .iter()
                .map(|p| serde_yml::Value::String(p.clone()))
                .collect(),
        ),
    );
    gw_map.insert(
        serde_yml::Value::String("host".into()),
        serde_yml::Value::String(config.gateway_host.clone()),
    );
    gw_map.insert(
        serde_yml::Value::String("port".into()),
        serde_yml::Value::Number(config.gateway_port.into()),
    );
    root.insert(
        serde_yml::Value::String("gateway".into()),
        serde_yml::Value::Mapping(gw_map),
    );

    // Agent section
    let mut agent_map = root
        .get(serde_yml::Value::String("agent".into()))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();
    agent_map.insert(
        serde_yml::Value::String("save_trajectories".into()),
        serde_yml::Value::Bool(config.save_trajectories),
    );
    agent_map.insert(
        serde_yml::Value::String("skip_memory".into()),
        serde_yml::Value::Bool(config.skip_memory),
    );
    agent_map.insert(
        serde_yml::Value::String("skip_context_files".into()),
        serde_yml::Value::Bool(config.skip_context),
    );
    root.insert(
        serde_yml::Value::String("agent".into()),
        serde_yml::Value::Mapping(agent_map),
    );

    let has_auxiliary = config
        .vision_provider
        .as_deref()
        .is_some_and(|v| !v.trim().is_empty())
        || config
            .vision_model
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
        || config
            .vision_base_url
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
        || config
            .vision_api_key_env
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty());

    if has_auxiliary {
        let mut auxiliary_map = root
            .get(serde_yml::Value::String("auxiliary".into()))
            .and_then(|v| v.as_mapping())
            .cloned()
            .unwrap_or_default();

        if let Some(ref provider) = config.vision_provider {
            auxiliary_map.insert(
                serde_yml::Value::String("provider".into()),
                serde_yml::Value::String(provider.clone()),
            );
        }
        if let Some(ref model) = config.vision_model {
            auxiliary_map.insert(
                serde_yml::Value::String("model".into()),
                serde_yml::Value::String(model.clone()),
            );
        }
        if let Some(ref base_url) = config.vision_base_url {
            auxiliary_map.insert(
                serde_yml::Value::String("base_url".into()),
                serde_yml::Value::String(base_url.clone()),
            );
        }
        if let Some(ref api_key_env) = config.vision_api_key_env {
            auxiliary_map.insert(
                serde_yml::Value::String("api_key_env".into()),
                serde_yml::Value::String(api_key_env.clone()),
            );
        }
        root.insert(
            serde_yml::Value::String("auxiliary".into()),
            serde_yml::Value::Mapping(auxiliary_map),
        );
    } else {
        let auxiliary_key = serde_yml::Value::String("auxiliary".into());
        root.remove(&auxiliary_key);
    }

    // Embedding section
    if config.embedding_enabled {
        let mut embedding_map = serde_yml::Mapping::new();
        embedding_map.insert(
            serde_yml::Value::String("enabled".into()),
            serde_yml::Value::Bool(true),
        );

        let mut primary_map = serde_yml::Mapping::new();
        if let Some(ref endpoint) = config.embedding_endpoint {
            primary_map.insert(
                serde_yml::Value::String("endpoint".into()),
                serde_yml::Value::String(endpoint.clone()),
            );
        }
        if let Some(ref model) = config.embedding_model {
            primary_map.insert(
                serde_yml::Value::String("model".into()),
                serde_yml::Value::String(model.clone()),
            );
        }
        if let Some(ref api_key) = config.embedding_api_key {
            primary_map.insert(
                serde_yml::Value::String("api_key".into()),
                serde_yml::Value::String(api_key.clone()),
            );
        }
        if let Some(dimension) = config.embedding_dimension {
            primary_map.insert(
                serde_yml::Value::String("dimension".into()),
                serde_yml::Value::Number(dimension.into()),
            );
        }
        embedding_map.insert(
            serde_yml::Value::String("primary".into()),
            serde_yml::Value::Mapping(primary_map),
        );
        root.insert(
            serde_yml::Value::String("embedding".into()),
            serde_yml::Value::Mapping(embedding_map),
        );
    } else {
        let embedding_key = serde_yml::Value::String("embedding".into());
        root.remove(&embedding_key);
    }

    let mut display_map = root
        .get(serde_yml::Value::String("display".into()))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();
    display_map.insert(
        serde_yml::Value::String("language".into()),
        serde_yml::Value::String(config.language.clone()),
    );
    root.insert(
        serde_yml::Value::String("display".into()),
        serde_yml::Value::Mapping(display_map),
    );

    let yaml = serde_yml::to_string(&serde_yml::Value::Mapping(root))
        .map_err(|e| anyhow::anyhow!("failed to serialize config: {e}"))?;

    // Prepend a helpful header comment
    let header = "# Lingshu configuration\n\
                  # Edit this file to customize your setup.\n\
                  # Run `lingshu doctor` to validate.\n\n";
    std::fs::write(config_path, format!("{header}{yaml}"))?;

    Ok(())
}

// ─── Interactive Helpers ──────────────────────────────────────────────

/// Interactive provider selection using dialoguer Select.
///
/// All configured providers are shown so users are not surprised by hidden
/// options. Providers that already have an API key set in the environment are
/// listed first with a "detected" marker. Local providers are also grouped
/// near the top. Custom OpenAI-compatible endpoints are supported at the end
/// of the list and return extra configuration (base URL, API key env var).
fn choose_provider_interactively(language: &str) -> anyhow::Result<ProviderSelection> {
    let i18n = I18n::for_language(language);

    let remote_providers = list_providers_from_catalog();
    let local_providers = list_local_providers();

    // Split remote providers by whether their API key is already available.
    let mut detected_remote: Vec<(String, String, String)> = Vec::new(); // env, id, name
    let mut other_remote: Vec<(String, String, String)> = Vec::new();
    for (env, id, name) in remote_providers {
        if env.is_empty()
            || std::env::var(&env)
                .map(|value| !value.trim().is_empty())
                .unwrap_or(false)
        {
            detected_remote.push((env, id, name));
        } else {
            other_remote.push((env, id, name));
        }
    }

    let mut items: Vec<String> = Vec::new();
    let mut choices: Vec<ProviderMenuItem> = Vec::new();

    // 1. Detected remote providers (no key required or env var set).
    for (env, id, name) in &detected_remote {
        let marker = if env.is_empty() {
            i18n.get("model.no_key_needed")
        } else {
            i18n.get("model.provider_detected")
        };
        items.push(format!("{name} ({id}){marker}"));
        choices.push(ProviderMenuItem::Remote {
            env_var: env.clone(),
            provider_id: id.clone(),
            name: name.clone(),
        });
    }

    // 2. Local providers (no API key needed).
    for (id, name) in &local_providers {
        items.push(format!("{name} ({id}){}", i18n.get("model.no_key_needed")));
        choices.push(ProviderMenuItem::Local {
            provider_id: id.clone(),
            name: name.clone(),
        });
    }

    // 3. Remaining remote providers (key not yet configured).
    for (env, id, name) in &other_remote {
        items.push(format!("{name} ({id})"));
        choices.push(ProviderMenuItem::Remote {
            env_var: env.clone(),
            provider_id: id.clone(),
            name: name.clone(),
        });
    }

    // 4. Custom OpenAI-compatible endpoint.
    items.push(i18n.get("model.custom_endpoint").to_string());
    choices.push(ProviderMenuItem::Custom);

    println!();
    println!("  {}", i18n.get("model.nous_hermes_hint"));
    println!("  {}", i18n.get("model.nous_hermes_hint2"));
    println!();

    let choice = prompt_select(
        i18n.get("model.choose_provider"),
        &items.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        0,
    )
    .map_err(|e| anyhow::anyhow!("provider selection: {e}"))?;

    match &choices[choice] {
        ProviderMenuItem::Remote {
            env_var,
            provider_id,
            name,
        } => {
            println!("  {}", i18n.get("model.selected").replace("{name}", name));

            if env_var.is_empty() || std::env::var(env_var).is_ok() {
                if !env_var.is_empty() {
                    println!(
                        "  {}",
                        i18n.get("model.env_already_set")
                            .replace("${env_var}", env_var)
                    );
                }
            } else {
                let key = prompt_secret(&format!(
                    "  {}",
                    i18n.get("model.api_key_prompt").replace("{name}", name)
                ))?;
                if !key.trim().is_empty() {
                    save_env_key(env_var, key.trim())?;
                }
            }

            Ok(ProviderSelection {
                provider_id: provider_id.clone(),
                model: default_model(provider_id),
                base_url: None,
                api_key_env: None,
            })
        }
        ProviderMenuItem::Local { provider_id, name } => {
            println!("  {}", i18n.get("model.selected").replace("{name}", name));
            println!("  Make sure the service is running locally.");
            Ok(ProviderSelection {
                provider_id: provider_id.clone(),
                model: default_model(provider_id),
                base_url: None,
                api_key_env: None,
            })
        }
        ProviderMenuItem::Custom => {
            println!("  {}", i18n.get("model.selected").replace("{name}", &i18n.get("model.custom_endpoint")));

            let api_key_env = prompt_line("  API key env var [OPENAI_API_KEY]: ")?;
            let api_key_env = if api_key_env.trim().is_empty() {
                "OPENAI_API_KEY".to_string()
            } else {
                sanitize_input(api_key_env.trim().to_string())
            };

            if std::env::var(&api_key_env).is_ok() {
                println!("  ✓ ${api_key_env} already set in environment");
            } else {
                let key = prompt_secret(&format!("  API key for ${api_key_env}"))?;
                if !key.trim().is_empty() {
                    save_env_key(&api_key_env, key.trim())?;
                }
            }

            let base_url = prompt_line("  Base URL [http://localhost:11434/v1]: ")?;
            let base_url = if base_url.trim().is_empty() {
                Some("http://localhost:11434/v1".to_string())
            } else {
                Some(sanitize_input(base_url.trim().to_string()))
            };

            let model = prompt_line("  Model name [default]: ")?;
            let model = if model.trim().is_empty() {
                "default".to_string()
            } else {
                sanitize_input(model.trim().to_string())
            };

            Ok(ProviderSelection {
                provider_id: "openai-compatible".to_string(),
                model: format!("openai-compatible/{model}"),
                base_url,
                api_key_env: Some(api_key_env),
            })
        }
    }
}

/// Save an API key to the ~/.lingshu/.env file.
fn save_env_key(env_var: &str, key: &str) -> anyhow::Result<()> {
    let env_path = lingshu_home().join(".env");
    std::fs::create_dir_all(lingshu_home())?;
    let entry = format!("{env_var}={key}\n");
    if env_path.exists() {
        use std::io::Read;
        let mut existing = String::new();
        std::fs::File::open(&env_path)?.read_to_string(&mut existing)?;
        if existing.contains(&format!("{env_var}=")) {
            // Replace existing key
            let updated: String = existing
                .lines()
                .map(|line| {
                    if line.starts_with(&format!("{env_var}=")) {
                        format!("{env_var}={key}")
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            std::fs::write(&env_path, format!("{updated}\n"))?;
        } else {
            let mut f = std::fs::OpenOptions::new().append(true).open(&env_path)?;
            f.write_all(entry.as_bytes())?;
        }
    } else {
        std::fs::write(&env_path, entry)?;
    }
    println!("  ✓ Key saved to: {}", env_path.display());
    Ok(())
}

/// Prompt for a yes/no answer using dialoguer Confirm (parity with gateway_setup).
fn prompt_yes_no(question: &str, default: bool) -> io::Result<bool> {
    Confirm::with_theme(&wizard_theme())
        .with_prompt(question)
        .default(default)
        .wait_for_newline(true)
        .interact()
        .map_err(dialoguer_to_io)
}

/// Check if a string is a valid environment variable name.
/// Valid env var names start with a letter or underscore, followed by
/// letters, numbers, or underscores.
fn is_valid_env_var_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Read a line from stdin using dialoguer Input (styled, parity with gateway_setup).
fn prompt_line(prompt_str: &str) -> io::Result<String> {
    // Strip common trailing patterns that were used for the old raw-stdin style
    let clean = prompt_str
        .trim_end_matches(':')
        .trim_end_matches(']')
        .trim_end_matches('[')
        .trim();
    Input::<String>::with_theme(&wizard_theme())
        .with_prompt(clean)
        .allow_empty(true)
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_input)
}

/// Read a secret (API key / token) using dialoguer Password — input is masked.
/// SECURITY: The old implementation used read_line() which exposed keys in
/// cleartext in the terminal. This version masks every character.
fn prompt_secret(prompt_str: &str) -> io::Result<String> {
    let clean = prompt_str
        .trim_end_matches(':')
        .trim_end_matches(" (hidden): ")
        .trim_end_matches(" (hidden)")
        .trim();
    Password::with_theme(&wizard_theme())
        .with_prompt(clean)
        .allow_empty_password(true)
        .interact()
        .map_err(dialoguer_to_io)
}

/// Read input with a prompt and optional default value.
fn prompt_input(prompt_str: &str, default: Option<&str>) -> io::Result<String> {
    let clean = prompt_str
        .trim_end_matches(':')
        .trim_end_matches(']')
        .trim_end_matches('[')
        .trim();
    
    let theme = wizard_theme();
    let mut input = Input::<String>::with_theme(&theme)
        .with_prompt(clean)
        .allow_empty(true);
    
    if let Some(def) = default {
        input = input.default(def.to_string());
    }
    
    input
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_input)
}

/// Read optional input with a prompt. Returns None if input is empty.
fn prompt_input_optional(prompt_str: &str) -> io::Result<Option<String>> {
    let result = prompt_input(prompt_str, None)?;
    if result.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(result))
    }
}

/// Write the initial config.yaml file (fresh setup only).
#[cfg(test)]
fn write_config(
    home: &Path,
    config_path: &Path,
    provider: &str,
    model: &str,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(home)?;
    std::fs::create_dir_all(home.join("memories"))?;
    std::fs::create_dir_all(home.join("skills"))?;

    let yaml = format!(
        r#"# Lingshu configuration
# Edit this file to customize your setup.
# Run `lingshu doctor` to validate.

model:
  default: "{model}"
  provider: "{provider}"
  max_iterations: 90
  streaming: true

tools:
  # Toolset names map to the toolset() label each tool declares.
  # Available literal names: file, terminal, web, browser, memory, skills,
  #   core, meta, scheduling, delegation, code_execution, session, mcp,
  #   media, messaging, moa
  # Aliases:  core (→ file+meta+scheduling+delegation+code_execution+session+mcp+messaging+media+browser+moa)
  #           coding (→ file+terminal+search+code_execution)
  #           research (→ web+browser+vision)
  #           all  (→ every registered tool, no filter)
  enabled_toolsets:
    - core       # expands to: file, meta, scheduling, delegation, code_execution, session, mcp, messaging, media, browser, moa
    - web        # web_search, web_extract, web_crawl
    - terminal   # terminal, run_process, list_processes, kill_process
    - memory     # memory_read, memory_write
    - skills     # skills_list, skill_view, skill_manage

gateway:
  host: "127.0.0.1"
  port: 8080
  enabled_platforms: []

agent:
  platform: cli
  skip_context_files: false
  skip_memory: false
  save_trajectories: false
"#,
        model = model,
        provider = provider
    );

    std::fs::write(config_path, yaml)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn write_config_creates_file() {
        let tmp = TempDir::new().expect("tmp dir");
        let config_path = tmp.path().join("config.yaml");
        write_config(tmp.path(), &config_path, "openai", "openai/gpt-4o-mini")
            .expect("write config");

        let content = std::fs::read_to_string(&config_path).expect("read config");
        assert!(content.contains("openai/gpt-4o-mini"));
        assert!(content.contains("default:"));
        assert!(tmp.path().join("memories").exists());
        assert!(tmp.path().join("skills").exists());
    }

    #[test]
    fn default_model_coverage() {
        // Values come from the embedded ModelCatalog YAML
        assert_eq!(default_model("openai"), "openai/gpt-4o-mini");
        assert_eq!(default_model("anthropic"), "anthropic/claude-sonnet-5");
        assert_eq!(default_model("ollama"), "ollama/gemma4:latest");
        // Unknown providers fall back to the global local default
        assert_eq!(default_model("unknown"), "ollama/gemma4:latest");
    }

    #[test]
    fn load_current_config_from_file() {
        let tmp = TempDir::new().expect("tmp dir");
        let config_path = tmp.path().join("config.yaml");
        write_config(tmp.path(), &config_path, "openai", "openai/gpt-4.1-mini")
            .expect("write config");

        let current = load_current_config(&config_path);
        assert_eq!(current.model.as_deref(), Some("openai/gpt-4.1-mini"));
        assert_eq!(current.provider.as_deref(), Some("openai"));
        assert_eq!(current.max_iterations, 90);
        assert!(current.streaming);
        assert!(current.toolsets.contains(&"core".to_string()));
        assert!(!current.save_trajectories);
    }

    #[test]
    fn load_current_config_missing_file() {
        let config = load_current_config(Path::new("/nonexistent/config.yaml"));
        assert!(config.model.is_none());
        assert!(config.provider.is_none());
        assert_eq!(config.max_iterations, 90);
    }

    #[test]
    fn save_and_reload_round_trip() {
        let tmp = TempDir::new().expect("tmp dir");
        let config_path = tmp.path().join("config.yaml");

        let config = CurrentConfig {
            model: Some("openai/gpt-4o-mini".into()),
            provider: Some("openai".into()),
            base_url: None,
            api_key_env: None,
            max_tokens: None,
            temperature: None,
            max_iterations: 50,
            streaming: false,
            toolsets: vec!["core".into(), "web".into()],
            gateway_platforms: vec!["feishu".into(), "wecom".into()],
            gateway_host: "0.0.0.0".into(),
            gateway_port: 9090,
            save_trajectories: true,
            skip_memory: true,
            skip_context: false,
            vision_provider: Some("openai".into()),
            vision_model: Some("gpt-4o".into()),
            vision_base_url: None,
            vision_api_key_env: None,
            embedding_enabled: false,
            embedding_endpoint: None,
            embedding_model: None,
            embedding_api_key: None,
            embedding_dimension: None,
            language: "en-US".into(),
            raw: serde_yml::Value::Mapping(Default::default()),
        };

        save_current_config(tmp.path(), &config_path, &config).expect("save");

        let reloaded = load_current_config(&config_path);
        assert_eq!(
            reloaded.model.as_deref(),
            Some("openai/gpt-4o-mini")
        );
        assert_eq!(reloaded.provider.as_deref(), Some("openai"));
        assert_eq!(reloaded.max_iterations, 50);
        assert!(!reloaded.streaming);
        assert_eq!(reloaded.toolsets, vec!["core", "web"]);
        assert_eq!(reloaded.gateway_platforms, vec!["feishu", "wecom"]);
        assert_eq!(reloaded.vision_provider.as_deref(), Some("openai"));
        assert_eq!(reloaded.vision_model.as_deref(), Some("gpt-4o"));
        assert_eq!(reloaded.gateway_host, "0.0.0.0");
        assert_eq!(reloaded.gateway_port, 9090);
        assert!(reloaded.save_trajectories);
        assert!(reloaded.skip_memory);
    }

    #[test]
    fn load_current_config_normalizes_vision_provider_aliases() {
        let tmp = TempDir::new().expect("tmp dir");
        let config_path = tmp.path().join("config.yaml");
        std::fs::write(
            &config_path,
            r#"
provider: openai
model:
  default: openai/gpt-4.1-mini
auxiliary:
  provider: claude
  model: gpt-5.4
"#,
        )
        .expect("write config");

        let reloaded = load_current_config(&config_path);
        assert_eq!(reloaded.vision_provider.as_deref(), Some("anthropic"));
        assert_eq!(reloaded.vision_model.as_deref(), Some("gpt-5.4"));
    }

    #[test]
    fn save_preserves_unknown_keys() {
        let tmp = TempDir::new().expect("tmp dir");
        let config_path = tmp.path().join("config.yaml");

        // Write initial config with an extra key
        let yaml = "model:\n  default: \"test\"\ncustom_key: preserved\n";
        std::fs::write(&config_path, yaml).unwrap();

        let mut config = load_current_config(&config_path);
        config.model = Some("updated-model".into());

        save_current_config(tmp.path(), &config_path, &config).expect("save");

        let content = std::fs::read_to_string(&config_path).unwrap();
        assert!(content.contains("updated-model"), "model should be updated");
        assert!(
            content.contains("custom_key"),
            "unknown key should be preserved"
        );
        assert!(
            content.contains("preserved"),
            "unknown value should be preserved"
        );
    }

    #[test]
    fn setup_sections_are_valid() {
        for (key, label) in SETUP_SECTIONS {
            assert!(!key.is_empty());
            assert!(!label.is_empty());
        }
    }
}
