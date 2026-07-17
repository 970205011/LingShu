# lingshu-sdk

## Overview

`lingshu-sdk` is the **unified SDK entry module**, exporting `lingshu-sdk-core` and `lingshu-sdk-macros`, providing a convenient `prelude` module.

## Core Features

### Unified Export

- **prelude** — Provides unified export of commonly used types and traits
- **re-export** — Re-exports all public APIs from `lingshu-sdk-core`
- **macro export** — Exports SDK-related macros

### SDK Macros

- **derive macros** — Provides custom derive macros
- **helper macros** — Provides helper macros to simplify code

## Usage Scenarios

- Quick Integration — Get complete SDK functionality with one import
- Code Simplification — Use macros to reduce boilerplate code
- Unified Interface — Develop with a unified API