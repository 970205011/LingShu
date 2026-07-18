//! Demo E2E for persistent goals — run from repo root via `demo/persistent-goals/run.sh`.
//!
//! Uses `./demo/persistent-goals/` as the logical workspace and a dedicated
//! `LINGSHU_HOME` (set by the shell script) so production state is never touched.

use std::sync::Arc;

use lingshu_core::agent::AgentBuilder;
use lingshu_core::is_goal_continuation_text;
use lingshu_llm::LLMProvider;

const DEMO_GOAL: &str = "Refactor demo/persistent-goals/sample_task.md to async/await";

fn demo_db() -> Arc<lingshu_state::SessionDb> {
    let home = std::env::var("LINGSHU_HOME").unwrap_or_else(|_| {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../demo/.lingshu-home");
        root.to_string_lossy().into_owned()
    });
    std::fs::create_dir_all(&home).expect("demo home dir");
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    Arc::new(rt.block_on(lingshu_state::SessionDb::open_default()).expect("open demo state.db"))
}

#[tokio::test]
async fn mock_demo_flow() {
    let db = demo_db();
    let provider: Arc<dyn LLMProvider> = Arc::new(lingshu_llm::MockProvider::new());
    let agent = AgentBuilder::new("mock")
        .provider(provider)
        .state_db(db.clone())
        .build()
        .expect("build agent");

    // Reproduces the TUI bug: /goal before any chat turn.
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

    let sid = agent
        .session_snapshot()
        .await
        .session_id
        .expect("session id after chat");
    let persisted = db.goals_active(&sid).await.expect("db goals");
    assert_eq!(persisted.goal_text.as_deref(), Some(DEMO_GOAL));
}

