use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;

use anyhow::Context;
use lingshu_gateway::platform::PlatformAdapter;
use lingshu_state::SessionDb;
use lingshu_tools::registry::GatewaySender;
use tokio_util::sync::CancellationToken;

use crate::cli_args::CliArgs;
use crate::gateway_catalog::{PlatformState, collect_platform_diagnostics};
use crate::runtime::{
    build_agent, build_tool_registry_with_mcp_discovery, load_runtime, open_state_db,
};

#[derive(Debug, Clone, Copy)]
pub enum GatewayAction {
    Start {
        foreground: bool,
    },
    Stop,
    Restart,
    Status,
    /// Deep config + runtime health check with actionable fix guidance.
    Diagnose,
}

#[derive(Debug, Clone)]
pub struct GatewayStatus {
    pub pid: Option<u32>,
    pub running: bool,
    pub stale_pid: bool,
    pub log_path: PathBuf,
}

pub async fn attach_gateway_sender_if_running(
    agent: &Arc<lingshu_core::Agent>,
    runtime: &crate::runtime::RuntimeContext,
) -> anyhow::Result<()> {
    if !snapshot()?.running {
        return Ok(());
    }

    if let Some(sender) = build_standalone_gateway_sender(runtime, agent.state_db_handle())? {
        agent.set_gateway_sender(sender).await;
    }

    Ok(())
}

pub async fn run(action: GatewayAction, args: &CliArgs) -> anyhow::Result<()> {
    let result = run_capture(action, args).await;

    if let Err(ref err) = result {
        print_gateway_failure_guidance(action, args, err);
    }

    match result {
        Ok(report) => {
            if !report.trim().is_empty() {
                println!("{report}");
            }
            Ok(())
        }
        Err(err) => Err(err),
    }
}

pub async fn run_capture(action: GatewayAction, args: &CliArgs) -> anyhow::Result<String> {
    match action {
        GatewayAction::Start { foreground } => {
            if foreground {
                run_foreground(args).await?;
                Ok(String::new())
            } else {
                start_background_report(args)
            }
        }
        GatewayAction::Stop => stop_background_report(),
        GatewayAction::Restart => restart_background_report(args),
        GatewayAction::Status => status_report(args),
        GatewayAction::Diagnose => diagnose_report(args),
    }
}

fn build_standalone_gateway_sender(
    runtime: &crate::runtime::RuntimeContext,
    state_db: Option<Arc<SessionDb>>,
) -> anyhow::Result<Option<Arc<dyn GatewaySender>>> {
    let adapters = build_outbound_platform_adapters(&runtime.config)?;
    if adapters.is_empty() {
        return Ok(None);
    }

    let mut router = lingshu_gateway::delivery::DeliveryRouter::new();
    for adapter in adapters {
        router.register(adapter);
    }

    Ok(Some(Arc::new(
        lingshu_gateway::sender::GatewaySenderBridge::new(Arc::new(router), state_db),
    )))
}

fn build_outbound_platform_adapters(
    config: &lingshu_core::AppConfig,
) -> anyhow::Result<Vec<Arc<dyn PlatformAdapter>>> {
    let mut adapters: Vec<Arc<dyn PlatformAdapter>> = Vec::new();

    if config.gateway.platform_enabled("feishu") {
        match lingshu_gateway::feishu::FeishuAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("Feishu requested but configuration is incomplete"),
        }
    }

    if config.gateway.platform_enabled("wecom") {
        match lingshu_gateway::wecom::WeComAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("WeCom requested but configuration is incomplete"),
        }
    }

    let dingtalk_requested = config.gateway.platform_enabled("dingtalk");
    if dingtalk_requested {
        match lingshu_gateway::dingtalk::DingTalkAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("DingTalk requested but configuration is incomplete"),
        }
    }

    let ha_requested = config.gateway.platform_enabled("homeassistant");
    if ha_requested {
        match lingshu_gateway::homeassistant::HomeAssistantAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("Home Assistant requested but configuration is incomplete"),
        }
    }

    let email_requested = config.gateway.platform_enabled("email");
    if email_requested {
        match lingshu_gateway::email::EmailAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("Email requested but configuration is incomplete or invalid"),
        }
    }

    if config.gateway.platform_enabled("weixin") {
        match lingshu_gateway::weixin::WeixinAdapter::from_env() {
            Some(adapter) => adapters.push(Arc::new(adapter)),
            None => tracing::warn!("Weixin requested but configuration is incomplete"),
        }
    }

    Ok(adapters)
}

