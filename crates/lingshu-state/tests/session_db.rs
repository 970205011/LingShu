use lingshu_state::*;
use lingshu_types::{Message, Role};
use uuid::Uuid;

fn unique_id(prefix: &str) -> String {
    format!("{}-{}", prefix, Uuid::new_v4().as_simple().to_string())
}

async fn cleanup_test_session(db: &SessionDb, session_id: &str) {
    let _ = db.delete_session(session_id).await;
}

async fn connect_db() -> Option<SessionDb> {
    if let Err(e) = ensure_surreal_running() {
        eprintln!("SKIP: Failed to ensure SurrealDB is running: {}", e);
        return None;
    }
    
    match SessionDb::connect_local().await {
        Ok(db) => Some(db),
        Err(e) => {
            eprintln!("SKIP: SurrealDB not available: {}", e);
            None
        }
    }
}

fn make_session_record(id: &str, source: &str) -> SessionRecord {
    SessionRecord {
        id: id.to_string(),
        source: source.to_string(),
        user_id: None,
        model: None,
        system_prompt: None,
        parent_session_id: None,
        started_at: 1234567890.0,
        ended_at: None,
        end_reason: None,
        message_count: 0,
        tool_call_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        reasoning_tokens: 0,
        estimated_cost_usd: None,
        title: None,
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    }
}

#[tokio::test]
async fn session_db_connect_and_create_namespace() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-connect");
    assert!(db.save_session(&SessionRecord {
        id: session_id.clone(),
        source: "cli".to_string(),
        user_id: None,
        model: Some("openai/gpt-4o-mini".to_string()),
        system_prompt: None,
        parent_session_id: None,
        started_at: 1234567890.0,
        ended_at: None,
        end_reason: None,
        message_count: 0,
        tool_call_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        reasoning_tokens: 0,
        estimated_cost_usd: None,
        title: None,
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    }).await.is_ok());
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_save_and_get_session() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-save-get");
    
    let record = SessionRecord {
        id: session_id.to_string(),
        source: "cli".to_string(),
        user_id: Some("user1".to_string()),
        model: Some("openai/gpt-4o-mini".to_string()),
        system_prompt: None,
        parent_session_id: None,
        started_at: 1234567890.0,
        ended_at: None,
        end_reason: None,
        message_count: 5,
        tool_call_count: 2,
        input_tokens: 1000,
        output_tokens: 500,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        reasoning_tokens: 0,
        estimated_cost_usd: Some(0.01),
        title: Some("Test Session".to_string()),
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    };
    
    assert!(db.save_session(&record).await.is_ok());
    let retrieved = db.get_session(&session_id).await.expect("get session");
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().id, session_id);
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_ensure_session_row() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-ensure");
    
    assert!(db.ensure_session_row(&session_id, "cli", Some("user1"), Some("openai/gpt-4o-mini")).await.is_ok());
    let retrieved = db.get_session(&session_id).await.expect("get session");
    assert!(retrieved.is_some());
    assert_eq!(retrieved.unwrap().source, "cli");
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_list_sessions() {
    let Some(db) = connect_db().await else {
        return;
    };
    
    let _summaries = db.list_sessions(10).await.expect("list sessions");
}

#[tokio::test]
async fn session_db_update_title() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-title");
    
    assert!(db.save_session(&make_session_record(&session_id, "cli")).await.is_ok());
    
    assert!(db.update_session_title(&session_id, "Updated Title").await.is_ok());
    let retrieved = db.get_session(&session_id).await.expect("get session");
    assert_eq!(retrieved.unwrap().title, Some("Updated Title".to_string()));
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_end_session() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-end");
    
    assert!(db.save_session(&make_session_record(&session_id, "cli")).await.is_ok());
    
    assert!(db.end_session(&session_id, "completed").await.is_ok());
    let retrieved = db.get_session(&session_id).await.expect("get session").unwrap();
    assert!(retrieved.ended_at.is_some());
    assert_eq!(retrieved.end_reason, Some("completed".to_string()));
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_save_and_get_messages() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-messages");
    
    assert!(db.ensure_session_row(&session_id, "cli", None, None).await.is_ok());
    
    let messages = vec![
        Message::user("Hello"),
        Message::assistant("Hi there!"),
    ];
    
    for msg in &messages {
        assert!(db.save_message(&session_id, msg).await.is_ok());
    }
    
    let retrieved = db.get_messages(&session_id).await.expect("get messages");
    assert_eq!(retrieved.len(), 2);
    assert_eq!(retrieved[0].role, Role::User);
    assert_eq!(retrieved[1].role, Role::Assistant);
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_search_empty_query() {
    let Some(db) = connect_db().await else {
        return;
    };
    
    let results = db.search("", 10).await.expect("search with empty query");
    assert!(results.is_empty());
    
    let results = db.search("   ", 10).await.expect("search with whitespace");
    assert!(results.is_empty());
}

#[tokio::test]
async fn session_db_search_with_content() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-search");
    
    assert!(db.ensure_session_row(&session_id, "cli", None, None).await.is_ok());
    assert!(db.save_message(&session_id, &Message::user("This is a test message about rust programming")).await.is_ok());
    
    let results = db.search("rust", 10).await.expect("search for 'rust'");
    assert!(results.len() >= 1);
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_delete_session() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-delete");
    
    assert!(db.save_session(&make_session_record(&session_id, "cli")).await.is_ok());
    
    assert!(db.delete_session(&session_id).await.is_ok());
    let retrieved = db.get_session(&session_id).await.expect("get session");
    assert!(retrieved.is_none());
}

