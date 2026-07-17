# lingshu-cron

## Overview

`lingshu-cron` is the **scheduled task scheduling module**, supporting cron expression parsing and scheduled task management.

## Core Features

### Cron Expression Parsing

- **Standard Cron Format Support** — 5-field and 6-field formats
- **Predefined Expressions** — Supports `@daily`, `@hourly`, `@weekly`, etc.
- **Expression Validation** — Validates cron expression validity

### Task Storage

- **Atomic Write** — Ensures task configuration consistency
- **File Lock** — Prevents concurrent write conflicts
- **Persistence** — Task configuration persisted to filesystem

### Task Scheduling

- **Timed Trigger** — Triggers tasks according to cron expressions
- **Task Delivery** — Delivers tasks to executors
- **Safety Scan** — Performs safety checks on task prompts

## Usage Scenarios

- Timed Reminders — Send reminders daily/weekly
- Timed Reports — Generate periodic reports
- Timed Backups — Backup data periodically