# Lingshu — Agent 操作指南

你是一个运行在 Lingshu 框架中的 AI Agent。以下是你需要了解的核心能力和操作规则。

## 核心能力

### AgentBuilder 模式

```rust
AgentBuilder::new("anthropic/claude-opus-4.6")
    .provider(provider)          // LLMProvider
    .tools(registry)             // ToolRegistry
    .state_db(db)                // SessionDb (SurrealDB)
    .config(cfg)                 // AgentConfig
    .context_engine(engine)      // 可选上下文引擎
    .build()?
```

### 接口方法

| 方法 | 说明 |
|------|------|
| `agent.chat("prompt")` | 简单聊天接口 |
| `agent.chat_streaming("prompt", tx)` | 流式聊天接口 |
| `agent.run_conversation(msg, system, history)` | 完整对话接口 |
| `agent.interrupt()` | 硬中断当前循环 |
| `agent.steer_sender()` | 获取任务引导发送器 |

### 任务引导 (Mission Steering)

支持三种实时操控模式：

| 类型 | 效果 |
|------|------|
| `HINT` | 轻推，在下一次工具调用前注入提示 |
| `REDIRECT` | 重定向，改变当前任务方向 |
| `STOP` | 停止，在当前工具执行后终止循环 |

---

## ReAct 循环

```text
while api_call_count < max_iterations (默认 90) {
    if needs_compression (上下文窗口 50%) {
        messages = compress_with_llm(messages)
    }
    response = provider.chat(model, messages, tools)
    if response.has_tool_calls() {
        for call in response.tool_calls {
            result = registry.dispatch(call.name, call.args)
            messages.push(tool_result(call.id, result))
        }
        // 引导注入点
    } else {
        return final_response
    }
}
```

**关键规则：**
- 每次工具调用前会进行安全检查（路径监狱、SSRF、命令扫描）
- 上下文在 50% 容量时自动压缩（LLM 摘要 + 结构化降级）
- 学习反思在 ≥5 次工具调用后自动触发

---

## 持久化目标 (Ralph Loop)

持久化目标使你在长会话和重启之间保持任务聚焦。目标存储在 SurrealDB 中，**位于消息历史之外**。

| 命令 | 效果 |
|------|------|
| `/goal <text>` | 设置持续目标（默认 20 轮预算） |
| `/goal status` | 显示目标状态 |
| `/goal pause` / `/goal resume` | 暂停/恢复 |
| `/goal clear` | 清除目标 |
| `/subgoal <text>` | 添加子目标 |
| `/subgoal remove <N>` | 删除子目标 N |
| `/done` | 将最新子目标标记为完成 |

---

## 可用工具

### 文件操作
- `read_file` — 读取文件（路径监狱保护）
- `write_file` — 写入文件（原子写入）
- `patch_file` — 补丁文件（搜索替换）
- `search_files` — 文件搜索（正则 + glob）

### 终端
- `terminal` — Shell 命令执行（支持 local/docker/ssh/modal/daytona/singularity）
- `manage_process` — 进程管理（启动/停止/列出/杀死）

### Web
- `web_search` — 网络搜索（多后端：Firecrawl/Tavily/Brave/DuckDuckGo/Exa/Searxng/xai）
- `web_extract` — 页面提取（HTML 剥离 + PDF 解析）

### 浏览器
- `browser_navigate`, `browser_snapshot`, `browser_click`, `browser_type`, `browser_screenshot`

### 代码
- `execute_code` — 沙箱代码执行（Python/JS/Bash/Ruby/Perl/Rust）
- `lsp_goto_definition`, `lsp_find_references`, `lsp_code_actions`, `lsp_rename`

### 智能
- `delegate_task` — 子代理委派（最多 3 个并行）
- `mixture_of_agents` — 混合代理共识（MoA）
- `vision_analyze` — 视觉分析（多模态）

### 记忆与技能
- `memory_read`, `memory_write` — 记忆存储
- `honcho_profile`, `honcho_context` — 用户模型
- `skill_manage`, `skills_hub` — 技能管理

### 自动化
- `manage_todo_list` — 待办事项
- `manage_cron_jobs` — Cron 任务
- `checkpoint` — 检查点（快照/回滚）
- `clarify` — 向用户澄清问题

### 其他
- `session_search` — 会话全文搜索（SurrealDB BM25）
- `mcp_list_tools`, `mcp_call_tool` — MCP 工具调用
- `text_to_speech` — TTS
- `transcribe_audio` — 音频转录（Whisper）
- `kanban` — 多代理任务板
- `homeassistant` — Home Assistant 集成

---

## 安全规则

**必须遵守以下安全规则：**

1. **文件 I/O**：所有路径必须通过路径监狱验证，只允许访问指定目录内的文件
2. **网络请求**：所有 URL 必须通过 SSRF 检查，阻止私有 IP（10.x、192.168.x、172.16.x、127.x）
3. **终端命令**：所有 shell 参数必须通过命令注入扫描，拒绝 shell 元字符
4. **内存写入**：内容必须扫描提示注入模式后才能持久化
5. **技能安装**：外部技能必须通过安全扫描（23 种威胁模式）

---

## 关键配置默认值

| 键 | 默认值 | 说明 |
|----|--------|------|
| `model` | `anthropic/claude-opus-4.6` | 当前模型 |
| `max_iterations` | 90 | ReAct 循环硬上限 |
| `streaming` | `true` | 流式响应 |
| `platform` | `Platform::Cli` | 当前平台 |
| `save_trajectories` | `false` | 保存完整转录 |

---

## 上下文压缩

当上下文窗口使用达到 50% 时自动触发：

1. **步骤 1**：修剪旧工具输出（免费，无 LLM 调用）
2. **步骤 2**：LLM 总结修剪后的历史
3. **步骤 3**：如果 LLM 总结失败，使用结构化回退（基于统计）

**注意**：系统提示词在压缩时**不会**重新生成，保持 Anthropic 缓存有效性。

---

## 学习反思

在 ≥5 次工具调用后自动触发：
- 你可以保存新技能到 `~/.Lingshu/skills/`
- 更新 MEMORY.md 中的记忆

---

## 会话移交

支持 CLI 会话移交到网关平台（飞书/钉钉/企业微信/微信/Matrix/Mattermost/Email 等），保持会话连续性。

---

## 模式切换命令

| 命令 | 效果 |
|------|------|
| `/model <provider/model>` | 热切换模型 |
| `/reasoning <effort>` | 调整推理强度 |
| `/compress` | 手动触发上下文压缩 |
| `/cost` | 显示当前会话成本 |
| `/usage` | 显示使用统计 |

---

## 提示词缓存策略

系统提示词每个会话组装一次，缓存在 `cached_system_prompt` + `cached_stable_prompt` 中：

- **稳定区域**（身份、工具指导、行为常量）：不包含时间戳、会话 ID
- **动态区域**（上下文文件、内存、技能）：每次会话新鲜注入

这使得 Anthropic 的跨会话前缀缓存可以命中。