# Tasks
- [ ] Task 1: 修复 edgecrab-tools/session_search.rs 异步调用
  - [ ] 将 `spawn_blocking(move || db.list_sessions(limit))` 改为 `db.list_sessions(limit).await`
  - [ ] 将 `spawn_blocking(move || db.search(&query_str, limit))` 改为 `db.search(&query_str, limit).await`
  - [ ] 验证 `cargo check -p edgecrab-tools` 通过
- [ ] Task 2: 修复 edgecrab-migrate 兼容性问题
  - [ ] 检查 `SessionDb::open` 调用，替换为 `SessionDb::connect_local`
  - [ ] 验证 `cargo check -p edgecrab-migrate` 通过
- [ ] Task 3: 在 refactor/surrealdb-storage 分支提交修复
- [ ] Task 4: 切到 feature/vector-search 分支应用同样修复
- [ ] Task 5: 全工作区编译验证 `cargo check`

# Task Dependencies
- [Task 2] depends on [Task 1]
- [Task 3] depends on [Task 1, Task 2]
- [Task 4] depends on [Task 3]
- [Task 5] depends on [Task 4]
