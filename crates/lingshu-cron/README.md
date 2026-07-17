# lingshu-cron

## 模块职责

**定时任务调度模块** - 提供统一的 cron 调度能力，支持 CLI 和 LLM 工具调用。

### 核心功能

- 调度解析：一次性延迟、间隔、cron 表达式、ISO 时间戳
- 任务存储：原子写入、文件锁、输出持久化
- 提示安全扫描：注入/数据泄露/隐形 Unicode 检测
- 重复计数：支持指定运行次数或无限运行
- 投递目标：local/origin/platform/explicit

## 接口定义 (IDS)

所有对外接口通过 `ids/` 目录定义，消费者应仅使用这些接口：

```rust
use lingshu_cron::ids::*;

// 调度
pub struct Schedule;
pub fn parse_schedule(s: &str) -> Result<Schedule>;
pub fn compute_next_run(schedule: &Schedule, now: DateTime<Utc>) -> DateTime<Utc>;

// 任务存储
pub struct CronJob;
pub struct CronStore;
pub struct CronJobBuilder;
pub enum Deliver { Local, Origin, Platform(String), Explicit(String, String) }
pub enum JobState { Scheduled, Running, Paused, Completed, Failed }

// 扫描
pub fn scan_cron_prompt(prompt: &str) -> Result<()>;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-cli | `ids::CronStore`, `ids::Deliver` | cron 命令管理 |
| lingshu-tools | `ids::CronStore`, `ids::create_job` | LLM 工具调用 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-security | `ids::scan::*` | 安全扫描 |
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 调度解析正确率 | ≥99% | 测试各种调度格式 |
| 任务存储成功率 | ≥99.9% | 创建和读取任务 |
| 并发写入安全性 | 100% | 多线程写入测试 |
| 扫描覆盖率 | ≥95% | 测试注入模式 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |

## 目录结构

```
lingshu-cron/
├── src/
│   ├── ids/              # 公共接口定义 (IDS)
│   │   ├── schedule.rs   # 调度解析契约
│   │   ├── store.rs      # 任务存储契约
│   │   └── scan.rs       # 安全扫描契约
│   ├── app/              # 内部实现
│   │   ├── schedule.rs
│   │   ├── store.rs
│   │   ├── scan.rs
│   │   └── time.rs
│   └── lib.rs            # 极简入口
├── tests/                # 验收测试
└── README.md             # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-security 进行安全扫描
- 任务存储格式统一，CLI 和工具共享语义
