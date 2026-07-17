# Lingshu Documentation

Welcome to the Lingshu documentation.

- [中文文档](./zh/README.md)
- [English Documentation](./en/README.md)

Lingshu (灵枢) is a Rust-native AI agent: a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

## Documentation Structure

```
docs/
├── INDEX.md                    # Main entry point
├── zh/                         # Chinese documentation
│   ├── README.md               # Chinese README
│   ├── INDEX.md               # Chinese index
│   ├── 项目概述.md             # Complete architecture overview
│   └── crates/                 # Crate documentation
│       ├── lingshu-types.md
│       ├── lingshu-core.md
│       └── ... (other crates)
└── en/                         # English documentation
    ├── README.md               # English README
    ├── INDEX.md               # English index
    ├── project-overview.md     # Complete architecture overview
    └── crates/                 # Crate documentation
        ├── lingshu-types.md
        ├── lingshu-core.md
        └── ... (other crates)
```

All code in this repository is released under the GNU Affero General Public License v3.0 (AGPLv3) or later, except for the original EdgeCrab code, which remains under Apache-2.0.