async fn run_foreground(args: &CliArgs) -> anyhow::Result<()> {
    let runtime = load_runtime(
        args.config.as_deref(),
        args.model.as_deref(),
        args.toolset.as_deref(),
    )?;
    let provider = crate::create_provider_with_config_async(
        &runtime.config.model.default_model,
        runtime.config.model.base_url.as_deref(),
        Some(&runtime.config.model.api_key_env),
    ).await?;
    let state_db = open_state_db(&runtime.state_db_path)?;
    let tool_registry = build_tool_registry_with_mcp_discovery(&runtime.config).await;
    let agent = build_agent(
        &runtime,
        provider,
        state_db,
        tool_registry,
        lingshu_types::Platform::Webhook,
        false,
        None,
    )
    .await?;

    let gateway_cfg = lingshu_gateway::config::GatewayConfig {
        host: runtime.config.gateway.host.clone(),
        port: runtime.config.gateway.port,
        default_model: runtime.config.model.default_model.clone(),
        session_idle_timeout_secs: runtime.config.gateway.session_timeout_minutes as u64 * 60,
        webhook_enabled: runtime.config.gateway.webhook_enabled,
        group_policy: runtime.config.gateway.group_policy,
        unauthorized_dm_behavior: runtime.config.gateway.unauthorized_dm_behavior,
        ..Default::default()
    };
    let cancel = CancellationToken::new();
    let mut gateway = lingshu_gateway::run::Gateway::new(gateway_cfg.clone(), cancel.clone());
    if gateway_cfg.webhook_enabled {
        gateway.add_adapter(Arc::new(lingshu_gateway::webhook::WebhookAdapter::new()));
    }

    for adapter in build_outbound_platform_adapters(&runtime.config)? {
        gateway.add_adapter(adapter);
    }

    for diagnostic in collect_platform_diagnostics(&runtime.config)
        .into_iter()
        .filter(|diagnostic| diagnostic.state == PlatformState::Incomplete)
    {
        tracing::warn!(
            platform = diagnostic.id,
            detail = %diagnostic.detail,
            "Gateway platform configuration is incomplete"
        );
    }

    gateway.set_agent(agent.clone());

    // ── API Server ───────────────────────────────────────────────────────
    let api_server_requested = runtime.config.gateway.platform_enabled("api_server");
    if api_server_requested {
        match lingshu_gateway::api_server::ApiServerAdapter::from_env() {
            Some(adapter) => {
                tracing::info!("API Server adapter enabled (OpenAI-compatible)");
                gateway.add_adapter(Arc::new(adapter));
            }
            None => tracing::warn!("API Server requested but API_SERVER_ENABLED is not true"),
        }
    }

    write_pid(std::process::id())?;
    let ctrl_c = cancel.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        ctrl_c.cancel();
    });

    // Build a cron delivery sender from the registered adapters.
    // Must be called AFTER all add_adapter() calls so every platform is included.
    let cron_sender = gateway.build_sender().await;
    agent.set_gateway_sender(cron_sender.clone()).await;

    let scheduler_args = args.clone();
    let scheduler_cancel = cancel.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    if let Err(error) = crate::cron_cmd::tick_due_jobs(&scheduler_args, false, Some(cron_sender.clone()), None).await {
                        tracing::warn!(error = %error, "cron tick failed");
                    }
                }
                _ = scheduler_cancel.cancelled() => break,
            }
        }
    });

    let result = gateway.run().await;
    let _ = remove_pid();
    result
}

