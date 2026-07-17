//! # Capability IDS
//!
//! 能力抽象与注册表接口。
//!
//! 大脑、小脑、记忆、向量检索等都是能力的实现。

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::task::{Task, TaskKind, TaskResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CapabilityError {
    pub message: String,
    pub recoverable: bool,
}

impl std::fmt::Display for CapabilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CapabilityError {}

impl CapabilityError {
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

#[async_trait]
pub trait Capability: Send + Sync + 'static {
    fn name(&self) -> &str;

    fn supported_tasks(&self) -> Vec<TaskKind>;

    async fn invoke(&self, task: Task) -> Result<TaskResult, CapabilityError>;

    fn is_available(&self) -> bool {
        true
    }
}

pub struct CapabilityRegistry {
    capabilities: std::collections::HashMap<String, Box<dyn Capability>>,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        Self {
            capabilities: std::collections::HashMap::new(),
        }
    }

    pub fn register(&mut self, capability: Box<dyn Capability>) {
        self.capabilities
            .insert(capability.name().to_string(), capability);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Capability> {
        self.capabilities.get(name).map(|c| c.as_ref())
    }

    pub fn find_by_task(&self, task_kind: &TaskKind) -> Vec<&dyn Capability> {
        self.capabilities
            .values()
            .filter(|c| c.supported_tasks().contains(task_kind))
            .map(|c| c.as_ref())
            .collect()
    }

    pub fn list_available(&self) -> Vec<&str> {
        self.capabilities
            .values()
            .filter(|c| c.is_available())
            .map(|c| c.name())
            .collect()
    }

    pub fn len(&self) -> usize {
        self.capabilities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.capabilities.is_empty()
    }
}

impl Default for CapabilityRegistry {
    fn default() -> Self {
        Self::new()
    }
}