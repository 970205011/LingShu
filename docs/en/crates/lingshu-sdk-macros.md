# lingshu-sdk-macros

## Overview

`lingshu-sdk-macros` is the **SDK macro module**, providing custom macros to simplify SDK usage.

## Core Features

### Derive Macros

- **derive(SdkConfig)** — Automatically generates SDK configuration implementation
- **derive(SdkSession)** — Automatically generates session management implementation

### Helper Macros

- **sdk_init!** — Initialize SDK
- **sdk_agent!** — Create SDK Agent
- **sdk_config!** — Build SDK configuration

## Usage Scenarios

- Code Simplification — Use macros to reduce boilerplate code
- Type Safety — Ensure type safety through macros
- Rapid Development — Accelerate development process through macros