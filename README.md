# AGENT ORCHESTRATOR

**A general-purpose AI agent orchestration workflow for software, research, operations, and creative projects.** Use it with Codex, Claude Code, Google Antigravity, or T3 Code to understand a project, plan work, route tasks to available specialist skills and agents, coordinate safe parallel work, and verify results with evidence-based quality gates.

[![CI](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/workflows/package-ci.yml/badge.svg)](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/workflows/package-ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Preview release](https://img.shields.io/github/v/release/NAVANEETHVVINOD/agent-orchestrator?include_prereleases&label=preview)](https://github.com/NAVANEETHVVINOD/agent-orchestrator/releases/tag/v0.4.0-preview.1)

<p align="center"><img src="assets/icon.svg" alt="Pixel-art Yggdrasil tree representing routed specialist agents" width="128" height="128"></p>

AGENT ORCHESTRATOR is an open-source, project-agnostic agent workflow package with a deterministic Rust planning kernel. It helps an AI assistant understand a project, break any goal into scoped tasks, select relevant skills and host-provided agents, run independent tasks in bounded waves, and converge through review and fit-for-purpose quality checks. Software engineering is a supported use case, not the product boundary: the same workflow can support research, documentation, planning, analysis, design, and other multi-step work.

The project works across domains and technology stacks. It does not assume a fixed agent roster or replace the capabilities and permission system of the host. The workflow adapts its checks to the task; security, code tests, and release gates apply when relevant, while non-software work uses appropriate review and evidence checks.

## What it does

- **Understand first:** inspect repository instructions, source, tests and existing decisions; keep a concise, evidence-linked project knowledge map when useful.
- **Route by task:** select focused workflows for discovery, architecture, UX, implementation, security, QA, documentation and release.
- **Plan parallel work:** validate task dependencies and propose bounded waves for independent work; avoid overlapping read/write scopes.
- **Gate the result:** require inspected artifacts, current-source checks, independent review and correction of findings before delivery.
- **Validate locally:** use Rust CLI/MCP tools to check workflow records, task plans, route proposals and evidence-record shapes.
- **Preserve user control:** the host owns live agent discovery, permission checks, dispatch, persistence and external actions.

## Why use an agent orchestrator?

AI assistants can do more than answer one prompt, but multi-step work needs coordination: clarify the outcome, keep tasks small, respect dependencies, avoid conflicting edits, inspect what agents actually produced, and verify the final result. This repository provides a reusable workflow and planning kernel for those steps. It supports single-agent work when parallel agents are unavailable and bounded multi-agent work when the host exposes suitable agents and permissions.

It is not an autonomous business platform, hosted agent service, or universal agent runtime. The host remains responsible for model access, live tools, identity, permissions, and dispatch. The Rust tools validate plans and records; they do not claim that proposed work ran.

## How the Yggdrasil workflow works

```mermaid
flowchart LR
  A[Understand repository] --> B[Clarify goal and acceptance]
  B --> C[Plan tasks and specialist routes]
  C --> D{Dependencies and scopes clear?}
  D -->|Yes| E[Host dispatches bounded work]
  D -->|No| B
  E --> F[Integrate actual artifacts]
  F --> G[Independent review, security and QA]
  G --> H{Current-source gates pass?}
  H -->|No| E
  H -->|Yes| I[Document and deliver]
```

The Rust kernel validates and proposes plans. It does **not** call a model, discover live agents, dispatch workers, install plugins, authenticate a user, or prove a reported check ran. Those actions require real host capabilities and authorization. If a host has no parallel-agent feature, use its supported sequential workflow and state the limitation.

## Quick start

1. Read [installation and host setup](docs/INSTALL.md).
2. Invoke the `global-orchestrator` skill in your coding-agent host.
3. Ask it to inspect the repository and produce a scoped plan before implementation.
4. Let the host assign only independent tasks to available agents; keep conflicting edits serialized.
5. Inspect worker changes and run the acceptance checks on the integrated source.

Example prompt:

> Inspect this repository and its existing instructions. Identify the user outcome and acceptance checks, propose a dependency-aware plan, and route independent tasks to available specialists. Confirm agent availability and permissions first. Review actual changes, run the relevant checks, fix findings, and report any host capability that is unavailable.

For manual package validation, install Rust 1.94.1 or newer and Git:

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --lib --tests
cargo run --locked -- validate-workflow --input examples/project-workflow.json
cargo run --locked -- validate-adapter-contract --input examples/adapter-contract.json
cargo run --locked -- validate-package --root .
```

See [the lifecycle](docs/PIPELINE.md), [agent architecture](docs/AGENT-ARCHITECTURE.md), [the user guide](docs/USER-GUIDE.md), and [validation evidence](docs/VALIDATION.md).

## Host compatibility

| Host | Package approach | Status |
| --- | --- | --- |
| Codex | Portable skills, local CLI/MCP, optional Codex role profiles | Package checks run in Linux and Windows CI; fresh host installation and representative workflow still need release evidence |
| Claude Code | Shared skill content with host-native setup | Real installation and workflow not yet validated |
| Google Antigravity | Shared skill content with host-specific discovery/MCP setup | Real installation and workflow not yet validated |
| T3 Code | Shared skills and local MCP planning tools | No distributable host adapter or real host workflow evidence yet |

The first public build is an experimental [v0.4.0 Preview 1](https://github.com/NAVANEETHVVINOD/agent-orchestrator/releases/tag/v0.4.0-preview.1). Host workflow validation is incomplete; those hosts are **unverified**, and community testing is welcome. Please report the exact host/version, installation steps, observed workflow, and limitations in [GitHub Issues](https://github.com/NAVANEETHVVINOD/agent-orchestrator/issues). This preview makes no production-readiness claim.

See [host capabilities and limits](docs/CAPABILITIES.md) and the [cross-host release plan](docs/RELEASE-READINESS.md). File-format compatibility alone is not proof of end-to-end support.

## Workflow references

The workflow incorporates selected patterns reviewed from [gstack](https://github.com/garrytan/gstack), [pstack](https://github.com/cursor/plugins/tree/main/pstack), [Matt Pocock's skills](https://github.com/mattpocock/skills), and [Karpathy's LLM Wiki](https://gist.github.com/karpathy/442a6bf555914893e9891c11519de94f): evidence-backed review and browser QA, focused task routing, domain-language clarification with separate spec and standards review, and linked project knowledge. These are implemented as native instructions in existing skills, not copied runtimes. Their installers, scripts, catalogs and host-specific assumptions are not bundled. See [source snapshots and attribution](docs/RESEARCH.md).

## Project status and roadmap

Implemented today: the portable `global-orchestrator` router and specialist skills; a Rust planning kernel and local stdio MCP server; bounded dependency-aware planning and routing proposals; declarative role/workflow validation; a versioned host-adapter contract with schema, example, and CLI validator; package validation; Linux/Windows CI; and release/privacy/security documentation.

Still in progress: prove fresh installation and representative workflows in each claimed host; implement host-specific adapters only where evidence shows they are needed; complete final-candidate security, privacy, dependency, and artifact checks; and prepare release notes and distribution artifacts. Claude Code is not available in the current user environment, and separate Codex app and Antigravity GUI workflows have not yet been verified. See [release readiness](docs/RELEASE-READINESS.md), [the task ledger](docs/TASK-LIST.md), and the [open GitHub roadmap issues](https://github.com/NAVANEETHVVINOD/agent-orchestrator/issues).

## Contributing and license

Read [contributor guidance](CONTRIBUTING.md) before proposing changes. See [security reporting and release expectations](docs/SECURITY.md) for vulnerability handling. Licensed under [Apache-2.0](LICENSE); see [NOTICE](NOTICE) for attribution.
