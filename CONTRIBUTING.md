# Contributing

Thanks for helping improve AGENT ORCHESTRATOR. Contributions should keep the
workflow project-agnostic, respect each host's permissions, and distinguish plan
validation from real model/agent execution.

## Before opening a change

- Check the issue tracker and open pull requests for overlap.
- Read [repository guidance](AGENTS.md), [architecture](docs/AGENT-ARCHITECTURE.md),
  [security boundaries](docs/SECURITY.md), and the relevant skill or Rust module.
- Keep changes scoped and preserve unrelated work. Do not add user credentials,
  personal data, local machine paths, hidden telemetry or an unrequested service.
- For upstream material, record the exact source revision, license and adapted idea.
  Do not copy skill catalogs or installers into this package without a license and
  security review.

## Validate changes

Use Rust 1.94.1 or newer and run the package checks described in `AGENTS.md`:

```text
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --lib --tests
cargo run --locked -- validate-workflow --input examples/project-workflow.json
cargo run --locked -- validate-package --root .
```

For changes that affect the CLI, MCP, package archive or host behavior, add the
relevant end-to-end checks and state exactly which hosts and versions were tested.
Do not report a model/agent dispatch test unless a real host performed it.

## Pull requests

Explain the user-facing change, implementation boundary, validation commands and
results, known limitations, and any security or compatibility impact. Link related
issues and keep documentation consistent with implemented behavior.
