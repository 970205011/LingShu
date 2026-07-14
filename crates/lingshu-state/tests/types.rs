use lingshu_state::*;
use serde_json;

#[test]
fn session_record_serde_roundtrip() {
    let record = SessionRecord {
        id: "test-session-123".into(),
        source: "cli".into(),
        user_id: None,
        model: Some("openai/gpt-4o-mini".into()),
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
        title: Some("Test Session".into()),
        handoff_state: None,
        handoff_platform: None,
        handoff_error: None,
    };
    let json = serde_json::to_string(&record).unwrap();
    let deser: SessionRecord = serde_json::from_str(&json).unwrap();
    assert_eq!(record.id, deser.id);
    assert_eq!(record.source, deser.source);
    assert_eq!(record.model, deser.model);
}

#[test]
fn session_summary_serde_roundtrip() {
    let summary = SessionSummary {
        id: "summary-123".into(),
        source: "gateway".into(),
        model: Some("openai/gpt-4".into()),
        started_at: 1234567890.0,
        message_count: 10,
        title: Some("Summary Test".into()),
    };
    let json = serde_json::to_string(&summary).unwrap();
    let deser: SessionSummary = serde_json::from_str(&json).unwrap();
    assert_eq!(summary.id, deser.id);
    assert_eq!(summary.title, deser.title);
}

#[test]
fn insights_report_default() {
    let report = InsightsReport::default();
    assert_eq!(report.days, 0);
    assert_eq!(report.overview.total_sessions, 0);
}

#[test]
fn search_result_serde_roundtrip() {
    let result = SearchResult {
        session_id: "session-1".into(),
        role: "user".into(),
        snippet: "search result snippet".into(),
        score: 0.85,
    };
    let json = serde_json::to_string(&result).unwrap();
    let deser: SearchResult = serde_json::from_str(&json).unwrap();
    assert_eq!(result.score, deser.score);
}

#[test]
fn kanban_task_serde_roundtrip() {
    let task = KanbanTask {
        id: "task-1".into(),
        title: "Test Task".into(),
        body: Some("Task description".into()),
        status: "todo".into(),
        priority: 0,
        worker_id: None,
        claim_expires: None,
        result: None,
        created_at: 1234567890,
        updated_at: 1234567890,
        consecutive_failures: 0,
        last_failure_error: None,
        max_retries: None,
        current_run_id: None,
        max_runtime_seconds: None,
        assignee: None,
        scheduled_at: None,
    };
    let json = serde_json::to_string(&task).unwrap();
    let deser: KanbanTask = serde_json::from_str(&json).unwrap();
    assert_eq!(task.title, deser.title);
    assert_eq!(task.status, deser.status);
}

#[test]
fn kanban_status_parse() {
    assert_eq!(KanbanStatus::parse("todo"), Some(KanbanStatus::Todo));
    assert_eq!(KanbanStatus::parse("doing"), Some(KanbanStatus::Doing));
    assert_eq!(KanbanStatus::parse("done"), Some(KanbanStatus::Done));
    assert_eq!(KanbanStatus::parse("blocked"), Some(KanbanStatus::Blocked));
    assert_eq!(KanbanStatus::parse("unknown"), None);
}