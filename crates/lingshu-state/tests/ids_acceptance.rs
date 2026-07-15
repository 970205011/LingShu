//! # IDS 验收测试
//!
//! 验证 lingshu-state 的公共接口（IDS）是否正确工作。

use lingshu_state::ids::*;

#[test]
fn ids_types_are_accessible() {
    let _session_db: SessionDb;
    let _kanban_db: KanbanDb;
}

#[test]
fn session_types_are_accessible() {
    let _record: SessionRecord;
    let _summary: SessionSummary;
    let _search_hit: SessionSearchHit;
    let _activity: DailyActivity;
    let _stats: SessionStats;
}

#[test]
fn kanban_types_are_accessible() {
    let _task: KanbanTask;
    let _status: KanbanStatus;
    let _comment: KanbanComment;
    let _run: KanbanRun;
}

#[test]
fn surreal_functions_are_accessible() {
    let _ = surreal_status();
}
