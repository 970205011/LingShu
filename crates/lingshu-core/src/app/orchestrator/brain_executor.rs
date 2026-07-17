//! # BrainExecutorOrchestrator
//!
//! 大小脑架构编排器实现。
//!
//! 大脑负责：用户意图理解、方案制定、对话、状态决策。
//! 小脑负责：接受任务包、拆解工具调用、执行、返回结果。

use async_trait::async_trait;
use std::sync::Arc;

use crate::ids::{
    CapabilityRegistry, Event, MemoryGateway, Orchestrator, OrchestratorError, OrchestratorOutcome,
    SessionState, Task, TaskKind, TaskResult,
};
use lingshu_llm::LLMProvider;
use lingshu_tools::registry::ToolRegistry;

struct Brain {
    provider: Arc<dyn LLMProvider>,
    memory_gateway: Option<Arc<dyn MemoryGateway>>,
}

struct Executor {
    provider: Arc<dyn LLMProvider>,
    tool_registry: Option<Arc<ToolRegistry>>,
}

pub struct BrainExecutorOrchestrator {
    brain: Brain,
    executor: Executor,
}

impl BrainExecutorOrchestrator {
    pub fn new(
        brain_provider: Arc<dyn LLMProvider>,
        executor_provider: Arc<dyn LLMProvider>,
        memory_gateway: Option<Arc<dyn MemoryGateway>>,
        tool_registry: Option<Arc<ToolRegistry>>,
    ) -> Self {
        Self {
            brain: Brain {
                provider: brain_provider,
                memory_gateway,
            },
            executor: Executor {
                provider: executor_provider,
                tool_registry,
            },
        }
    }
}

#[async_trait]
impl Orchestrator for BrainExecutorOrchestrator {
    fn name(&self) -> &str {
        "brain-executor"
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

                if let Some(ref memory) = self.brain.memory_gateway {
                    let recalled = memory.recall(&text_clone).await;
                    if let Ok(snippets) = recalled {
                        if !snippets.is_empty() {
                            let contents: Vec<String> =
                                snippets.into_iter().map(|e| e.content).collect();
                            session.push_message(Event::memory_recalled(contents));
                        }
                    }
                }

                let task = Task::new(text_clone).kind(TaskKind::Planning);

                Ok(OrchestratorOutcome::delegate(task))
            }
            Event::ToolCompleted { task_id, result } => {
                let result_clone = result.clone();
                session.push_message(Event::tool_completed(task_id.clone(), result));

                let summary = format!("任务 {} 完成：{}", task_id, result_clone);

                if let Some(ref memory) = self.brain.memory_gateway {
                    let _ = memory
                        .write(
                            summary.clone(),
                            crate::ids::MemoryWriteOptions::default(),
                        )
                        .await;
                }

                Ok(OrchestratorOutcome::reply(summary))
            }
            _ => Ok(OrchestratorOutcome::continue_with(format!(
                "unhandled event: {:?}",
                event
            ))),
        }
    }
}

impl Brain {
    async fn plan(&self, user_message: &str) -> Result<Task, OrchestratorError> {
        Ok(Task::new(user_message).kind(TaskKind::Planning))
    }

    async fn summarize(&self, results: &[TaskResult]) -> Result<String, OrchestratorError> {
        Ok(results
            .iter()
            .map(|r| r.summary.clone())
            .collect::<Vec<_>>()
            .join("\n\n"))
    }
}

impl Executor {
    async fn execute(&self, task: Task) -> Result<TaskResult, OrchestratorError> {
        Ok(TaskResult::success(format!(
            "执行任务：{}",
            task.goal
        )))
    }
}