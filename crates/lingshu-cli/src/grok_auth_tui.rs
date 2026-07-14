//! In-TUI xAI Grok OAuth — placeholder after ADR-003 removal.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

const PROXY_ACCENT: Color = Color::LightCyan;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrokAuthScreen {
    Start,
    Finish,
}

pub struct GrokAuthTui {
    pub active: bool,
    pub screen: GrokAuthScreen,
    pub busy: bool,
    pub error: Option<String>,
    pub pending_code: Option<String>,
}

impl GrokAuthTui {
    pub fn new() -> Self {
        Self {
            active: false,
            screen: GrokAuthScreen::Start,
            busy: false,
            error: None,
            pending_code: None,
        }
    }

    pub fn close(&mut self) {
        self.active = false;
        self.busy = false;
        self.pending_code = None;
    }

    pub fn set_pending_code(&mut self, code: String) {
        self.pending_code = Some(code);
        self.error = None;
    }

    pub fn title(&self) -> &'static str {
        match self.screen {
            GrokAuthScreen::Start => " Grok sign-in (removed) ",
            GrokAuthScreen::Finish => " Grok sign-in (removed) ",
        }
    }

    pub fn body_lines(&self) -> Vec<Line<'static>> {
        vec![Line::from(Span::styled(
            "OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.",
            Style::default().fg(PROXY_ACCENT).add_modifier(Modifier::ITALIC),
        ))]
    }

    pub fn help_line(&self) -> Line<'static> {
        Line::from(Span::styled(
            " Esc — close ",
            Style::default().fg(Color::DarkGray),
        ))
    }
}

impl Default for GrokAuthTui {
    fn default() -> Self {
        Self::new()
    }
}
