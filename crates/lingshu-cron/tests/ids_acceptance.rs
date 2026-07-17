//! # IDS 验收测试
//!
//! 验证 lingshu-cron 的公共接口（IDS）是否正确工作。

use lingshu_cron::ids::*;

#[test]
fn schedule_types_are_accessible() {
    let _schedule: Schedule;
}

#[test]
fn schedule_functions_are_accessible() {
    let _ = parse_schedule("every 30 minutes");
    let _ = parse_duration_minutes("30m");
}

#[test]
fn store_types_are_accessible() {
    let _job: CronJob;
    let _store: CronStore;
    let _builder: CronJobBuilder;
    let _deliver: Deliver;
    let _state: JobState;
    let _origin: Origin;
    let _repeat: RepeatConfig;
}

#[test]
fn deliver_variants_exist() {
    let _ = Deliver::Local;
    let _ = Deliver::Origin;
    let _ = Deliver::Platform("test".into());
    let _ = Deliver::Explicit("test".into(), "123".into());
}

#[test]
fn job_state_variants_exist() {
    let _ = JobState::Scheduled;
    let _ = JobState::Paused;
    let _ = JobState::Completed;
    let _ = JobState::Error;
}

#[test]
fn store_functions_are_accessible() {
    let _ = cron_dir();
    let _ = jobs_file();
    let _ = output_dir();
}

#[test]
fn scan_function_is_accessible() {
    let _ = scan_cron_prompt("test prompt");
}

#[test]
fn constants_are_accessible() {
    let _ = SILENT_MARKER;
    let _ = SILENT_HINT;
}
