//! # Orchestrator IDS
//!
//! 编排器抽象接口。
//!
//! 定义编排器的核心能力：处理事件、调度能力单元、返回结果。

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::event::Event;
use super::capability::CapabilityRegistry;
use super::task::{Task, TaskResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrchestratorError {
    pub message: String,
    pub recoverable: bool,
}

impl std::fmt::Display for OrchestratorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for OrchestratorError {}

impl OrchestratorError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            recoverable: false,
        }
    }

    pub fn recoverable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            recoverable: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrchestratorOutcome {
    Reply { text: String },
    Delegate { task: Task },
    Continue { message: String },
    Done { summary: String },
    Error { error: String },
}

impl OrchestratorOutcome {
    pub fn reply(text: impl Into<String>) -> Self {
        OrchestratorOutcome::Reply { text: text.into() }
    }

    pub fn delegate(task: Task) -> Self {
        OrchestratorOutcome::Delegate { task }
    }

    pub fn continue_with(message: impl Into<String>) -> Self {
        OrchestratorOutcome::Continue {
            message: message.into(),
        }
    }

    pub fn done(summary: impl Into<String>) -> Self {
        OrchestratorOutcome::Done {
            summary: summary.into(),
        }
    }

    pub fn error(error: impl Into<String>) -> Self {
        OrchestratorOutcome::Error { error: error.into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionState {
    pub session_id: String,
    pub messages: Vec<Event>,
    pub metadata: serde_json::Value,
    pub last_active_at: std::time::SystemTime,
}

impl SessionState {
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            messages: Vec::new(),
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            last_active_at: std::time::SystemTime::now(),
        }
    }

    pub fn push_message(&mut self, event: Event) {
        self.messages.push(event);
        self.last_active_at = std::time::SystemTime::now();
    }

    pub fn update_metadata(&mut self, key: &str, value: serde_json::Value) {
        if let serde_json::Value::Object(ref mut map) = self.metadata {
            map.insert(key.to_string(), value);
        }
    }
}

#[async_trait]
pub trait Orchestrator: Send + Sync + 'static {
    fn name(&self) -> &str;

    async fn handle_event(
        &self,
        event: Event,
        session: &mut SessionState,
        registry: &CapabilityRegistry,
    ) -> Result<OrchestratorOutcome, OrchestratorError>;

    async fn initialize(&self, session_id: &str) -> Result<(), OrchestratorError> {
        Ok(())
    }

    async fn shutdown(&self, session_id: &str) -> Result<(), OrchestratorError> {
        Ok(())
    }
}