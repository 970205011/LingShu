# lingshu-lsp

## 模块职责

**LSP 客户端集成** - 提供异步语言服务器协议客户端，使 Lingshu 在运行时能够向 `rust-analyzer`、`typescript-language-server`、`pyright` 等语言服务器查询代码定义、引用、诊断和悬停信息，从而在不打开编辑器的情况下获得 IDE 级代码理解能力。

### 核心功能

- `LspClient`：基于 stdio 传输的异步 LSP 客户端（使用 `async-lsp`）
- `LspSession`：管理每个文件的 `textDocument/didOpen` 生命周期
- `LspQuery`：高层辅助方法：
  - `goto_definition`
  - `find_references`
  - `hover`
  - `diagnostics`
- `LanguageId`：将文件扩展名映射为 LSP 语言标识符

## 接口定义 (IDS)

所有对外接口通过 `src/` 顶层模块暴露：

```rust
use lingshu_lsp::*;

// LSP 客户端
pub struct LspClient;
impl LspClient {
    pub async fn start(command: &str, workspace_root: &Path) -> Result<Self>;
    pub async fn shutdown(self) -> Result<()>;
}

// 查询辅助
pub struct LspQuery;
impl LspQuery {
    pub async fn goto_definition(client: &LspClient, path: &str, line: u32, col: u32) -> Result<Vec<Location>>;
    pub async fn find_references(client: &LspClient, path: &str, line: u32, col: u32) -> Result<Vec<Location>>;
    pub async fn hover(client: &LspClient, path: &str, line: u32, col: u32) -> Result<Option<String>>;
    pub async fn diagnostics(client: &LspClient, path: &str) -> Result<Vec<Diagnostic>>;
}

// 语言标识符
pub enum LanguageId;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `LspClient` / `LspQuery` | 在智能体推理中查询代码信息 |
| lingshu-tools | `LspClient` / `LspQuery` | 代码相关工具内部调用 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 外部 LSP 服务器 | LSP JSON-RPC over stdio | rust-analyzer、ts-server、pyright 等 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 支持的语言服务器数量 | ≥4 | Rust、TypeScript/JS、Python、Go |
| 定义/引用查询成功率 | ≥99% | 针对多语言示例项目测试 |
| 诊断拉取成功率 | ≥99% | 打开文件后检查诊断 |
| 客户端生命周期管理正确率 | 100% | start / shutdown 测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-lsp/
├── src/
│   ├── lib.rs              # 公共入口
│   ├── client.rs           # LspClient 实现
│   ├── session.rs          # LspSession 生命周期管理
│   ├── query.rs            # LspQuery 高层辅助
│   ├── language_id.rs      # 扩展名到语言 ID 映射
│   └── types.rs            # 内部类型
├── tests/                  # 验收测试
└── README.md               # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 `async-lsp` 实现 LSP 传输，不自行处理 JSON-RPC 细节
- 依赖外部语言服务器二进制文件位于 `$PATH` 或传入绝对路径
- 通过 lingshu-types 共享位置、诊断等基础类型

## 支持的语言服务器

| 语言 | 服务器 |
|------|--------|
| Rust | `rust-analyzer` |
| TypeScript / JavaScript | `typescript-language-server` |
| Python | `pyright`、`pylsp` |
| Go | `gopls` |
