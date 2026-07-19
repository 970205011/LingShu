use lingshu_tools::{collect_web_diagnostics, WebDiagnosticsReport, WebProviderStatus};

use lingshu_i18n::I18n;

const CAP_LEGEND: &str = "Capabilities: S=搜索  E=提取  C=爬取";

fn format_capabilities(p: &WebProviderStatus) -> String {
    let mut caps = String::from("[");
    if p.supports_search {
        caps.push('S');
    }
    if p.supports_extract {
        caps.push('E');
    }
    if p.supports_crawl {
        caps.push('C');
    }
    caps.push(']');
    caps
}

fn render_at_a_glance(report: &WebDiagnosticsReport, i18n: &I18n) -> String {
    let mut out = String::from("\n");
    out.push_str(i18n.get("web.at_a_glance"));
    out.push_str("\n ───────────\n");

    let search_status = if report.search_ready {
        i18n.get("web.search_ready")
    } else {
        i18n.get("web.search_not_ready")
    };

    let extract_status = if report.paid_extract_configured {
        i18n.get("web.extract_paid")
    } else {
        i18n.get("web.extract_native")
    };

    out.push_str(&format!(
        "   {}  {}  {}\n\
         {}  {}  {}\n\
         {}  {}  ({})\n",
        i18n.get("web.search"),
        if report.search_ready { "✓" } else { "○" },
        search_status,
        i18n.get("web.extract"),
        if report.paid_extract_configured { "✓" } else { "○" },
        extract_status,
        i18n.get("web.chain"),
        report.search_chain_summary,
        i18n.get("web.timeout").replace("{seconds}", &report.search_chain_timeout_secs.to_string()),
    ));

    out
}

fn render_providers_grouped(report: &WebDiagnosticsReport, i18n: &I18n) -> String {
    let mut out = String::from("\n");
    out.push_str(i18n.get("web.providers"));
    out.push_str("\n ─────────\n");
    out.push_str(&format!("  {}\n\n", CAP_LEGEND));

    let active: Vec<_> = report
        .providers
        .iter()
        .filter(|p| p.configured && p.available)
        .collect();
    let needs_key: Vec<_> = report
        .providers
        .iter()
        .filter(|p| !p.configured || !p.available)
        .collect();

    if !active.is_empty() {
        out.push_str(&format!("  {} ({})\n", i18n.get("web.active"), active.len()));
        for p in active {
            let caps = format_capabilities(p);
            out.push_str(&format!(
                "  ✓ {:<10} {:<6} {}  {}\n",
                p.id,
                caps,
                i18n.get("web.ready"),
                p.display_name
            ));
        }
        out.push('\n');
    }

    if !needs_key.is_empty() {
        out.push_str(&format!("  {} ({})\n", i18n.get("web.needs_api_key"), needs_key.len()));
        for p in needs_key {
            let caps = format_capabilities(p);
            let status = if p.configured && !p.available {
                i18n.get("web.needs_attention")
            } else if !p.configured {
                i18n.get("web.needs_key")
            } else {
                i18n.get("web.unknown")
            };
            out.push_str(&format!(
                "  · {:<10} {:<6} {}  {}\n",
                p.id, caps, status, p.display_name
            ));
            if !p.missing_env.is_empty() {
                out.push_str(&format!(
                    "      └─ {}: {}\n",
                    i18n.get("web.set"),
                    p.missing_env.join(", ")
                ));
            }
        }
        out.push('\n');
    }

    out
}

fn render_next_steps(report: &WebDiagnosticsReport, i18n: &I18n) -> String {
    let mut out = String::from(" ");
    out.push_str(i18n.get("web.next_steps"));
    out.push_str("\n ──────────\n");

    if report.search_ready && report.paid_extract_configured {
        out.push_str("   ");
        out.push_str(i18n.get("web.all_configured"));
    } else {
        out.push_str("   1. ");
        out.push_str(i18n.get("web.add_api_keys"));
    }

    out.push('\n');
    out
}

fn render_quick_actions_footer(i18n: &I18n) -> String {
    format!(
        "\n {}\n ─────────────────────────────\n\
         {}   {}   {}   {}   {}   {}   {}\n",
        i18n.get("web.quick_nav"),
        i18n.get("web.quick_s"),
        i18n.get("web.quick_c"),
        i18n.get("web.quick_d"),
        i18n.get("web.quick_p"),
        i18n.get("web.quick_h"),
        i18n.get("web.quick_r"),
        i18n.get("web.quick_b"),
    )
}

pub fn render_web_dashboard(i18n: &I18n) -> String {
    let report = collect_web_diagnostics();
    render_web_dashboard_from(&report, i18n)
}

pub fn render_web_dashboard_from(report: &WebDiagnosticsReport, i18n: &I18n) -> String {
    let mut out = String::new();
    out.push_str(&render_at_a_glance(report, i18n));
    out.push_str(&render_providers_grouped(report, i18n));
    out.push_str(&render_next_steps(report, i18n));
    out.push_str(&render_quick_actions_footer(i18n));
    out
}