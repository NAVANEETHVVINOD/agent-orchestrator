# Rust helpers

The package's local executable helpers are Rust, with pinned dependency versions and
Cargo.lock. The instruction skills require no server. Building the optional CLI needs
Rust 1.94.1 or a compatible newer stable toolchain, and Git for project-gate.
The unreleased 0.4.0 work adds orchestrator-mcp, a local stdio planning facade. Windows
debug/release tests and independent review of the bounded transport/test correction passed on
earlier revisions. PR #7 and merge-commit hosted Linux/Windows checks, optimized CLI/MCP E2E and
both final gates passed. A fresh 24 December OSV scan prompted updates to rmcp, serde_json and
Tokio. The refreshed scan found no known vulnerability advisories among 129 registry packages;
chrono 0.4.45 remains flagged as unmaintained through rmcp/schemars. The earlier transport review
does not cover this current candidate. Host install/activation and hosted HTTP authentication
remain unverified.
The follow-up was merged as `e2ac715`; PR-head run 37910731823 and merge-commit run 37912634478
passed all Linux/Windows validation, tests, optimized CLI/MCP E2E and final-gate jobs.
It is not included in the released 0.3.0 archive.
It also adds a bounded,
declarative JSON project workflow format with profile/skill reference validation; see
[workflow schema](../schemas/project-workflow.schema.json) and [example](../examples/project-workflow.json).
See [MCP.md](MCP.md) for the tool boundary.

```text
cargo build --locked --release
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --lib --tests
cargo build --locked --release --bin orchestrator-mcp
cargo test --locked --test mcp
```

Use the resulting target/release/orchestrator executable (or orchestrator.exe on
Windows). Add its directory to your own PATH if desired; the plugin does not do that.
These commands illustrate the CLI after it is available on PATH:

```text
orchestrator validate-package --root /path/to/agent-orchestrator
orchestrator project-gate --project-root /path/to/repository --snapshot
orchestrator project-gate --project-root /path/to/repository --report docs/quality/release-evidence.json --stage pre-push
orchestrator route-proposal --input /path/to/proposal.json
orchestrator validate-plan --input /path/to/plan.json
orchestrator next-wave --input /path/to/plan.json --runtime /path/to/runtime.json
orchestrator render-chart --input /path/to/plan.json
orchestrator apply-transition --input /path/to/plan.json --event /path/to/event.json
orchestrator validate-workflow --input /path/to/project-workflow.json
orchestrator validate-adapter-contract --input /path/to/adapter-contract.json
```

The [planning kernel](PLANNING-KERNEL.md) validates recorded dependencies and proposes
bounded work waves; transitions emit updated JSON to stdout, without writing files.
Validation and routing read files; project-gate also runs fixed read-only Git commands.
None installs tools, runs tests, changes source, starts a service or supplies external
action authorization. Failed validation exits with status 1 and sanitized JSON errors.
Record validation cannot prove the truth of submitted evidence. Package validation
checks structure, paths, metadata, profiles, links and privacy; official schema validation
is a separate build-time check, explicitly not claimed by the Rust helper.

Reports and route files are limited to 1 MiB; strict JSON rejects duplicate keys,
nonstandard constants, reserved internal number tags and nesting over 64 levels.
Workflow files share those byte/depth/key constraints. `validate-workflow` checks the
profile/skill reference syntax, limits and required quality-gate names; it does not
sequence stages, load host capabilities, install skills, dispatch agents or grant authority.
`validate-adapter-contract` validates the versioned host snapshot, proposal, assignment
and reported result relationships and scope. It does not discover host capabilities,
dispatch workers or verify a worker's reported checks.
The JSON Schema is an authoring aid; the Rust validator is authoritative. Use JSON for v1 so
the CLI, MCP wire format and workflow configuration share one strict parser; YAML is
not a supported input format.
Routing accepts exact plain decimal scores with at most 28 fractional digits and no
exponent notation. Unsupported precision is rejected rather than rounded. Thresholds
are project inputs, never universal calibration. Source/evidence files are bounded to
256 MiB; Git output to 20 MiB, listing to 30,000 files and each command to 20 seconds.
Non-UTF-8 paths and submodules need separate review and are rejected. Evidence lives
under docs/quality/; keep executable source/tests outside that excluded directory.
Snapshot execute-mode semantics follow the host; regenerate evidence on a different OS.

The Rust migration replaces the package's Python checker/validator scripts and tests.
It does not rewrite external applications. External researched projects such as Laya
may still have their own Python runtime; none is bundled here.
New planning and protocol implementation is authored in Rust from protocol behavior
and architecture references. No complete Python agent framework or UI/UX runtime is
ported or bundled. Product source is Apache-2.0; rmcp's published SDK artifact is
Apache-2.0 and Tokio is MIT. Dependencies keep their own licenses, and release archives
must include required third-party notices.