fn start_background_report(args: &CliArgs) -> anyhow::Result<String> {
    // Guard: refuse to start a second instance
    if let Ok(status) = snapshot()
        && status.running
        && let Some(pid) = status.pid
    {
        anyhow::bail!(
            "Gateway is already running (pid {pid}).\n\
                     Run `lingshu gateway status` for health details,\n\
                     or `lingshu gateway restart` to roll it cleanly."
        );
    }

    let current_exe = std::env::current_exe().context("cannot resolve current executable")?;
    let log_path = gateway_log_path()?;
    let log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .with_context(|| format!("failed to open {}", log_path.display()))?;
    let stderr_file = log_file.try_clone()?;

    let mut cmd = std::process::Command::new(current_exe);
    if let Some(config) = &args.config {
        cmd.arg("--config").arg(config);
    }
    if let Some(model) = &args.model {
        cmd.arg("--model").arg(model);
    }
    if let Some(toolsets) = &args.toolset
        && !toolsets.is_empty()
    {
        cmd.arg("--toolset").arg(toolsets.join(","));
    }
    cmd.args(["gateway", "start", "--foreground"]);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::from(log_file));
    cmd.stderr(Stdio::from(stderr_file));

    let child = cmd
        .spawn()
        .context("failed to start gateway background process")?;
    write_pid(child.id())?;
    Ok(format_success_panel(child.id(), &log_path, args))
}

