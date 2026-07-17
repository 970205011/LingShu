//! # Memory Gateway IDS
//!
//! 记忆读写边界接口。
//!
//! 定义记忆层的读写边界，确保大脑只写高层记忆，小脑不写长期记忆。

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemoryKind {
    ShortTerm,
    LongTerm,
    Episodic,
    Semantic,
    Procedural,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryEntry {
    pub id: String,
    pub kind: MemoryKind,
    pub content: String,
    pub metadata: serde_json::Value,
    pub created_at: std::time::SystemTime,
    pub accessed_at: std::time::SystemTime,
    pub relevance_score: f32,
}

impl MemoryEntry {
    pub fn new(kind: MemoryKind, content: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            kind,
            content: content.into(),
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            created_at: std::time::SystemTime::now(),
            accessed_at: std::time::SystemTime::now(),
            relevance_score: 0.0,
        }
    }

    pub fn metadata(mut self, key: &str, value: serde_json::Value) -> Self {
        if let serde_json::Value::Object(ref mut map) = self.metadata {
            map.insert(key.to_string(), value);
        }
        self
    }

    pub fn relevance_score(mut self, score: f32) -> Self {
        self.relevance_score = score;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryQuery {
    pub query: String,
    pub kind: Option<MemoryKind>,
    pub max_results: usize,
    pub min_relevance: f32,
}

impl MemoryQuery {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            kind: None,
            max_results: 10,
            min_relevance: 0.5,
        }
    }

    pub fn kind(mut self, kind: MemoryKind) -> Self {
        self.kind = Some(kind);
        self
    }

    pub fn max_results(mut self, max: usize) -> Self {
        self.max_results = max;
        self
    }

    pub fn min_relevance(mut self, min: f32) -> Self {
        self.min_relevance = min;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryWriteOptions {
    pub kind: MemoryKind,
    pub overwrite_if_exists: bool,
    pub tags: Vec<String>,
}

impl Default for MemoryWriteOptions {
    fn default() -> Self {
        Self {
            kind: MemoryKind::LongTerm,
            overwrite_if_exists: false,
            tags: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryError {
    pub message: String,
    pub recoverable: bool,
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for MemoryError {}

impl MemoryError {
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
pub trait MemoryGateway: Send + Sync + 'static {
    fn name(&self) -> &str;

    async fn read(&self, query: MemoryQuery) -> Result<Vec<MemoryEntry>, MemoryError>;

    async fn write(&self, content: String, options: MemoryWriteOptions) -> Result<String, MemoryError>;

    async fn delete(&self, id: &str) -> Result<(), MemoryError>;

    async fn list(&self, kind: Option<MemoryKind>) -> Result<Vec<MemoryEntry>, MemoryError>;

    async fn recall(&self, context: &str) -> Result<Vec<MemoryEntry>, MemoryError>;

    fn is_available(&self) -> bool {
        true
    }
}