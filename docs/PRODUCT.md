# Product direction and confirmed milestone

AGENT ORCHESTRATOR is a portable plugin for people who already have agents, skills,
plugins or MCP tools. It guides the active host through requirements, decomposition,
owned work, independent inspection, security, actual QA, corrections and release.
The project uses Apache-2.0 and a local Rust core. Publisher and copyright metadata
must remain accurate and comply with the license; see the privacy review in the
[release readiness plan](RELEASE-READINESS.md).

The confirmed product outcome is coordinated project work with truthful progress and
evidence, adapting to the user's actual project and capabilities. Installing a plugin
cannot grant local process access, connect external services or create independent
agents where the host exposes none. Host-native controls remain the execution layer.

## Current and next layers

```mermaid
flowchart TD
  User[User outcome and project scope] --> Host[Current host coordinator]
  Host --> Skills[Relevant installed skills and plugins]
  Host --> Kernel[Local Rust planning and validation kernel]
  Kernel --> Graph[Dependencies, readiness, bounded waves and charts]
  Host --> Workers[Actual native agents and authorized tools]
  Workers --> Evidence[Actual artifacts, reviews and QA results]
  Evidence --> Host
  Host --> Kernel
  Host --> Gates[Current local E2E, hosted CI and release authority]
  Host -. selected integration .-> Adapters[Reviewed application CLI or MCP adapters]
```

The local kernel validates recorded task graphs and transitions; it proposes a wave
without dispatching it. Inputs declare live capacity, callable capabilities, dependencies,
ownership and evidence. The host authenticates and inspects these facts independently.
Distinct reviewer strings alone do not establish independent identity or review.
No provider account, model, server, listener or telemetry is necessary for this layer.

Acceptance: a real CLI consumer can validate a plan, select a bounded nonconflicting
wave, render a safe chart and cycle through work/review/fix/acceptance. Invalid graphs,
stale revisions, malformed records, failed/skipped required checks, unresolved decisions,
ownership conflicts and stale downstream acceptance are rejected or held. The core
does not execute returned IDs or translate an acceptance label into external authority.

The release goal is a portable, project-agnostic package usable across Codex, Claude
Code, Google Antigravity and T3 Code. Shared skills and host-neutral JSON form the
portable layer. Each host adapter documents only the integration points that host
actually supports. The local Rust stdio MCP facade and CLI are implemented; live model
calls, agent discovery/dispatch, durable state, remote hosting, RAG services and an
external A2A connection are not. Publication is held until the host compatibility and
release-security evidence in the [release plan](RELEASE-READINESS.md) is complete.
See [agent architecture](AGENT-ARCHITECTURE.md), [MCP scope](MCP.md) and the
[live goal-linked ledger](TASK-LIST.md).

## Open-source reuse

Reuse available host-native agents and the skill format. The bounded graph uses Rust
standard collections and an iterative dependency pass; adding a second agent framework
would duplicate the host and introduce new permissions. [petgraph 0.8.3](https://docs.rs/petgraph/0.8.3/petgraph/algo/fn.toposort.html)
is an optional future graph-library candidate (release commit
162903562ce5b00cdba390a0d9c1bb80f1c75bf5, MIT OR Apache-2.0).
The [official Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk)
is pinned to rmcp 3.9.0 for the selected stateless stdio facade; registry artifact
provenance and license are checked separately from repository examples. Its Windows
debug/release subprocess consumer tests and independent review pass; hosted cross-platform
CI is still pending. Application adapters stay project-scoped and use a host-supported
API or MCP when one is available; this package does not bundle app-specific runtime
connections. Use open-source designs as references and author our own Rust code; do not
port complete frameworks or copy data merely to change the license.

## Delivery contract

CI validates both Windows and Linux, executes real CLI E2E in the optimized build and
requires all validation, test and E2E jobs to succeed through final-gate. Human review
and current branch protection remain separate. Automatic merge can wait for all actual
required checks/reviews; it must not bypass them. A working plugin package is distinct
from OpenAI directory approval or a hosted business/agent platform.