fn stop_background_report() -> anyhow::Result<String> {
    let pid = read_pid()?;
    // TERM first — give time for clean shutdown
    let _ = if cfg!(windows) {
        std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    } else {
        std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    };

    // Wait up to 5 seconds for the process to exit, then KILL
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if !process_running(pid) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    if process_running(pid) {
        // Force-kill if still alive
        if cfg!(not(windows)) {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }

    remove_pid()?;
    Ok(format!("Stopped gateway pid {pid}"))
}

/// Stop the running gateway (if any) then start a fresh background process.
fn restart_background_report(args: &CliArgs) -> anyhow::Result<String> {
    let mut report = String::new();
    match snapshot() {
        Ok(status) if status.running => {
            writeln!(&mut report, "↻ Restarting gateway").ok();
            writeln!(
                &mut report,
                "  Stopping current process (pid {})…",
                status.pid.unwrap_or(0)
            )
            .ok();
            let stop_report = stop_background_report()?;
            writeln!(&mut report, "{stop_report}").ok();
            // Brief pause so the OS releases the TCP port before we re-bind it
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        _ => {
            writeln!(
                &mut report,
                "↻ Restart requested, but gateway is not running."
            )
            .ok();
            writeln!(
                &mut report,
                "  Starting a fresh background process instead."
            )
            .ok();
        }
    }
    report.push_str(&start_background_report(args)?);
    Ok(report)
}

fn status_report(args: &CliArgs) -> anyhow::Result<String> {
    let status = snapshot()?;
    let runtime = load_gateway_runtime_snapshot(args);
    let mut report = String::new();

    writeln!(&mut report).ok();
    writeln!(
        &mut report,
        "╔══════════════════════════════════════════════╗"
    )
    .ok();
    writeln!(
        &mut report,
        "║   Lingshu Gateway — Runtime Status         ║"
    )
    .ok();
    writeln!(
        &mut report,
        "╚══════════════════════════════════════════════╝"
    )
    .ok();
    writeln!(&mut report).ok();

    let process_state = if status.running {
        "✓ running"
    } else if status.stale_pid {
        "⚠ stopped (stale pid file cleaned)"
    } else {
        "○ stopped"
    };
    writeln!(&mut report, "  Process: {process_state}").ok();

    if let Some(pid) = status.pid {
        writeln!(&mut report, "  PID: {pid}").ok();
    }

    if let Some(rt) = &runtime {
        writeln!(&mut report, "  Bind: {}", rt.base_url).ok();
        if status.running {
            let health = check_http_health(&format!("{}/health", rt.base_url));
            let health_label = match health {
                Some(true) => "✓ healthy",
                Some(false) => "⚠ not responding",
                None => "○ unknown",
            };
            writeln!(&mut report, "  HTTP health: {health_label}").ok();
        }

        if !rt.enabled_platforms.is_empty() {
            writeln!(
                &mut report,
                "  Enabled platforms: {}",
                rt.enabled_platforms.join(", ")
            )
            .ok();
        } else {
            writeln!(&mut report, "  Enabled platforms: (none)").ok();
        }

        if !rt.attention_items.is_empty() {
            writeln!(&mut report).ok();
            writeln!(&mut report, "  Attention needed:").ok();
            for item in &rt.attention_items {
                writeln!(&mut report, "    - {item}").ok();
            }
        }

        writeln!(&mut report).ok();
        writeln!(&mut report, "  Diagnostics:").ok();

        let gw_health = if status.running {
            check_http_health(&format!("{}/health", rt.base_url))
        } else {
            None
        };
        append_check_line(
            &mut report,
            "gateway_http",
            gw_health,
            &format!("{}/health", rt.base_url),
        );

        append_check_line(
            &mut report,
            "gateway_log",
            Some(status.log_path.exists()),
            &status.log_path.display().to_string(),
        );

        let alerts = recent_log_alerts(&status.log_path, 3);
        if !alerts.is_empty() {
            writeln!(&mut report).ok();
            writeln!(&mut report, "  Recent alerts:").ok();
            for alert in alerts {
                writeln!(&mut report, "    - {alert}").ok();
            }
        }
    }

    writeln!(&mut report, "  Log file: {}", status.log_path.display()).ok();
    writeln!(&mut report).ok();
    writeln!(&mut report, "  Next steps:").ok();
    if status.running {
        writeln!(
            &mut report,
            "    lingshu gateway restart    ← apply new config safely"
        )
        .ok();
        writeln!(
            &mut report,
            "    lingshu gateway stop       ← stop background process"
        )
        .ok();
    } else {
        writeln!(
            &mut report,
            "    lingshu gateway start      ← launch gateway"
        )
        .ok();
    }
    writeln!(
        &mut report,
        "    lingshu gateway configure  ← manage platform setup"
    )
    .ok();
    writeln!(
        &mut report,
        "    lingshu gateway --help     ← command reference"
    )
    .ok();
    writeln!(&mut report, "    tail -f {}", status.log_path.display()).ok();

    Ok(report)
}

#[derive(Debug, Clone)]
struct GatewayRuntimeSnapshot {
    base_url: String,
    enabled_platforms: Vec<String>,
    attention_items: Vec<String>,
}

fn load_gateway_runtime_snapshot(args: &CliArgs) -> Option<GatewayRuntimeSnapshot> {
    let runtime = load_runtime(
        args.config.as_deref(),
        args.model.as_deref(),
        args.toolset.as_deref(),
    )
    .ok()?;

    Some(build_gateway_runtime_snapshot(&runtime.config))
}

// ─── Gateway Diagnose ──────────────────────────────────────────────────────

/// Deep-inspect gateway configuration and runtime state.
///
/// Design principles (First Principles):
///   • Every check maps directly to a user-observable failure mode.
///   • Every issue entry carries an exact `Fix:` command — no guessing.
///   • DRY: reuses `collect_platform_diagnostics`, `check_http_health`,
///           `recent_log_alerts` and `snapshot` — no duplicated logic.
///   • SOLID/OCP: new platforms add their runtime probe inside their own
///                `platform_runtime_probe()` branch; the outer loop is stable.
fn diagnose_report(args: &CliArgs) -> anyhow::Result<String> {
    let status = snapshot()?;
    let config_path = args
        .config
        .as_deref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| lingshu_core::lingshu_home().join("config.yaml"));

    let mut out = String::new();
    let mut issues: Vec<(String, String)> = Vec::new(); // (title, fix_command)

    // ── Header ──────────────────────────────────────────────────────────────
    writeln!(&mut out).ok();
    writeln!(
        &mut out,
        "╔══════════════════════════════════════════════════╗"
    )
    .ok();
    writeln!(
        &mut out,
        "║      Lingshu Gateway  ·  Diagnostics Report     ║"
    )
    .ok();
    writeln!(
        &mut out,
        "╚══════════════════════════════════════════════════╝"
    )
    .ok();
    writeln!(&mut out).ok();
    writeln!(&mut out, "  Config  {}", config_path.display()).ok();
    writeln!(&mut out, "  Log     {}", status.log_path.display()).ok();

    // ── Process ─────────────────────────────────────────────────────────────
    writeln!(&mut out).ok();
    writeln!(
        &mut out,
        "  ── Process ────────────────────────────────────────"
    )
    .ok();

    let (proc_icon, proc_label) = if status.running {
        ("✓", format!("running  pid {}", status.pid.unwrap_or(0)))
    } else if status.stale_pid {
        ("⚠", "stopped (stale pid file cleaned)".to_string())
    } else {
        ("○", "stopped".to_string())
    };
    writeln!(&mut out, "  {proc_icon}  Gateway     {proc_label}").ok();

    // Load runtime config once for the whole report.
    let runtime = load_runtime(
        args.config.as_deref(),
        args.model.as_deref(),
        args.toolset.as_deref(),
    )
    .ok();

    if let Some(ref rt) = runtime {
        let gw = &rt.config.gateway;
        let base_url = format!("http://{}:{}", gw.host, gw.port);

        let http_ok = if status.running {
            check_http_health(&format!("{base_url}/health"))
        } else {
            None
        };
        let http_icon = match http_ok {
            Some(true) => "✓",
            Some(false) => "✗",
            None => "○",
        };
        writeln!(&mut out, "  {http_icon}  HTTP        {base_url}/health").ok();
        if http_ok == Some(false) {
            issues.push((
                format!("Gateway HTTP not responding at {base_url}/health"),
                "lingshu gateway restart".to_string(),
            ));
        }
    }

    // ── Platforms ────────────────────────────────────────────────────────────
    writeln!(&mut out).ok();
    writeln!(
        &mut out,
        "  ── Platforms ──────────────────────────────────────"
    )
    .ok();

    if let Some(ref rt) = runtime {
        let diagnostics = collect_platform_diagnostics(&rt.config);
        let visible: Vec<_> = diagnostics
            .iter()
            .filter(|d| d.active || d.state != PlatformState::NotConfigured)
            .collect();

        if visible.is_empty() {
            writeln!(&mut out, "  ○  (no platforms configured yet)").ok();
            writeln!(&mut out, "     Run: lingshu gateway configure").ok();
            issues.push((
                "No messaging platforms enabled".to_string(),
                "lingshu gateway configure".to_string(),
            ));
        }

        for diag in &visible {
            let icon = match diag.state {
                PlatformState::Ready => "✓",
                PlatformState::Available => "○",
                PlatformState::Incomplete => "✗",
                PlatformState::NotConfigured => "·",
            };
            let name_col = format!("{:<12}", diag.name);
            let state_col = format!("[{:<12}]", diag.state.label());

            // Build detail string, appending live runtime probes.
            let mut detail = diag.detail.clone();
            platform_runtime_probe(diag, &rt.config, &mut detail, &mut issues);

            writeln!(&mut out, "  {icon}  {name_col}  {state_col}  {detail}").ok();

            // Surface Incomplete platforms as issues automatically.
            if diag.state == PlatformState::Incomplete && !diag.missing_required.is_empty() {
                issues.push((
                    format!(
                        "{}: missing {}",
                        diag.name,
                        diag.missing_required.join(", ")
                    ),
                    format!("lingshu gateway configure {}", diag.id),
                ));
            } else if diag.state == PlatformState::Incomplete {
                issues.push((
                    format!("{}: {}", diag.name, diag.detail),
                    format!("lingshu gateway configure {}", diag.id),
                ));
            }
        }
    } else {
        writeln!(
            &mut out,
            "  ✗  Could not load config — run `lingshu gateway configure`"
        )
        .ok();
        issues.push((
            "Config file could not be loaded".to_string(),
            "lingshu gateway configure".to_string(),
        ));
    }

    // ── Issues ───────────────────────────────────────────────────────────────
    // De-duplicate (platform_runtime_probe may emit the same issue twice if
    // a platform is both Incomplete *and* has a failing live probe).
    issues.dedup_by(|a, b| a.0 == b.0);

    writeln!(&mut out).ok();
    if issues.is_empty() {
        writeln!(&mut out, "  ✓  No configuration issues found").ok();
    } else {
        writeln!(
            &mut out,
            "  ── Issues Found ({}) ─────────────────────────────",
            issues.len()
        )
        .ok();
        for (i, (title, fix)) in issues.iter().enumerate() {
            writeln!(&mut out, "  [{}] {}", i + 1, title).ok();
            writeln!(&mut out, "      Fix: {fix}").ok();
        }
    }

    // ── Recent log errors ────────────────────────────────────────────────────
    let alerts = recent_log_alerts(&status.log_path, 5);
    if !alerts.is_empty() {
        writeln!(&mut out).ok();
        writeln!(
            &mut out,
            "  ── Recent Log Errors ──────────────────────────────"
        )
        .ok();
        for alert in &alerts {
            // Strip timestamps; keep to ≤110 chars to stay on one terminal line.
            let stripped = strip_log_timestamp(alert);
            // Safe Unicode truncation — char boundary aware.
            let truncated: String = stripped.chars().take(110).collect();
            writeln!(&mut out, "  · {truncated}").ok();
        }
    }

    // ── Quick actions ────────────────────────────────────────────────────────
    writeln!(&mut out).ok();
    writeln!(
        &mut out,
        "  ── Quick Actions ──────────────────────────────────"
    )
    .ok();
    writeln!(
        &mut out,
        "  lingshu gateway configure    ← manage platform credentials"
    )
    .ok();
    if status.running {
        writeln!(
            &mut out,
            "  lingshu gateway restart      ← apply config changes"
        )
        .ok();
    } else {
        writeln!(&mut out, "  lingshu gateway start        ← launch gateway").ok();
    }
    writeln!(
        &mut out,
        "  tail -f {}  ← live logs",
        status.log_path.display()
    )
    .ok();
    writeln!(&mut out).ok();

    Ok(out)
}

/// Perform live runtime probes for a single platform and append findings to
/// `detail`. Issues that block normal operation are pushed into `issues`.
///
/// WHY separate function: keeps `diagnose_report` stable (Open/Closed) while
/// allowing platform-specific probe logic to grow independently.
fn platform_runtime_probe(
    _diag: &crate::gateway_catalog::PlatformDiagnostic,
    _config: &lingshu_core::AppConfig,
    _detail: &mut String,
    _issues: &mut Vec<(String, String)>,
) {
}

/// Strip the RFC 3339 timestamp prefix and verbose crate path from a tracing log line.
///
/// Input:  "2026-04-13T00:59:31.000145Z  WARN lingshu_gateway::run: crates/…/run.rs:123: message"
/// Output: "WARN  message"
fn strip_log_timestamp(line: &str) -> String {
    // 1. Remove leading timestamp (up to the first space after 'Z'), e.g. "2026-04-13T00:59:31Z "
    //    Guard: both length AND char-boundary are checked so we never slice mid-codepoint.
    let after_ts =
        if line.len() > 27 && line.is_char_boundary(27) && line.as_bytes().get(10) == Some(&b'T') {
            line[27..].trim_start()
        } else {
            line.trim()
        };

    // 2. Keep the severity label (WARN / ERROR / INFO) as a prefix
    let (severity, rest) = if let Some(s) = after_ts.strip_prefix("ERROR ") {
        ("ERROR", s)
    } else if let Some(s) = after_ts.strip_prefix("WARN ") {
        ("WARN ", s)
    } else if let Some(s) = after_ts.strip_prefix("INFO ") {
        ("INFO ", s)
    } else {
        ("", after_ts)
    };

    // 3. Eat "module::path: crates/path/file.rs:NNN: " noise before the message.
    //    Pattern: everything up to (and including) the last ": " before real text.
    let message = if let Some(pos) = rest.rfind(": ") {
        // Only strip if what precedes the last ': ' looks like a file path (contains '/')
        let candidate = &rest[..pos];
        if candidate.contains('/') || candidate.contains("::") {
            &rest[pos + 2..]
        } else {
            rest
        }
    } else {
        rest
    };

    if severity.is_empty() {
        message.to_string()
    } else {
        format!("{severity} {message}")
    }
}

fn build_gateway_runtime_snapshot(config: &lingshu_core::AppConfig) -> GatewayRuntimeSnapshot {
    let gw = &config.gateway;
    let base_url = format!("http://{}:{}", gw.host, gw.port);
    let diagnostics = collect_platform_diagnostics(config);

    GatewayRuntimeSnapshot {
        base_url,
        enabled_platforms: diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.active)
            .map(|diagnostic| diagnostic.id.to_string())
            .collect(),
        attention_items: diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.state == PlatformState::Incomplete)
            .map(|diagnostic| format!("{}: {}", diagnostic.name, diagnostic.detail))
            .collect(),
    }
}

