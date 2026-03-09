# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**dfh** (Device Farm Helper) is a Rust CLI tool that simplifies interaction with AWS Device Farm — uploading apps, running tests on real devices, monitoring runs, and downloading artifacts.

## Build & Development Commands

```bash
cargo build                    # Build debug
cargo build --release          # Build release
cargo test                     # Run all tests
cargo test <test_name>         # Run a single test
cargo clippy -- -W clippy::pedantic  # Lint (warnings = errors in CI)
cargo fmt                      # Format code
cargo audit                    # Check dependencies for vulnerabilities
```

## Architecture

Single-crate CLI with subcommand modules. Each command file defines its own clap Args and an async `execute()` function dispatched from main.

```
src/
├── main.rs           # Entry point: parse args, load config, dispatch
├── cli.rs            # Top-level clap Parser + Subcommand enum
├── config.rs         # Config struct, TOML load/save (~/.config/dfh/config.toml)
├── client.rs         # AWS Device Farm client initialization wrapper
├── output.rs         # Table formatting, JSON output helpers
├── error.rs          # Error type definitions (thiserror enums)
└── commands/
    ├── run.rs        # dfh run (full test execution flow)
    ├── runs.rs       # dfh runs list/get/watch
    ├── projects.rs   # dfh projects list/create/set-default
    ├── devices.rs    # dfh devices list
    ├── device_pools.rs # dfh device-pools list/create/delete
    ├── uploads.rs    # dfh uploads create/list
    ├── artifacts.rs  # dfh artifacts list/download
    └── config_cmd.rs # dfh config set/get
```

## Key Dependencies

- `clap` (derive) for CLI parsing with nested subcommands
- `aws-sdk-devicefarm` + `aws-config` for AWS interaction
- `tokio` (full) as async runtime (required by AWS SDK)
- `indicatif` for progress bars, `comfy-table` for table output
- `anyhow` for application-level error propagation, `thiserror` for structured error enums
- `mockall` + `aws-smithy-mocks` for testing

## Development Rules

- **Language**: Documentation and specs in Spanish. Code, comments, and commit messages in English.
- **TDD is mandatory**: Red → Green → Refactor for all logic. Exception: declarative boilerplate (clap structs, mod.rs re-exports, main.rs).
- **YAGNI takes precedence** over all other principles. Don't introduce abstractions (traits, DI) until there's a concrete need (testability, second consumer).
- **No `unwrap()`/`expect()`** in production code unless the invariant is proven.
- **Streaming I/O**: Never load entire files into memory for uploads/downloads.
- **Path sanitization**: Validate artifact names from AWS API to prevent path traversal.
- **Config file permissions**: Create `~/.config/dfh/config.toml` with mode `0600`.
- **Commits**: Conventional Commits format (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).

## Speckit Workflow

Feature specs and plans live in `specs/<number>-<name>/`. The project uses speckit commands:
- `/speckit.specify` → create spec
- `/speckit.plan` → generate implementation plan
- `/speckit.tasks` → generate task list
- `/speckit.implement` → execute tasks

Constitution (project principles) at `.specify/memory/constitution.md`.

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
