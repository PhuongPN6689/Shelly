<!--
Sync Impact Report
- Version change: 0.0.0 → 1.0.0
- List of modified principles:
  - [PRINCIPLE_1_NAME] → I. Quality-Centric Development
  - [PRINCIPLE_2_NAME] → II. Rigorous Testing Lifecycle
  - [PRINCIPLE_3_NAME] → III. UX Consistency & Fluidity
  - [PRINCIPLE_4_NAME] → IV. Performance Obsession
  - [PRINCIPLE_5_NAME] → V. Security by Default (NON-NEGOTIABLE)
- Added sections: Performance & Scalability Standards, Development Workflow & Quality Gates
- Removed sections: None
- Templates requiring updates: 
  - ✅ specs/001-ssh-client-essentials/plan.md (aligned with quality gates)
  - ✅ specs/001-ssh-client-essentials/tasks.md (aligned with testing discipline)
- Follow-up TODOs: None
-->

# Shelly Constitution

## Core Principles

### I. Quality-Centric Development
The codebase MUST maintain the highest standards of quality. Rust core logic must pass all `clippy` lints with zero warnings. Desktop frontend MUST use strict TypeScript mode. All public APIs and shared contracts MUST be documented and versioned.

### II. Rigorous Testing Lifecycle
No feature is considered complete without automated verification.
- **Core**: 100% coverage for cryptographic and synchronization logic using `cargo test`.
- **Desktop**: Components MUST have unit tests via `Vitest`.
- **Mobile**: Flutter widgets MUST be verified with `flutter test`.
- **Integration**: Critical paths (SSH connection, SFTP transfer, Sync) MUST have automated integration tests.

### III. UX Consistency & Fluidity
Shelly MUST provide a unified and premium experience across all platforms.
- Common design tokens MUST be shared between React (Desktop) and Flutter (Mobile).
- Animations must be smooth (60fps target).
- Interaction patterns (e.g., terminal split layouts) must behave identically on Windows, Mac, and Linux.

### IV. Performance Obsession
Performance is a feature, not an afterthought.
- **Startup**: Application must reach the host list in under 200ms.
- **Latency**: Command broadcasting across 16 windows must occur with <100ms lag.
- **Resource**: The terminal emulator MUST utilize hardware acceleration (Canvas/WebGL) to minimize CPU overhead.

### V. Security by Default (NON-NEGOTIABLE)
User trust is paramount. 
- All sensitive data (passwords, keys, scripts) MUST be encrypted with AES-256-GCM before storage or synchronization.
- Master keys MUST NEVER be stored in plain text or synced.
- Integrations with external vaults (Bitwarden, 1Password) must use secure, ephemeral memory handling.

## Performance & Scalability Standards

### Target Benchmarks
- Maximum 10% CPU usage during 16-stream split-view idle.
- SFTP transfers must sustain 90% of available network bandwidth.
- Local SQLite database must handle up to 10,000 host entries without UI degradation.

## Development Workflow & Quality Gates

### Review Procedure
- All Pull Requests require at least one peer review.
- CI must pass all linting and testing suites before merge.
- Complexity increases (e.g., new dependencies) must be explicitly justified in the implementation plan.

## Governance
This Constitution is the supreme authority for the Shelly project. All architectural decisions, task breakdowns, and code implementations must align with these principles.

### Amendment Procedure
Amendments to this constitution require:
1. A formal proposal in a new feature branch.
2. Impact analysis on existing specs and plans.
3. Approval from project lead.
4. A semantic version bump.

**Version**: 1.0.0 | **Ratified**: 2026-03-24 | **Last Amended**: 2026-03-24
