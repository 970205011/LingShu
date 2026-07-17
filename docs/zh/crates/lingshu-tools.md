# lingshu-tools

## 概述

`lingshu-tools` 是**工具实现层**，包含 50+ 内置工具，覆盖文件操作、终端、Web、代码、AI 等多个领域。

**与 Plugins 的区别**：
- **Tools** 是**内置工具**，编译进二进制，提供基础能力（如文件读写、命令执行）
- **Plugins** 是**第三方扩展**，动态加载，提供可选功能（如特定行业的专业能力）
- Tools 是**函数级别的操作**，Plugins 是**模块级别的扩展**

## 工具分类

### 文件操作

- `file_read` — 读取文件内容
- `file_write` — 写入文件
- `file_patch` — 补丁修改文件
- `file_search` — 搜索文件内容
- `file_delete` — 删除文件
- `directory_list` — 列出目录内容

### 终端

- `terminal` — 执行终端命令
- `process` — 管理进程

### Web

- `web_search` — 网页搜索
- `browser` — 浏览器操作
- `http_request` — HTTP 请求

### 代码

- `execute_code` — 执行代码
- `lsp_definition` — 跳转到定义
- `lsp_references` — 查找引用
- `lsp_diagnostics` — 获取诊断信息
- `computer_use` — 计算机使用

### AI

- `delegate_task` — 委派任务给其他 Agent
- `mixture_of_agents` — 多 Agent 协作
- `vision` — 视觉理解
- `tts` — 文本转语音

### 管理

- `memory` — 记忆管理
- `skills` — 技能管理
- `todo` — 待办事项
- `kanban` — 看板管理
- `checkpoint` — 检查点

## 工具注册

所有工具通过 `ToolRegistry` 注册，支持动态加载和卸载。工具定义包含名称、描述、参数 schema 等信息。