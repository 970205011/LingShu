use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use crate::{ExecutionMode, ModeResolver, TurnContext};

/// Test isolation configuration to ensure replay evaluations are deterministic
/// and not affected by existing memory, context files, or database state.
#[derive(Debug, Default, Clone)]
pub struct TestIsolationConfig {
    pub skip_memory: bool,
    pub skip_context_files: bool,
    pub use_in_memory_db: bool,
    pub temp_dir: Option<std::path::PathBuf>,
    pub skills_dir: Option<std::path::PathBuf>,
}

impl TestIsolationConfig {
    pub fn fully_isolated() -> Self {
        TestIsolationConfig {
            skip_memory: true,
            skip_context_files: true,
            use_in_memory_db: true,
            temp_dir: None,
            skills_dir: None,
        }
    }

    pub fn with_temp_dir(mut self, path: std::path::PathBuf) -> Self {
        self.temp_dir = Some(path);
        self
    }

    pub fn with_skills_dir(mut self, path: std::path::PathBuf) -> Self {
        self.skills_dir = Some(path);
        self
    }
}

pub struct GoldenReplay {
    pub name: String,
    pub input: String,
    pub expected_mode: ExecutionMode,
    pub expected_toolsets: Vec<String>,
    pub expected_route_reason: String,
}

pub struct ReplayEvaluator {
    mode_resolver: Arc<dyn ModeResolver>,
}

impl ReplayEvaluator {
    pub fn new(mode_resolver: Arc<dyn ModeResolver>) -> Self {
        ReplayEvaluator { mode_resolver }
    }

    pub fn evaluate_single(&self, replay: &GoldenReplay) -> ReplayResult {
        let ctx = TurnContext {
            user_message: &replay.input,
            session_id: "replay-test",
            cwd: Path::new("/tmp"),
            enabled_toolsets: &replay.expected_toolsets,
            preloaded_skills: &[],
            platform: "linux",
        };
        let plan = self.mode_resolver.resolve(&ctx);

        let mode_match = plan.mode == replay.expected_mode;
        let toolsets_match = plan.enabled_toolsets == replay.expected_toolsets;
        let reason_match = plan.route_reason == replay.expected_route_reason;

        ReplayResult {
            name: replay.name.clone(),
            input: replay.input.clone(),
            expected_mode: replay.expected_mode.clone(),
            actual_mode: plan.mode,
            expected_toolsets: replay.expected_toolsets.clone(),
            actual_toolsets: plan.enabled_toolsets,
            expected_reason: replay.expected_route_reason.clone(),
            actual_reason: plan.route_reason,
            mode_match,
            toolsets_match,
            reason_match,
            all_match: mode_match && toolsets_match && reason_match,
        }
    }

    pub fn evaluate_all(&self, replays: &[GoldenReplay]) -> ReplayReport {
        let mut results = Vec::new();
        let mut passed = 0;
        let mut failed = 0;

        for replay in replays {
            let result = self.evaluate_single(replay);
            if result.all_match {
                passed += 1;
            } else {
                failed += 1;
            }
            results.push(result);
        }

        ReplayReport {
            total: replays.len(),
            passed,
            failed,
            pass_rate: passed as f64 / replays.len() as f64,
            results,
        }
    }
}

pub struct ReplayResult {
    pub name: String,
    pub input: String,
    pub expected_mode: ExecutionMode,
    pub actual_mode: ExecutionMode,
    pub expected_toolsets: Vec<String>,
    pub actual_toolsets: Vec<String>,
    pub expected_reason: String,
    pub actual_reason: String,
    pub mode_match: bool,
    pub toolsets_match: bool,
    pub reason_match: bool,
    pub all_match: bool,
}

pub struct ReplayReport {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub pass_rate: f64,
    pub results: Vec<ReplayResult>,
}

impl std::fmt::Display for ReplayReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Replay Report")?;
        writeln!(f, "=============")?;
        writeln!(f, "Total: {} | Passed: {} | Failed: {} | Rate: {:.2}%",
            self.total, self.passed, self.failed, self.pass_rate * 100.0)?;
        writeln!(f)?;
        for result in &self.results {
            let status = if result.all_match { "PASS" } else { "FAIL" };
            writeln!(f, "[{}] {}", status, result.name)?;
            if !result.all_match {
                writeln!(f, "  Input: {}", result.input)?;
                writeln!(f, "  Mode: expected {:?}, got {:?}", result.expected_mode, result.actual_mode)?;
                writeln!(f, "  Reason: expected \"{}\", got \"{}\"", result.expected_reason, result.actual_reason)?;
            }
        }
        Ok(())
    }
}

pub struct SkillMatchStats {
    pub total_inputs: usize,
    pub matched_skills: HashMap<String, usize>,
    pub no_match_count: usize,
    pub skill_names: HashSet<String>,
}

impl SkillMatchStats {
    pub fn new(skill_names: &[String]) -> Self {
        SkillMatchStats {
            total_inputs: 0,
            matched_skills: HashMap::new(),
            no_match_count: 0,
            skill_names: skill_names.iter().cloned().collect(),
        }
    }

    pub fn record_match(&mut self, skill_name: &str) {
        *self.matched_skills.entry(skill_name.to_string()).or_insert(0) += 1;
    }

    pub fn record_no_match(&mut self) {
        self.no_match_count += 1;
    }

    pub fn hit_rate(&self) -> f64 {
        if self.total_inputs == 0 {
            0.0
        } else {
            (self.total_inputs - self.no_match_count) as f64 / self.total_inputs as f64
        }
    }

    pub fn per_skill_hit_rate(&self) -> HashMap<String, f64> {
        let mut rates = HashMap::new();
        for name in &self.skill_names {
            let count = self.matched_skills.get(name).copied().unwrap_or(0);
            rates.insert(name.clone(), count as f64 / self.total_inputs as f64);
        }
        rates
    }
}

pub struct HitRateReport {
    pub total_inputs: usize,
    pub hit_rate: f64,
    pub per_skill_rates: HashMap<String, f64>,
    pub skill_names: Vec<String>,
    pub recommended_action: String,
}

impl std::fmt::Display for HitRateReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Skill Hit Rate Report")?;
        writeln!(f, "=====================")?;
        writeln!(f, "Total inputs: {}", self.total_inputs)?;
        writeln!(f, "Overall hit rate: {:.2}%", self.hit_rate * 100.0)?;
        writeln!(f)?;
        writeln!(f, "Per-skill hit rates:")?;
        for name in &self.skill_names {
            if let Some(rate) = self.per_skill_rates.get(name) {
                writeln!(f, "  - {}: {:.2}%", name, rate * 100.0)?;
            }
        }
        writeln!(f)?;
        writeln!(f, "Recommended action: {}", self.recommended_action)?;
        Ok(())
    }
}

pub fn generate_hit_rate_report(stats: &SkillMatchStats) -> HitRateReport {
    let hit_rate = stats.hit_rate();
    let recommended_action = if hit_rate < 0.15 {
        "Phase 2 downgraded: only add manifest fields, do not build router".to_string()
    } else if hit_rate < 0.40 {
        "Build deterministic rule-based router only, skip small model classification".to_string()
    } else {
        "Proceed with full plan: deterministic router + evaluate small model classification in phase 2".to_string()
    };

    HitRateReport {
        total_inputs: stats.total_inputs,
        hit_rate,
        per_skill_rates: stats.per_skill_hit_rate(),
        skill_names: stats.skill_names.iter().cloned().collect(),
        recommended_action,
    }
}
