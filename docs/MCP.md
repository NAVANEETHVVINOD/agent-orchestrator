# Rust MCP planning interface

The unreleased 0.4.0 development branch adds `orchestrator-mcp`, a native Rust **local
stdio** server using the official rmcp 3.9.0 SDK. PR #7 and merge-commit run 37903287143
passed Linux/Windows validation, test and optimized CLI/MCP E2E jobs; both final-gate
jobs passed ([PR run](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/runs/37902677375),
[merge-commit run](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/runs/37903287143)).
PR #8 head `5086812` merged as `e2ac715`; its PR-head and post-merge Linux/Windows checks,
optimized E2E and final-gate also passed ([PR run](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/runs/37910731823),
[merge run](https://github.com/NAVANEETHVVINOD/agent-orchestrator/actions/runs/37912634478)).
Independent review covered the bounded transport and subprocess-test correction on an earlier
revision. The 24 December 2026 dependency scan upgraded rmcp, serde_json and Tokio to versions
that include fixes for the advisories found in the stale lock. The refreshed OSV scan found no
known vulnerability advisory among 129 registry entries; chrono 0.4.45 remains flagged as
unmaintained through rmcp/schemars. The prior local stdio review does not replace a current full
source/security review. Host installation, agent dispatch and hosted HTTP authentication remain
unverified. See [dependency scan](quality/dependency-scan.json) and
[earlier transport review](quality/mcp-transport-review.md).
This is distinct from the released 0.3.0 skills package and is not an application-control server.

## Tool contract

| Tool | Required string arguments | Result |
| --- | --- | --- |
| validate_plan | plan_json | Reported graph and acceptance-record validation |
| next_wave | plan_json, runtime_json | Bounded nonconflicting task proposal |
| render_chart | plan_json | Escaped Markdown chart |
| apply_transition | plan_json, event_json | Candidate updated plan returned to caller |
| route_proposal | proposal_json | Exact decimal routing proposal or escalation |
| validate_workflow_config | workflow_json | Declarative role/skill reference and quality-gate validation |

Arguments are raw JSON **strings**, not nested record objects. This preserves exact
decimal tokens and duplicate-key detection through MCP. Unknown/missing arguments,
wrong types and invalid records are rejected. Each raw record is limited to 1 MiB
of UTF-8 bytes by the server before strict JSON parsing.
Existing [planning](PLANNING-KERNEL.md) and [routing](RUST.md) contracts still apply.

All tools are annotated read-only, non-destructive, idempotent and closed-world.
Transition means returning a candidate value: no plan is saved. Successful responses
include false execution, external-authority and evidence-verification flags. Tools
cannot inspect files, run Git, execute arbitrary code, dispatch agents, install
integrations or authenticate reviewers. Reported identities/evidence require host review.
Workflow validation checks only the syntax of profile and skill identifiers and requires
the configured quality-gate names to include the baseline gates; it does not sequence or
assign gate ownership. That lets
users reference their own capabilities. The host still discovers which profiles, skills
and MCP connections are actually available.
See the [workflow schema](../schemas/project-workflow.schema.json),
[example](../examples/project-workflow.json) and Rust [CLI](RUST.md). The JSON record
does not describe shell commands, endpoints, credentials or permission grants.

## Local transport and resource boundary

The stdio server accepts no command-line arguments or network connections. Stdout
contains protocol messages only; diagnostics do not echo project input. A bounded
cancel-safe transport replaces the SDK's unbounded newline reader. Request/response
frames, including the terminating newline, are limited to 8 MiB to accommodate JSON
escaping around bounded raw records.
Malformed/duplicate/oversized transport frames end the session without echoing input.
Invalid tool records return tool errors, allowing subsequent valid calls.

Initialization has a 15-second timeout. A partial input frame has a 15-second absolute
deadline, and output writes have a 5-second timeout. An initialized idle session may wait
for a new request. EOF ends the session. The transport allows at most four outstanding
requests and 64 notifications in any rolling 60-second window. A fifth pending request,
the 65th notification in-window, or a notification frame over 4 KiB closes the session;
a fresh process can recover. Responses are serialized only while holding the single output
permit. PR #8's four-call pipeline and rolling-window changes passed full Windows local gates,
the PR-head CI run and the merge-commit run linked above.
Earlier hosted Linux debug/release runs failed in the invalid-record MCP subprocess
journey. The tests now label each invalid probe, and CI serializes this subprocess-heavy
suite to reduce runner contention without changing assertions. The PR-head and merge-commit
runs passed the Linux/Windows checks and final gate; see the links above. Local serial
Windows debug and release suites passed on merged commit 8e2ddc1 and on the follow-up worktree.
The current lock's advisory and license results are recorded in
docs/quality/dependency-scan.json and docs/quality/dependency-license-inventory.csv. PR #8's
exact-head hosted CI and post-merge run both passed; the PR #7 results above cover the earlier
source revision only. Current Windows local checks and dependency-updated release E2E pass,
but this uncommitted candidate has no current hosted CI result.
Local process permissions still belong to the host. No HTTP/OAuth guarantees
are claimed for this stdio interface.

Build when its local gate passes:

```text
cargo build --locked --release --bin orchestrator-mcp
```

Configure a compatible host deliberately to launch the resulting absolute executable
with stdio and no arguments. No personal absolute path or credential is bundled in
the public package; no global MCP configuration is installed as a side effect.

## Acceptance and outstanding remote work

Actual SDK client-to-compiled-server E2E negotiates a compatible version, lists all
six tools and completes validate → wave → chart → work → review → correction → fresh
review → accepted. Negative tests cover malformed/duplicate/oversized records and
frames, exact-score rejection, wrong arguments/tools, stale/self-review acceptance,
EOF, timeout and stdout discipline. Plans/check claims are synthetic fixtures; these
tests do not prove an external application, reviewer or agent ran.

For PR #7, local fmt/clippy/full tests/release E2E and independent review of MCP resource bounds
and the subprocess-test correction passed before the feature push. For the follow-up worktree,
fmt, Clippy, all 59 debug tests, optimized build, release CLI/MCP E2E and package validation
also passed; independent review found no local stdio security or reliability issue. The exact PR #7 head and
post-merge runs passed hosted Linux/Windows validation, tests and optimized CLI/MCP E2E,
with both final-gate jobs successful. Those runs and the October dependency scan describe earlier
revisions. The 24 December scan and dependency fixes are documented above and in
docs/quality/dependency-scan.json. These checks do not constitute a full security certification.
Hosted HTTP/authentication and external agent dispatch remain unreviewed.

Hosted MCP is optional for this project-agnostic release. The default local stdio/CLI
path needs no service or account. Add a hosted transport only after a real user need,
identity/data boundary, budget, authentication design and production E2E are accepted.
No remote endpoint, account, deployment or directory submission exists. Publication
is held until host compatibility and release gates are complete.

Pinned SDK source: [rmcp-v3.9.0, commit 5596a8a](https://github.com/modelcontextprotocol/rust-sdk/tree/5596a8a0bba2a1ec5519cc855cdadf23e4dcecdc).
Published dependency artifacts and licenses are verified separately from repository
examples; Cargo.lock pins the resolved dependency checksums.
