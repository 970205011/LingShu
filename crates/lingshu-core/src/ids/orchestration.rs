use std::sync::Arc;

use crate::completion_assessor::assess_completion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionMode {
    React,
    Skill { slug: String },
    Workflow { id: String },
    KanbanWorker { task_id: String },
}

impl Default for ExecutionMode {
    fn default() -> Self {
        ExecutionMode::React
    }
}

#[derive(Debug, Clone)]
pub struct TurnPlan {
    pub mode: ExecutionMode,
    pub enabled_toolsets: Vec<String>,
    pub preloaded_skills: Vec<String>,
    pub skill_shortlist: Vec<String>,
    pub model_override: Option<String>,
    pub max_iterations: Option<u32>,
    pub route_reason: String,
}

impl Default for TurnPlan {
    fn default() -> Self {
        TurnPlan {
            mode: ExecutionMode::React,
            enabled_toolsets: Vec::new(),
            preloaded_skills: Vec::new(),
            skill_shortlist: Vec::new(),
            model_override: None,
            max_iterations: None,
            route_reason: "default_react".to_string(),
        }
    }
}

#[derive(Debug)]
pub struct FallbackContext {
    pub summary: String,
    pub blacklist: Vec<ExecutionMode>,
}

#[derive(Debug)]
pub enum PostTurnAction {
    Done,
    Continue { prompt: String },
    FallbackToReact { reason: String, context: FallbackContext },
}

pub struct TurnContext<'a> {
    pub user_message: &'a str,
    pub session_id: &'a str,
    pub cwd: &'a std::path::Path,
    pub enabled_toolsets: &'a [String],
    pub preloaded_skills: &'a [String],
    pub platform: &'a str,
}

pub trait ModeResolver: Send + Sync {
    fn resolve(&self, ctx: &TurnContext<'_>) -> TurnPlan;
}

pub trait PostTurnPolicy: Send + Sync {
    fn decide(&self, ctx: &crate::CompletionContext<'_>) -> PostTurnAction;
}

#[async_trait::async_trait]
pub trait ModeExecutor: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, plan: TurnPlan, core: CoreIds) -> Result<RunOutcome, AgentError>;
}

#[derive(Clone)]
pub struct CoreIds {
    pub llm_provider: Arc<dyn lingshu_llm::LLMProvider>,
    pub tool_registry: Option<Arc<lingshu_tools::ToolRegistry>>,
    pub state_db: Arc<dyn crate::GoalStore>,
    pub context_engine: Option<Arc<dyn crate::ContextEngine>>,
}

pub type RunOutcome = lingshu_types::RunOutcome;
pub type AgentError = lingshu_types::AgentError;

pub struct DefaultModeResolver;

impl ModeResolver for DefaultModeResolver {
    fn resolve(&self, ctx: &TurnContext<'_>) -> TurnPlan {
        TurnPlan {
            mode: ExecutionMode::React,
            enabled_toolsets: ctx.enabled_toolsets.to_vec(),
            preloaded_skills: ctx.preloaded_skills.to_vec(),
            skill_shortlist: Vec::new(),
            model_override: None,
            max_iterations: None,
            route_reason: "default_react".to_string(),
        }
    }
}

pub struct DefaultPostTurnPolicy;

impl PostTurnPolicy for DefaultPostTurnPolicy {
    fn decide(&self, ctx: &crate::CompletionContext<'_>) -> PostTurnAction {
        let outcome = assess_completion(ctx);
        match outcome.state {
            lingshu_types::CompletionDecision::Completed => PostTurnAction::Done,
            lingshu_types::CompletionDecision::Interrupted
            | lingshu_types::CompletionDecision::BudgetExhausted
            | lingshu_types::CompletionDecision::NeedsUserInput
            | lingshu_types::CompletionDecision::Blocked
            | lingshu_types::CompletionDecision::Incomplete
            | lingshu_types::CompletionDecision::Failed
            | lingshu_types::CompletionDecision::NeedsVerification => PostTurnAction::Done,
        }
    }
}
