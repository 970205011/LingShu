use std::collections::HashMap;
use std::sync::Arc;

use crate::completion_assessor::assess_completion;
use futures::FutureExt;
use lingshu_embedding::ids::service::EmbeddingService;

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

pub struct SkillEmbedding {
    pub slug: String,
    pub description: String,
    pub embedding: Vec<f32>,
    pub triggers: Vec<String>,
    pub usage_count: u32,
    pub success_count: u32,
}

impl SkillEmbedding {
    pub fn success_rate(&self) -> f64 {
        if self.usage_count == 0 {
            0.5
        } else {
            self.success_count as f64 / self.usage_count as f64
        }
    }
}

pub struct VectorModeResolver {
    embeddings: Vec<SkillEmbedding>,
    embedding_service: Arc<EmbeddingService>,
    similarity_threshold: f64,
    top_k: usize,
    shadow_mode: bool,
    usage_stats: HashMap<String, (u32, u32)>,
}

impl VectorModeResolver {
    pub fn new(
        embedding_service: Arc<EmbeddingService>,
        similarity_threshold: f64,
        top_k: usize,
        shadow_mode: bool,
    ) -> Self {
        VectorModeResolver {
            embeddings: Vec::new(),
            embedding_service,
            similarity_threshold,
            top_k,
            shadow_mode,
            usage_stats: HashMap::new(),
        }
    }

    pub async fn load_skills(&mut self, skills: Vec<(String, String, Vec<String>)>) {
        if !self.embedding_service.enabled {
            return;
        }

        let texts: Vec<String> = skills
            .iter()
            .map(|(_, desc, _)| desc.clone())
            .collect();

        if let Some(primary) = &self.embedding_service.primary {
            if let Ok(embeddings) = primary.embed(&texts).await {
                for ((slug, desc, triggers), embedding) in
                    skills.into_iter().zip(embeddings.into_iter())
                {
                    let (usage_count, success_count) = self.usage_stats.get(&slug).copied().unwrap_or((0, 0));
                    self.embeddings.push(SkillEmbedding {
                        slug,
                        description: desc,
                        embedding,
                        triggers,
                        usage_count,
                        success_count,
                    });
                }
            }
        }
    }

    pub fn record_usage(&mut self, slug: &str, success: bool) {
        let (usage_count, success_count) = self.usage_stats.entry(slug.to_string()).or_insert((0, 0));
        *usage_count += 1;
        if success {
            *success_count += 1;
        }
    }

    fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().zip(b.iter()).map(|(_, y)| y * y).sum::<f32>().sqrt();
        if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            (dot_product / (norm_a * norm_b)) as f64
        }
    }
}

impl ModeResolver for VectorModeResolver {
    fn resolve(&self, ctx: &TurnContext<'_>) -> TurnPlan {
        if !self.embedding_service.enabled || self.embeddings.is_empty() {
            return TurnPlan {
                mode: ExecutionMode::React,
                enabled_toolsets: ctx.enabled_toolsets.to_vec(),
                preloaded_skills: ctx.preloaded_skills.to_vec(),
                skill_shortlist: Vec::new(),
                model_override: None,
                max_iterations: None,
                route_reason: "embedding_disabled".to_string(),
            };
        }

        if let Some(primary) = &self.embedding_service.primary {
            let input_embedding = match primary.embed(&[ctx.user_message.to_string()]).now_or_never() {
                Some(Ok(mut e)) => e.pop().unwrap_or_default(),
                _ => {
                    return TurnPlan {
                        mode: ExecutionMode::React,
                        enabled_toolsets: ctx.enabled_toolsets.to_vec(),
                        preloaded_skills: ctx.preloaded_skills.to_vec(),
                        skill_shortlist: Vec::new(),
                        model_override: None,
                        max_iterations: None,
                        route_reason: "embedding_failed".to_string(),
                    };
                }
            };

            let mut similarities: Vec<(f64, &SkillEmbedding)> = self
                .embeddings
                .iter()
                .map(|emb| (Self::cosine_similarity(&input_embedding, &emb.embedding), emb))
                .collect();

            similarities.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

            let top_matches: Vec<(f64, &SkillEmbedding)> = similarities
                .into_iter()
                .take(self.top_k)
                .filter(|(score, _)| *score >= self.similarity_threshold)
                .collect();

            if !top_matches.is_empty() {
                let mut ranked: Vec<(&SkillEmbedding, f64)> = top_matches
                    .into_iter()
                    .map(|(score, emb)| {
                        let success_bonus = emb.success_rate() * 0.2;
                        (emb, score + success_bonus)
                    })
                    .collect();

                ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

                let best_match = ranked[0].0;

                tracing::info!(
                    "Vector skill match: {} (similarity: {:.4}, success_rate: {:.2})",
                    best_match.slug,
                    ranked[0].1,
                    best_match.success_rate()
                );

                if self.shadow_mode {
                    return TurnPlan {
                        mode: ExecutionMode::React,
                        enabled_toolsets: ctx.enabled_toolsets.to_vec(),
                        preloaded_skills: ctx.preloaded_skills.to_vec(),
                        skill_shortlist: vec![best_match.slug.clone()],
                        model_override: None,
                        max_iterations: None,
                        route_reason: format!("shadow_vector_match:{}", best_match.slug),
                    };
                }

                return TurnPlan {
                    mode: ExecutionMode::Skill {
                        slug: best_match.slug.clone(),
                    },
                    enabled_toolsets: ctx.enabled_toolsets.to_vec(),
                    preloaded_skills: ctx.preloaded_skills.to_vec(),
                    skill_shortlist: ranked.iter().map(|(e, _)| e.slug.clone()).collect(),
                    model_override: None,
                    max_iterations: None,
                    route_reason: format!("vector_match:{}", best_match.slug),
                };
            }
        }

        TurnPlan {
            mode: ExecutionMode::React,
            enabled_toolsets: ctx.enabled_toolsets.to_vec(),
            preloaded_skills: ctx.preloaded_skills.to_vec(),
            skill_shortlist: Vec::new(),
            model_override: None,
            max_iterations: None,
            route_reason: "no_vector_match".to_string(),
        }
    }
}
