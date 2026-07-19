//! Internal `#[cfg(test)]` modules migrated from `tests/` directory.
//!
//! These tests previously depended on the public `ids::test_support` IDS module,
//! which violated the IDS decoupling principle. They have been moved here so they
//! can reference internal module paths directly (`crate::tools::...`) instead of
//! going through a public test-support facade.

#![cfg(test)]

mod common;

mod web_search_e2e;
mod web_search_e2e_edge;
mod web_search_e2e_config;
mod web_search_e2e_setup;
mod web_search_e2e_setup_web;
mod web_search_e2e_runtime;
mod web_search_e2e_chain;
mod web_search_e2e_doctor;
mod web_search_e2e_wizard;
mod web_search_ddgs_e2e;
mod web_search_ddgs_edge_e2e;
mod web_search_ddgs_selection_e2e;
mod web_search_ddgs_python_parity_e2e;
mod web_extract_backend_e2e;
mod web_extract_config_e2e;
mod web_extract_policy_e2e;
mod web_extract_registry_e2e;
mod web_setup_e2e_coherence;
mod terminal_backends;
