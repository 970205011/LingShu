# SurrealDB 兼容性修复 Spec

## Why
SurrealDB 迁移将 SessionDb 从同步改为异步，导致 `edgecrab-tools` 和 `edgecrab-migrate` 编译失败。需要修复这些模块的兼容性，使两个分支（`refactor/surrealdb-storage` 和 `feature/vector-search`）都能编译通过。

## What Changes
- 修复 `edgecrab-tools` 中 `session_search.rs` 的异步调用（`spawn_blocking` → 直接 await）
- 修复 `edgecrab-migrate` 中 `SessionDb::open` 不存在的问题
- 确保两个分支都能 `cargo check` 通过

## Impact
- Affected code: `edgecrab-tools/src/tools/session_search.rs`, `edgecrab-migrate`
- Affected branches: `refactor/surrealdb-storage`, `feature/vector-search`

## ADDED Requirements
### Requirement: 异步 SessionDb 兼容性
所有调用 SessionDb 的模块 SHALL 使用 `.await` 而非 `spawn_blocking` 调用异步方法。

#### Scenario: edgecrab-tools 编译通过
- **WHEN** 执行 `cargo check -p edgecrab-tools`
- **THEN** 无编译错误

#### Scenario: edgecrab-migrate 编译通过
- **WHEN** 执行 `cargo check -p edgecrab-migrate`
- **THEN** 无编译错误

#### Scenario: 全工作区编译通过
- **WHEN** 执行 `cargo check`
- **THEN** 无编译错误
