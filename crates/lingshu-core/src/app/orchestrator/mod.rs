//! # Orchestrator Implementations
//!
//! 编排器的具体实现。
//!
//! - ReActOrchestrator: 包装现有的 execute_loop
//! - BrainExecutorOrchestrator: 大小脑架构

pub mod react;
pub mod brain_executor;

pub use react::ReActOrchestrator;
pub use brain_executor::BrainExecutorOrchestrator;