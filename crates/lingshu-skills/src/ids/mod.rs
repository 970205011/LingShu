//! # Public interface definitions (IDS) for lingshu-skills
//!
//! This module defines the stable public API for skill management.
//! All external callers should use this module.

pub use crate::skills::ArchiveEligibility;
pub use crate::skills::archive_skill;
pub use crate::skills::check_archive_eligibility;
pub use crate::skills::format_archived_list;
pub use crate::skills::list_archived;
pub use crate::skills::restore_skill;

pub use crate::skills::SnapshotManifest;
pub use crate::skills::format_backup_list;
pub use crate::skills::list_snapshots;
pub use crate::skills::maybe_snapshot_before_mutate;
pub use crate::skills::rollback_snapshot;
pub use crate::skills::snapshot_skills;

pub use crate::skills::SkillBundleDef;
pub use crate::skills::build_bundle_invocation_message;
pub use crate::skills::delete_bundle;
pub use crate::skills::format_bundles_list;
pub use crate::skills::get_skill_bundles;
pub use crate::skills::handle_bundles_subcommand;
pub use crate::skills::invalidate_bundle_cache;
pub use crate::skills::list_bundles;
pub use crate::skills::reload_bundles;
pub use crate::skills::resolve_bundle_command_key;
pub use crate::skills::save_bundle;

pub use crate::skills::SkillConfigEntry;
pub use crate::skills::format_skill_config_show;
pub use crate::skills::handle_skills_config_subcommand;
pub use crate::skills::scan_skill_config_entries;
pub use crate::skills::set_skill_config_value;

pub use crate::skills::SkillsScanContext;
pub use crate::skills::merge_disabled_skills;

pub use crate::skills::CredentialFileSpec;
pub use crate::skills::SkillCredentialRequirement;
pub use crate::skills::credential_file_present;
pub use crate::skills::missing_credential_files;
pub use crate::skills::skill_missing_credential_files;

pub use crate::skills::CuratorSettings;
pub use crate::skills::StaleReason;
pub use crate::skills::StaleSkill;
pub use crate::skills::find_prune_candidates;
pub use crate::skills::find_stale_skills;
pub use crate::skills::format_curator_status;
pub use crate::skills::format_stale_report;
pub use crate::skills::handle_curator_subcommand;

pub use crate::skills::SkillCommandInfo;
pub use crate::skills::SkillsReloadDiff;
pub use crate::skills::format_reload_diff;
pub use crate::skills::list_installed_skill_slugs;
pub use crate::skills::reload_skills;
pub use crate::skills::resolve_skill_command_key;
pub use crate::skills::scan_skill_commands;

pub use crate::skills::SkillOfferMeta;
pub use crate::skills::parse_offer_meta;
pub use crate::skills::skill_matches_environment;
pub use crate::skills::skill_matches_platform;

pub use crate::skills::SlashInvocation;
pub use crate::skills::SlashInvocationKind;
pub use crate::skills::build_skill_invocation_message;
pub use crate::skills::enrich_message_for_skill_slash;
pub use crate::skills::resolve_slash_invocation;
pub use crate::skills::resolve_slash_line;

pub use crate::skills::format_slash_setup_note;
pub use crate::skills::format_slash_supporting_files;
pub use crate::skills::list_supporting_files;

pub use crate::skills::PreprocessOptions;
pub use crate::skills::expand_inline_shell;
pub use crate::skills::format_skill_config_block;
pub use crate::skills::preprocess_options_from_config;
pub use crate::skills::preprocess_skill_content;
pub use crate::skills::substitute_template_vars;

pub use crate::skills::CuratorState;
pub use crate::skills::load_curator_state;
pub use crate::skills::maybe_run_scheduled_curator;
pub use crate::skills::seed_curator_deferred_if_needed;
pub use crate::skills::set_curator_paused;

pub use crate::skills::slugify;

pub use crate::skills::activity_count;
pub use crate::skills::bump_patch;
pub use crate::skills::bump_use;
pub use crate::skills::bump_view;
pub use crate::skills::format_usage_summary;
pub use crate::skills::is_pinned;
pub use crate::skills::set_pinned;

pub use crate::skills::PendingWriteRecord;

