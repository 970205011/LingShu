//! `/web` — opens the in-TUI chain editor (`web_setup_tui.rs`).
//! Shared chain/picker logic: `lingshu_tools::WebChainEditor` in `tools/web/search/setup.rs`.
//! CLI wizard: `lingshu setup web` → `web_setup.rs`.

/// Accent color for web overlays (warm amber).
pub const WEB_ACCENT: ratatui::style::Color = ratatui::style::Color::Rgb(255, 185, 75);