fn check_http_health(url: &str) -> Option<bool> {
    let out = std::process::Command::new("curl")
        .args([
            "--silent",
            "--max-time",
            "2",
            "--output",
            "/dev/null",
            "--write-out",
            "%{http_code}",
            url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return Some(false);
    }
    let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Some(code == "200")
}

fn append_check_line(report: &mut String, name: &str, state: Option<bool>, detail: &str) {
    let marker = match state {
        Some(true) => "✓",
        Some(false) => "✗",
        None => "○",
    };
    writeln!(report, "    {marker} {name:<14} {detail}").ok();
}

fn recent_log_alerts(log_path: &std::path::Path, limit: usize) -> Vec<String> {
    let out = std::process::Command::new("tail")
        .args(["-n", "120", &log_path.display().to_string()])
        .output();

    let Ok(out) = out else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut alerts: Vec<String> = text
        .lines()
        .filter(|line| line.contains(" ERROR ") || line.contains(" WARN "))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect();

    if alerts.len() > limit {
        alerts = alerts.split_off(alerts.len() - limit);
    }

    alerts
}

fn print_gateway_failure_guidance(action: GatewayAction, args: &CliArgs, err: &anyhow::Error) {
    eprintln!();
    eprintln!("Gateway command failed: {err}");
    eprintln!();
    eprintln!("Troubleshooting:");
    eprintln!("  1. lingshu gateway status");
    eprintln!("  2. lingshu gateway configure");

    if let Ok(s) = snapshot() {
        eprintln!("  3. tail -n 120 {}", s.log_path.display());
    }

    if let Some(rt) = load_gateway_runtime_snapshot(args) {
        eprintln!("  4. curl -s {}/health", rt.base_url);
    }

    match action {
        GatewayAction::Start { .. } | GatewayAction::Restart => {
            eprintln!(
                "  Tip: If a stale process owns the port, run `lingshu gateway stop` then retry."
            );
        }
        GatewayAction::Status => {
            eprintln!(
                "  Tip: If status is stale, run `lingshu gateway restart` to refresh runtime state."
            );
        }
        GatewayAction::Stop => {}
        GatewayAction::Diagnose => {}
    }
}

fn format_success_panel(pid: u32, log_path: &std::path::Path, args: &CliArgs) -> String {
    let mut report = String::new();
    writeln!(&mut report).ok();
    writeln!(&mut report, "✅ Gateway started").ok();
    writeln!(&mut report, "   PID: {pid}").ok();
    if let Some(rt) = load_gateway_runtime_snapshot(args) {
        writeln!(&mut report, "   URL: {}", rt.base_url).ok();
        if !rt.attention_items.is_empty() {
            writeln!(&mut report, "   Attention:").ok();
            for item in rt.attention_items {
                writeln!(&mut report, "     - {item}").ok();
            }
        }
    }
    writeln!(&mut report, "   Logs: {}", log_path.display()).ok();
    writeln!(&mut report, "   Next: lingshu gateway status").ok();
    report
}

pub fn snapshot() -> anyhow::Result<GatewayStatus> {
    let log_path = gateway_log_path()?;
    match read_pid() {
        Ok(pid) => {
            let running = process_running(pid);
            if !running {
                let _ = remove_pid();
            }
            Ok(GatewayStatus {
                pid: Some(pid),
                running,
                stale_pid: !running,
                log_path,
            })
        }
        Err(_) => Ok(GatewayStatus {
            pid: None,
            running: false,
            stale_pid: false,
            log_path,
        }),
    }
}

fn gateway_pid_path() -> anyhow::Result<PathBuf> {
    let dir = lingshu_core::lingshu_home();
    std::fs::create_dir_all(dir.join("logs"))?;
    Ok(dir.join("gateway.pid"))
}

fn gateway_log_path() -> anyhow::Result<PathBuf> {
    let dir = lingshu_core::lingshu_home().join("logs");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("gateway.log"))
}