pub use crate::skills::MemorySubcommandContext;
pub use crate::skills::MemoryWriteGate;
pub use crate::skills::MemoryWritePayload;
pub use crate::skills::apply_pending_memory_write;
pub use crate::skills::format_memory_pending_state;
pub use crate::skills::handle_memory_pending_subcommand;
pub use crate::skills::maybe_gate_memory_write;
pub use crate::skills::memory_write_approval_enabled;

pub use crate::skills::SkillManageGate;
pub use crate::skills::SkillsSubcommandContext;
pub use crate::skills::apply_pending_skill_write;
pub use crate::skills::apply_skill_manage_payload;
pub use crate::skills::format_skills_pending_state;
pub use crate::skills::handle_skills_pending_subcommand;
pub use crate::skills::maybe_gate_skill_manage;
pub use crate::skills::skills_write_approval_enabled;

pub use crate::skills::ConditionalActivation;
pub use crate::skills::EnvVarSpec;
pub use crate::skills::SkillMeta;
pub use crate::skills::check_missing_env_vars;
pub use crate::skills::find_skill_dir;
pub use crate::skills::find_skill_dir_in_roots;
pub use crate::skills::find_skill_dir_public;
pub use crate::skills::hub_installed_skill_names;
pub use crate::skills::is_bundled_skill;
pub use crate::skills::parse_skill_frontmatter;
pub use crate::skills::resolve_skill_directories;
pub use crate::skills::skill_missing_env_specs;

pub use crate::skills::load_skill_prompt_bundle;

pub use crate::skills::invalidate_discovery_caches;

pub use crate::skills::AstFinding;
pub use crate::skills::ast_scan_path;
pub use crate::skills::format_ast_report;

pub use crate::skills::Finding;
pub use crate::skills::InstallPolicyContext;
pub use crate::skills::ScanResult;
pub use crate::skills::Severity;
pub use crate::skills::ThreatCategory;
pub use crate::skills::Verdict;
pub use crate::skills::format_scan_report;
pub use crate::skills::scan_skill;
pub use crate::skills::should_allow_install;
pub use crate::skills::should_allow_install_with;
pub use crate::skills::TRUSTED_REPOS;

pub use crate::skills::BundleFilePreview;
pub use crate::skills::HubSourceInfo;
pub use crate::skills::HubSkillMeta;
pub use crate::skills::InstallGate;
pub use crate::skills::InstallOutcome;
pub use crate::skills::InstallScanPreview;
pub use crate::skills::LockEntry;
pub use crate::skills::SearchGroup;
pub use crate::skills::SearchReport;
pub use crate::skills::SkillBundle;
pub use crate::skills::Tap;
pub use crate::skills::append_audit_log;
pub use crate::skills::audit_installed_hub_skills;
pub use crate::skills::curated_source_summaries;
pub use crate::skills::format_audit_log_tail;
pub use crate::skills::format_guard_approvals_list;
pub use crate::skills::format_installed_lock;
pub use crate::skills::format_preview_text_report;
pub use crate::skills::format_taps_list;
pub use crate::skills::handle_skills_hub_slash;
pub use crate::skills::hub_slash_mutates_skills;
pub use crate::skills::inspect_identifier_scan;
pub use crate::skills::install_identifier;
pub use crate::skills::install_skill;
pub use crate::skills::is_remote_skill_identifier;
pub use crate::skills::parse_inspect_operand;
pub use crate::skills::preview_install_scan;
pub use crate::skills::preview_installed_skill;
pub use crate::skills::preview_skill_scan;
pub use crate::skills::read_lock;
pub use crate::skills::read_taps;
pub use crate::skills::record_guard_approval;
pub use crate::skills::render_search_report;
pub use crate::skills::render_sources_catalog;
pub use crate::skills::render_update_outcomes;
pub use crate::skills::revoke_guard_approval;
pub use crate::skills::search_hub;
pub use crate::skills::search_optional_skills;
pub use crate::skills::update_all_installed_skills;
pub use crate::skills::update_installed_skill;

pub use crate::skills::SyncReport;
pub use crate::skills::SyncSource;
pub use crate::skills::bundled_skills_dir;
pub use crate::skills::is_bundled_skills_opt_out;
pub use crate::skills::optional_skills_dir;
pub use crate::skills::read_bundled_manifest;
pub use crate::skills::sync_on_startup;
