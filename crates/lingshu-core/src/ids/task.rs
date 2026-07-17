//! # Task IDS
//!
//! 任务契约接口。
//!
//! 定义大脑与执行器之间的任务传递格式。

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskKind {
    ToolExecution,
    KnowledgeRetrieval,
    Reflection,
    Planning,
    Summarization,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Termination {
    pub max_iterations: u32,
    pub max_duration: Option<Duration>,
    pub success_criteria: String,
}

impl Default for Termination {
    fn default() -> Self {
        Self {
            max_iterations: 20,
            max_duration: None,
            success_criteria: "任务完成".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskContext {
    pub relevant_files: Vec<String>,
    pub user_preferences: serde_json::Value,
    pub session_metadata: serde_json::Value,
}

impl Default for TaskContext {
    fn default() -> Self {
        Self {
            relevant_files: Vec::new(),
            user_preferences: serde_json::Value::Object(serde_json::Map::new()),
            session_metadata: serde_json::Value::Object(serde_json::Map::new()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub task_id: String,
    pub kind: TaskKind,
    pub goal: String,
    pub expected_output: String,
    pub tools: Vec<String>,
    pub termination: Termination,
    pub context: TaskContext,
}

impl Task {
    pub fn new(goal: impl Into<String>) -> Self {
        Self {
            task_id: uuid::Uuid::new_v4().to_string(),
            kind: TaskKind::ToolExecution,
            goal: goal.into(),
            expected_output: String::new(),
            tools: Vec::new(),
            termination: Termination::default(),
            context: TaskContext::default(),
        }
    }

    pub fn task_id(mut self, task_id: impl Into<String>) -> Self {
        self.task_id = task_id.into();
        self
    }

    pub fn kind(mut self, kind: TaskKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn expected_output(mut self, expected: impl Into<String>) -> Self {
        self.expected_output = expected.into();
        self
    }

    pub fn tools(mut self, tools: Vec<String>) -> Self {
        self.tools = tools;
        self
    }

    pub fn termination(mut self, termination: Termination) -> Self {
        self.termination = termination;
        self
    }

    pub fn context(mut self, context: TaskContext) -> Self {
        self.context = context;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskTrace {
    pub tool_name: String,
    pub args: serde_json::Value,
    pub result: String,
    pub duration_ms: u64,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskResult {
    pub summary: String,
    pub detail: Option<String>,
    pub traces: Vec<TaskTrace>,
    pub success: bool,
    pub duration_ms: u64,
    pub api_calls: u32,
}

impl TaskResult {
    pub fn success(summary: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            detail: None,
            traces: Vec::new(),
            success: true,
            duration_ms: 0,
            api_calls: 0,
        }
    }

    pub fn failure(error: impl Into<String>) -> Self {
        Self {
            summary: error.into(),
            detail: None,
            traces: Vec::new(),
            success: false,
            duration_ms: 0,
            api_calls: 0,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn traces(mut self, traces: Vec<TaskTrace>) -> Self {
        self.traces = traces;
        self
    }

    pub fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = ms;
        self
    }

    pub fn api_calls(mut self, calls: u32) -> Self {
        self.api_calls = calls;
        self
    }
}