#[tokio::test]
async fn session_db_sanitize_title() {
    assert_eq!(SessionDb::sanitize_title("Valid Title").unwrap(), Some("Valid Title".to_string()));
    assert_eq!(SessionDb::sanitize_title("").unwrap(), None);
    assert_eq!(SessionDb::sanitize_title("   ").unwrap(), None);
    
    let long_title = "a".repeat(201);
    assert_eq!(SessionDb::sanitize_title(&long_title).unwrap(), None);
}

#[tokio::test]
async fn session_db_resolve_session() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-resolve");
    let title = unique_id("Test Resolve Session");
    
    assert!(db.save_session(&SessionRecord {
        id: session_id.to_string(),
        source: "cli".to_string(),
        title: Some(title.clone()),
        user_id: None,
        model: None,
        system_prompt: None,
        parent_session_id: None,
        started_at: 1234567890.0,
        ended_at: None,
        end_reason: None,
        message_count: 0,
        tool_call_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        reasoning_tokens: 0,
        estimated_cost_usd: None,
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    }).await.is_ok());
    
    assert_eq!(db.resolve_session(&session_id).await.expect("resolve by id"), Some(session_id.to_string()));
    assert_eq!(db.resolve_session(&title).await.expect("resolve by title"), Some(session_id.to_string()));
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_goals_set_and_get() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-goals");
    
    assert!(db.goals_set(&session_id, "Test Goal", 10).await.is_ok());
    
    let goal = db.goals_active(&session_id).await.expect("get goals");
    assert_eq!(goal.goal_text, Some("Test Goal".to_string()));
    assert!(goal.subgoals.is_empty());
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_goals_push_subgoal() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-subgoals");
    
    assert!(db.goals_set(&session_id, "Main Goal", 10).await.is_ok());
    assert!(db.goals_push_subgoal(&session_id, "Subgoal 1").await.is_ok());
    assert!(db.goals_push_subgoal(&session_id, "Subgoal 2").await.is_ok());
    
    let goal = db.goals_active(&session_id).await.expect("get goals");
    assert_eq!(goal.subgoals.len(), 2);
    assert_eq!(goal.subgoals[0].text, "Subgoal 1");
    assert_eq!(goal.subgoals[1].text, "Subgoal 2");
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_record_model_transfer() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-transfer");
    
    assert!(db.record_model_transfer(&session_id, "gpt-4", "gpt-4o-mini", "cost saving").await.is_ok());
    
    let transfers = db.list_model_transfers(&session_id).await.expect("list transfers");
    assert_eq!(transfers.len(), 1);
    assert_eq!(transfers[0].from_model, "gpt-4");
    assert_eq!(transfers[0].to_model, "gpt-4o-mini");
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_session_statistics() {
    let Some(db) = connect_db().await else {
        return;
    };
    
    let stats = db.session_statistics().await.expect("get stats");
    assert!(stats.total_sessions >= 0);
    assert!(stats.total_messages >= 0);
}

#[tokio::test]
async fn session_db_rebind_session_routing() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-rebind");
    
    assert!(db.save_session(&SessionRecord {
        id: session_id.to_string(),
        source: "cli".to_string(),
        user_id: Some("user1".to_string()),
        model: None,
        system_prompt: None,
        parent_session_id: None,
        started_at: 1234567890.0,
        ended_at: None,
        end_reason: None,
        message_count: 0,
        tool_call_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        cache_write_tokens: 0,
        reasoning_tokens: 0,
        estimated_cost_usd: None,
        title: None,
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    }).await.is_ok());
    
    assert!(db.rebind_session_routing(&session_id, "feishu", Some("user2")).await.is_ok());
    
    let retrieved = db.get_session(&session_id).await.expect("get session").unwrap();
    assert_eq!(retrieved.source, "feishu");
    assert_eq!(retrieved.user_id, Some("user2".to_string()));
    cleanup_test_session(&db, &session_id).await;
}

#[tokio::test]
async fn session_db_handoff_flow() {
    let Some(db) = connect_db().await else {
        return;
    };
    let session_id = unique_id("test-session-handoff");
    
    assert!(db.save_session(&make_session_record(&session_id, "cli")).await.is_ok());
    
    assert!(db.request_session_handoff(&session_id, "feishu").await.expect("request handoff"));
    
    let status = db.get_session_handoff_status(&session_id).await.expect("get status").unwrap();
    assert_eq!(status.state, "pending");
    assert_eq!(status.platform, Some("feishu".to_string()));
    
    assert!(db.claim_session_handoff(&session_id).await.expect("claim handoff"));
    
    let status = db.get_session_handoff_status(&session_id).await.expect("get status");
    assert_eq!(status.unwrap().state, "running");
    
    assert!(db.complete_session_handoff(&session_id).await.is_ok());
    
    let status = db.get_session_handoff_status(&session_id).await.expect("get status");
    assert_eq!(status.unwrap().state, "completed");
    cleanup_test_session(&db, &session_id).await;
}
