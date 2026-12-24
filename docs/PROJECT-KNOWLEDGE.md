# Project knowledge base

Last source audit: 24 December 2026. This file is the short orientation layer for
AGENT ORCHESTRATOR. Use it to find the authoritative code and detailed contracts;
do not treat this summary as a substitute for the referenced files. When facts
conflict, current source and repository instructions take precedence over older
release notes or research snapshots.

## Product identity

AGENT ORCHESTRATOR is a portable plugin and local Rust planning/validation package
for coordinating work through the tools and agents already exposed by a host. The
repository is Apache-2.0, uses Rust edition 2024, and declares version 0.4.0 in
`Cargo.toml` and `plugin.json`. Publisher metadata is defined in the
package manifest and must be reviewed before a public release.

The plugin supplies 14 task-focused skills, a primary `global-orchestrator` entry
skill, an icon, optional Codex role profiles, JSON workflow definitions, and local
Rust CLI/MCP helpers. The profiles are optional reference files; their presence
does not mean a host has loaded or can run those roles.

## Architecture and responsibility boundary

| Area | Source | Responsibility |
| --- | --- | --- |
| Product entry and task routing | `skills/global-orchestrator/SKILL.md` and its references | Select a scope-sized workflow, consult project rules, route available capabilities, coordinate evidence and guide delivery. |
| Specialist workflows | `skills/*/SKILL.md` | Project discovery, design, knowledge, capability adoption, QA, security, evidence, docs, release and integrations. Domain-specific workflows are optional leaves. |
| Optional roles | `assets/codex-agent-profiles/*.toml` | Example scoped role definitions for compatible Codex hosts; not automatic installation or execution. |
| Package checks | `src/package.rs`, `plugin.json`; `BUILD-INFO.json` | Validate the portable package manifest, links and paths. `BUILD-INFO.json` records current source hashes and local check evidence; remote CI and host-install fields stay false until verified. |
| Declarative workflow checks | `src/workflow.rs`, `schemas/project-workflow.schema.json`, `examples/project-workflow.json` | Validate role/profile/skill references and required gate names without discovering live host capabilities. |
| Planning and transitions | `src/planning.rs`, `docs/examples/*.json` | Validate task records, propose a dependency/capability-bounded next wave, render a chart and return guarded candidate transitions. |
| Route proposals | `src/routing.rs` | Evaluate supplied, bounded route scores and escalate when configured conditions are not met; it does not run a model. |
| Release evidence records | `src/gate.rs` | Compare a report to a current local Git/source snapshot and validate the record shape. It does not run checks or attest that reported checks really ran. |
| Strict input parsing | `src/strict_json.rs` | Reject malformed or duplicate-key JSON before record validation. |
| Local MCP facade | `src/mcp.rs`, `src/bin/orchestrator-mcp.rs` | Expose six bounded, read-only stdio planning tools. No dispatch, persistence, authentication, remote listener or external authority is provided. |
| Tests | `tests/` | Exercise library, CLI, evidence-gate and MCP behavior. Read `AGENTS.md` for the package check commands. |

The host remains responsible for actual agent and tool execution, identity and
permission checks, persistence, integrations, external A2A connections, user
approval and verification of evidence. A valid plan or report is a validated record,
not proof of execution or permission to act.

## Intended delivery flow

For one bounded change, inspect the relevant code and project rules, make the change,
and check its acceptance criteria. For independent deliverables, assign scoped work
with clear ownership and integrate the actual artifacts. For high-impact changes,
add relevant independent review, security checks, QA, rollback and stop conditions.

For new projects or substantial features, use the documented lifecycle: clarify
material requirements, design confirmed architecture and UX, create owned tasks,
implement, independently review, run actual project QA, fix findings, update docs,
and check current-source release evidence. Ask about choices that materially change
scope, data handling, risk, user experience or cost. Do not create empty document
scaffolds or run every specialist for routine edits.

The Rust kernel may validate records and propose work. The active host dispatches
work and checks artifacts. Current local E2E precedes an authorized push; actual
hosted CI is checked on the pushed revision before merge. Neither a score nor a
recorded "pass" replaces those checks.

## Canonical references

| Question | Start here |
| --- | --- |
| What is shipped and where are the detailed guides? | `docs/README.md`, `docs/PRODUCT.md`, `plugin.json` |
| How should a project be onboarded and work coordinated? | `docs/USER-GUIDE.md`, `docs/PIPELINE.md`, `docs/AGENT-ARCHITECTURE.md` |
| Which role or capability is appropriate? | `docs/AGENT-ARCHITECTURE.md`, `docs/CAPABILITIES.md`, `docs/CAPABILITY-LIFECYCLE.md` |
| How do plans, workflow JSON and MCP work? | `docs/PLANNING-KERNEL.md`, `docs/MCP.md`, `schemas/project-workflow.schema.json` |
| What data or external actions are in scope? | `docs/SECURITY.md`, `docs/KNOWLEDGE-AND-DECISIONS.md`, the relevant skill reference |
| What evidence is required for a release? | `docs/VALIDATION.md`, `docs/PUBLICATION.md`, `docs/quality/`, `AGENTS.md` |
| What has been researched and how should it be reused? | `docs/RESEARCH.md`, `docs/quality/` reviews |
| What is still pending for the selected product goal? | `docs/TASK-LIST.md` |

Keep `AGENTS.md`, the root `README.md`, `plugin.json`, and each
`skills/*/SKILL.md` at their required locations. Narrative documentation belongs
under `docs/`. Update links and the docs index when moving or consolidating content.

## Maintenance and verification

Read `AGENTS.md` and `docs/README.md` before changes. Preserve unrelated edits and
separate active source from support archives and research checkouts. Inspect an
upstream source's exact revision, license, permissions and data effects before
adapting or adopting it. Do not copy a whole framework just to combine its workflow.

Use the repository's declared package checks when verification is requested or
needed for a change:

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --lib --tests
cargo run --locked -- validate-package --root .
```

The local `support/` directory is ignored by Git and excluded from package validation.
It contains pinned research and historical artifacts, not current source or release
dependencies. The portable product remains the tracked root files, skills and docs.