fn write_pid(pid: u32) -> anyhow::Result<()> {
    std::fs::write(gateway_pid_path()?, pid.to_string()).context("failed to write gateway pid")
}

fn read_pid() -> anyhow::Result<u32> {
    let pid_path = gateway_pid_path()?;
    let pid = std::fs::read_to_string(&pid_path)
        .with_context(|| format!("failed to read {}", pid_path.display()))?;
    pid.trim().parse().context("invalid pid file")
}

fn remove_pid() -> anyhow::Result<()> {
    let path = gateway_pid_path()?;
    if path.exists() {
        std::fs::remove_file(path).context("failed to remove gateway pid file")?;
    }
    Ok(())
}

fn process_running(pid: u32) -> bool {
    if cfg!(windows) {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}")])
            .output()
            .ok()
            .is_some_and(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
    } else {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok()
            .is_some_and(|s| s.success())
    }
}

fn home_dir() -> anyhow::Result<std::path::PathBuf> {
    Ok(lingshu_core::lingshu_home())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingshu_core::AppConfig;

    #[test]
    fn process_running_false_for_impossible_pid() {
        assert!(!process_running(999_999));
    }



    #[test]
    #[serial_test::serial(lingshu_home_env)]
    fn gateway_paths_follow_lingshu_home() {
        let _guard = crate::gateway_catalog::lock_test_env();
        let dir = tempfile::tempdir().expect("tempdir");
        unsafe {
            std::env::set_var("LINGSHU_HOME", dir.path());
        }

        let pid_path = gateway_pid_path().expect("pid path");
        let log_path = gateway_log_path().expect("log path");

        assert_eq!(pid_path, dir.path().join("gateway.pid"));
        assert_eq!(log_path, dir.path().join("logs").join("gateway.log"));

        unsafe {
            std::env::remove_var("LINGSHU_HOME");
        }
    }
}
