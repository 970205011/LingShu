# lingshu-sdk

## 概述

`lingshu-sdk` 是**SDK 统一入口模块**，导出 `lingshu-sdk-core` 和 `lingshu-sdk-macros`，提供方便的 `prelude` 模块。

## 核心功能

### 统一导出

- **prelude** — 提供常用类型和 trait 的统一导出
- **re-export** — 重新导出 `lingshu-sdk-core` 的所有公开 API
- **macro export** — 导出 SDK 相关的宏

### SDK 宏

- **derive 宏** — 提供自定义 derive 宏
- **辅助宏** — 提供简化代码的辅助宏

## 使用场景

- 快速集成 — 通过一行导入获得完整的 SDK 功能
- 简化代码 — 使用宏简化重复代码
- 统一接口 — 使用统一的 API 进行开发