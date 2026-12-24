# Agent Orchestrator

Agent Orchestrator is a project-agnostic workflow skill and deterministic Rust
planning kernel. Use it with the agents, tools and model providers your host already
supports. It adapts to the repository in front of it instead of assuming a business
domain, language, framework or fixed agent roster.

The package provides one routing skill, focused specialist skills, optional role
profiles, workflow examples, and local CLI/MCP planning tools. Domain skills are
optional leaves; the default route selects them only when the task needs them.

## Yggdrasil workflow

1. **Understand the project.** Read repository instructions, inspect relevant source,
   tests and existing work, then refresh one compact knowledge map when the project
   is substantial or likely to span sessions.
2. **Plan with the model.** Give the model the goal, acceptance evidence and
   host-verified capability snapshot. It can propose questions, tasks, dependencies,
   scopes and candidate routes; a model proposal cannot grant permission.
3. **Authorize and dispatch through the host.** The host verifies live tools and
   agents, applies user and sandbox permissions, and assigns bounded work.
4. **Use scoped workers.** Each agent receives an objective, source revision,
   permitted read/write scope and acceptance checks. Workers return artifacts,
   exact commands and results, and concrete findings.
5. **Validate and integrate.** The Rust kernel checks record shapes, dependencies,
   scope conflicts, transitions and evidence freshness. The coordinator inspects
   the real artifacts and runs the checks appropriate to the task.
6. **Close the delivery loop.** Fix findings, update canonical docs, and verify
   current-source local and hosted checks before an authorized release.

The host owns model invocation, live capability discovery, identity, permissions,
agent dispatch, persistence and external actions. The kernel does not perform those
operations or treat reported results as verified evidence. The proposed provider and
host adapter boundary is described in
[the adapter contract](docs/ADAPTER-CONTRACT.md).

## Start here

- [Install and connect a compatible host](docs/INSTALL.md)
- [Use the workflow in an existing project](docs/USER-GUIDE.md)
- [Project lifecycle and delivery pipeline](docs/PIPELINE.md)
- [Agent architecture and Yggdrasil routing](docs/AGENT-ARCHITECTURE.md)
- [Project knowledge approach](docs/PROJECT-KNOWLEDGE.md)
- [Local Rust kernel and examples](docs/PLANNING-KERNEL.md)
- [Documentation index](docs/README.md)

## Local validation

Requires Rust 1.94.1 or newer and Git. The GitHub Actions matrix runs formatting,
Clippy, package/workflow validation, library and CLI/MCP tests, optimized builds and
CLI/MCP end-to-end checks on Linux and Windows.

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --lib --tests
cargo run --locked -- validate-workflow --input examples/project-workflow.json
cargo run --locked -- validate-package --root .
```

The local `support/` folder is ignored by Git and excluded from the portable package.
It contains pinned research and historical artifacts, not runtime dependencies.

Apache-2.0. See [third-party notices](NOTICE) and [license](LICENSE).
