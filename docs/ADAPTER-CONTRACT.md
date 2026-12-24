# Host adapter contract

Version 1 defines the JSON boundary between a model proposal, a native agent host,
the Rust planning kernel and worker evidence. It is provider-neutral and does not
prescribe SDKs, install plugins, invoke models, persist plans or dispatch workers.
The machine-readable contract is [host-adapter-contract.schema.json](../schemas/host-adapter-contract.schema.json);
the synthetic conformance bundle is [adapter-contract.json](../examples/adapter-contract.json).
Validate the bundled example with:

```text
cargo run --locked -- validate-adapter-contract --input examples/adapter-contract.json
```

The package validator checks the schema dialect and validates the bundled conformance
example with the Rust contract checks. The CLI is a contract-specific validator, not a
general JSON Schema engine. A passing record check proves only that the record is
internally consistent. It cannot prove a capability exists, a permission was granted,
a snapshot is current at dispatch time, a worker ran, an artifact is safe, or a check
passed.

## Yggdrasil ownership

| Branch | Owns | Must not claim |
| --- | --- | --- |
| Project context | Repository instructions, source-grounded knowledge, decisions, task evidence and uncertainty | That an old summary overrides current source or user decisions |
| Model proposal | Questions, requirements, dependencies, task scopes and candidate capability IDs | That a capability is available, permission is granted, execution occurred or evidence passed |
| Host adapter | Live discovery, authenticated identity, capability freshness, user grants, sandbox scope, dispatch, persistence and external actions | That model output supplies authorization or that worker-reported checks are verified |
| Worker agent | Assigned task, authorized tools, source revision, artifacts, reported commands/checks, findings and uncertainty | Work outside the assignment, authority, release decisions or unverifiable pass claims |
| Rust kernel | Strict record parsing, record relationships, dependency/plan validation, path-scope checks, bounded wave proposals, route scoring and guarded state transitions | Model inference, host discovery, dispatch, persistence, credentials or evidence truth |
| Coordinator, reviewers and CI | Inspect actual artifacts, verify identity/source freshness, run QA, review security and decide acceptance | Treating a score, local record or stale green badge as current proof |

## Version 1 record flow

The conformance bundle contains four records:

1. **Host snapshot:** host and adapter IDs, opaque authenticated session identity,
   source revision, filesystem case rules, observation/expiry times, and capabilities.
   Each capability separates availability (`available`, `unavailable`, `unknown`) from
   user grant (`granted`, `denied`, `pending`, `not-required`). An assignment may use
   `not-required` only when the host's live policy confirms no user grant is needed.
   It records data class,
   read/write path scope and allowed operations. Never include access tokens, names,
   email addresses or raw credentials.
2. **Proposal:** source revision and dependency-linked task candidates with candidate
   capability IDs, concrete read/write paths and acceptance checks. The record has no
   authority fields; proposal content cannot grant access or create capabilities.
3. **Assignment:** created by the host after checking the current snapshot, identity,
   grant, freshness and limits. It binds one proposed task to selected capabilities,
   a no-wider path/operation scope, source revision, acceptance checks and an expiry no
   later than the snapshot expiry.
4. **Worker result:** assignment/session IDs, original source revision, changed
   project-relative artifacts, reported check outcomes, findings and uncertainty.
   Worker reports are claims for coordinator inspection. They do not carry host-verified
   status.

The enclosing conformance bundle uses `format_version: 1`. IDs are opaque stable slugs. Timestamps use
canonical UTC `YYYY-MM-DDTHH:MM:SSZ`. Project paths use forward slashes and are relative
to the project root. A host must additionally resolve real paths, reject symlink or
mount escapes, apply platform case rules and enforce filesystem boundaries. String
validation alone is not a sandbox.

## Required validation and dispatch gates

1. Reject duplicate JSON keys, unknown fields, invalid versions, missing fields,
   duplicate IDs, unresolved dependency IDs, self-dependencies and dependency cycles.
2. Compare the proposal revision to the current source. Refresh an expired or stale
   capability snapshot before creating an assignment.
3. Resolve candidate capability IDs only from the host snapshot. Verify authenticated
   actor, current availability, user grant, data classification and operation scope.
   A role/profile/skill name is not proof of live availability.
4. Compute a host-approved assignment whose read/write scope and allowed operations
   are subsets of the selected capability grants and the user's permission. Refuse
   missing grants, stale revisions, path escape or capability mismatch.
5. Use the existing planning kernel to validate dependencies, capacity, current
   capabilities and conflicts across active/selected task scopes before dispatching a
   wave. Serialize overlapping write/read work; host policy may be stricter.
6. Bind the worker result to the assignment and exact starting revision. Reject
   mismatches and artifact paths outside assigned write scope. Inspect actual artifacts
   and rerun acceptance checks on integrated current source before recording verified
   evidence. Source changes invalidate affected checks and reviews.
7. Require explicit user authorization for installs, messages, submissions, payments,
   deployments, external writes and other consequential actions. Stop on denial or
   unresolved high-impact decisions; report the blocker and continue only independent
   authorized work.

The Rust `validate-adapter-contract` command enforces the bundled record fields,
host/actor consistency, proposal and assignment revisions, known capabilities, granted
operations, assignment scope and result artifact containment. It returns
`execution_performed`, `external_action_authorized` and
`reported_evidence_verified` as `false`. Runtime adapters still enforce real
authentication, current time/freshness, file-system boundaries, scheduling and actual
execution. The existing planning validator checks task graphs, dependencies, record
transitions, reported evidence freshness and non-conflicting work waves.

## Host/provider implementation boundary

Each host adapter maps its native skill/profile/tool identifiers into these versioned
records; the portable workflow contains no provider SDK or universal fixed agent
roster. A host with no subagents uses a single-worker assignment. A host that supports
subagents may dispatch a bounded non-conflicting wave and must recheck live capacity
and permission before each dispatch. Models propose routes; host policy decides.

Codex, Claude Code, Antigravity and T3 Code installation and workflow support are
independent compatibility claims. Shared skill files or a passing local schema check
do not prove host discovery or dispatch. See [release readiness](RELEASE-READINESS.md)
for per-host evidence requirements.
