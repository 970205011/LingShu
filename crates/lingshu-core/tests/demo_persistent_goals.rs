//! Demo E2E for persistent goals — run from repo root via `demo/persistent-goals/run.sh`.
//!
//! Uses `./demo/persistent-goals/` as the logical workspace and a dedicated
//! `LINGSHU_HOME` (set by the shell script) so production state is never touched.

use std::sync::Arc;

use lingshu_core::AgentBuilder;
use lingshu_core::InMemoryGoalStore;
use lingshu_llm::LLMProvider;

const DEMO_GOAL: &str = "Refactor demo/persistent-goals/sample_task.md to async/await";

#[tokio::test(flavor = "multi_thread")]
async fn mock_demo_flow() {
    let provider: Arc<dyn LLMProvider> = Arc::new(lingshu_llm::MockProvider::new());
    let goal_store = Arc::new(InMemoryGoalStore::new());
    let agent = AgentBuilder::new("mock")
        .provider(provider)
        .goal_store(goal_store)
        .build()
        .expect("build agent");

    agent
        .goal_set(DEMO_GOAL)
        .await
        .expect("goal_set must not FK-fail");
    agent
        .subgoal_push("read sample_task.md")
        .await
        .expect("subgoal");
    agent
        .subgoal_push("draft async version")
        .await
        .expect("subgoal 2");

    let show = agent.goal_show().await.expect("show");
    assert!(show.contains("async/await"));
    assert!(show.contains("read sample_task.md"));

    agent.subgoal_done().await.expect("done");
    let after_done = agent.goal_show().await.expect("show after done");
    assert!(after_done.contains("[x] draft async version"));

    agent.force_compress().await;
    let reply = agent
        .chat("Acknowledge the active goal in one short sentence.")
        .await
        .expect("chat after compress");
    assert!(!reply.is_empty());
}