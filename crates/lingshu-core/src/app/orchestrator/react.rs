//! # ReActOrchestrator
//!
//! ReAct 编排器实现。
//!
//! 包装现有的 execute_loop，使其符合 Orchestrator trait。

use async_trait::async_trait;
use std::sync::Arc;

use crate::ids::{
    CapabilityRegistry, Event, Orchestrator, OrchestratorError, OrchestratorOutcome, SessionState,
};
use crate::agent::{Agent, AgentBuilder};

pub struct ReActOrchestrator {
    agent: Arc<Agent>,
}

impl ReActOrchestrator {
    pub fn new(agent: Arc<Agent>) -> Self {
        Self { agent }
    }

    pub fn from_builder(builder: AgentBuilder) -> Result<Self, OrchestratorError> {
        let agent = builder.build().map_err(|e| {
            OrchestratorError::new(format!("failed to build agent: {}", e))
        })?;
        Ok(Self::new(Arc::new(agent)))
    }
}

#[async_trait]
impl Orchestrator for ReActOrchestrator {
    fn name(&self) -> &str {
        "react"
    }

    async fn handle_event(
        &self,
        event: Event,
        session: &mut SessionState,
        _registry: &CapabilityRegistry,
    ) -> Result<OrchestratorOutcome, OrchestratorError> {
        match event {
            Event::UserMessage { text } => {
                let text_clone = text.clone();
                session.push_message(Event::user_message(text));
                let result = self.agent.chat(&text_clone).await;
                match result {
                    Ok(response) => Ok(OrchestratorOutcome::reply(response)),
                    Err(e) => Ok(OrchestratorOutcome::error(format!("{}", e))),
                }
            }
            Event::SystemMessage { text } => {
                let text_clone = text.clone();
                session.push_message(Event::system_message(text));
                Ok(OrchestratorOutcome::continue_with(text_clone))
            }
            Event::MemoryRecalled { ref snippets } => {
                let combined = snippets.join("\n\n");
                session.push_message(event);
                Ok(OrchestratorOutcome::continue_with(format!(
                    "[memory]\n{}",
                    combined
                )))
            }
            other => {
                session.push_message(other);
                Ok(OrchestratorOutcome::continue_with(format!(
                    "unhandled event"
                )))
            }
        }
    }
}