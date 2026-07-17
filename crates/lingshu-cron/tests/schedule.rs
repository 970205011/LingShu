use lingshu_cron::*;

#[test]
fn test_parse_duration_minutes() {
    assert_eq!(parse_duration_minutes("30m").unwrap(), 30);
    assert_eq!(parse_duration_minutes("2h").unwrap(), 120);
    assert_eq!(parse_duration_minutes("1d").unwrap(), 1440);
    assert_eq!(parse_duration_minutes(" 45min ").unwrap(), 45);
    assert_eq!(parse_duration_minutes("3 hours").unwrap(), 180);
}

#[test]
fn test_parse_duration_invalid() {
    assert!(parse_duration_minutes("invalid").is_err());
    assert!(parse_duration_minutes("").is_err());
}

#[test]
fn test_parse_schedule_once() {
    let sched = parse_schedule("30m").unwrap();
    matches!(sched, Schedule::Once { .. });
}

#[test]
fn test_parse_schedule_interval() {
    let sched = parse_schedule("every 30m").unwrap();
    matches!(sched, Schedule::Interval { minutes: 30 });
}

#[test]
fn test_parse_schedule_cron() {
    let sched = parse_schedule("0 9 * * *").unwrap();
    matches!(sched, Schedule::Cron { expr: _ });
}

#[test]
fn test_parse_schedule_iso_timestamp() {
    let sched = parse_schedule("2026-03-15T09:00:00").unwrap();
    matches!(sched, Schedule::Once { run_at: _ });
}

#[test]
fn test_cron_job_builder() {
    let job = CronJobBuilder::new("every 30m", "test prompt")
        .name("Test Job")
        .build()
        .unwrap();
    assert_eq!(job.name, "Test Job");
}

#[test]
fn test_cron_store_path_functions() {
    let dir = cron_dir();
    assert!(dir.is_ok());

    let jobs_file = jobs_file();
    assert!(jobs_file.is_ok());
}



#[test]
fn test_tick_lock_try_acquire() {
    let lock = TickLock::try_acquire();
    assert!(lock.is_ok());
}

#[test]
fn test_deliver_from_str() {
    assert_eq!("local".parse::<Deliver>().unwrap(), Deliver::Local);
    assert_eq!("origin".parse::<Deliver>().unwrap(), Deliver::Origin);
    assert_eq!("telegram".parse::<Deliver>().unwrap(), Deliver::Platform("telegram".into()));
    assert_eq!("telegram:123".parse::<Deliver>().unwrap(), Deliver::Explicit("telegram".into(), "123".into()));
}

#[test]
fn test_repeat_config() {
    let forever = RepeatConfig::forever();
    assert!(!forever.exhausted());

    let once = RepeatConfig::once();
    assert!(!once.exhausted());

    let mut done = RepeatConfig::once();
    done.completed = 1;
    assert!(done.exhausted());
}

#[test]
fn test_job_state_str() {
    assert_eq!(JobState::Scheduled.as_str(), "scheduled");
    assert_eq!(JobState::Paused.as_str(), "paused");
    assert_eq!(JobState::Completed.as_str(), "completed");
    assert_eq!(JobState::Error.as_str(), "error");
}