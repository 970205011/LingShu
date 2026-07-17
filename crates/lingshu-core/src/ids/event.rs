//! # Event IDS
//!
//! 统一事件模型接口。
//!
//! 所有输入都抽象成事件，包括用户消息、记忆唤醒、定时任务、子代理完成等。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Event {
    UserMessage { text: String },
    MemoryRecalled { snippets: Vec<String> },
    ToolCompleted { task_id: String, result: String },
    CronTriggered { job_id: String },
    SubAgentFinished { agent_id: String, result: String },
    AgentError { error: String },
    SystemMessage { text: String },
}

impl Event {
    pub fn user_message(text: impl Into<String>) -> Self {
        Event::UserMessage { text: text.into() }
    }

    pub fn system_message(text: impl Into<String>) -> Self {
        Event::SystemMessage { text: text.into() }
    }

    pub fn tool_completed(task_id: impl Into<String>, result: impl Into<String>) -> Self {
        Event::ToolCompleted {
            task_id: task_id.into(),
            result: result.into(),
        }
    }

    pub fn sub_agent_finished(agent_id: impl Into<String>, result: impl Into<String>) -> Self {
        Event::SubAgentFinished {
            agent_id: agent_id.into(),
            result: result.into(),
        }
    }

    pub fn memory_recalled(snippets: Vec<String>) -> Self {
        Event::MemoryRecalled { snippets }
    }

    pub fn cron_triggered(job_id: impl Into<String>) -> Self {
        Event::CronTriggered { job_id: job_id.into() }
    }

    pub fn agent_error(error: impl Into<String>) -> Self {
        Event::AgentError { error: error.into() }
    }
}