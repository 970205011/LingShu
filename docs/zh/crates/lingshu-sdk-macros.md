# lingshu-sdk-macros

## 概述

`lingshu-sdk-macros` 是**SDK 宏模块**，提供自定义宏来简化 SDK 使用。

## 核心功能

### Derive 宏

- **derive(SdkConfig)** — 自动生成 SDK 配置实现
- **derive(SdkSession)** — 自动生成会话管理实现

### 辅助宏

- **sdk_init!** — 初始化 SDK
- **sdk_agent!** — 创建 SDK Agent
- **sdk_config!** — 构建 SDK 配置

## 使用场景

- 简化代码 — 使用宏减少样板代码
- 类型安全 — 通过宏确保类型安全
- 快速开发 — 通过宏加速开发过程