# Open-source release readiness

## Goal

The first public artifact is [v0.4.0 Preview 1](https://github.com/NAVANEETHVVINOD/agent-orchestrator/releases/tag/v0.4.0-preview.1), published as an experimental prerelease. Host entries marked unverified invite community testing; they are not presented as unsupported. Promotion beyond preview requires the evidence gates below.

Ship a safe, understandable, project-agnostic package that people can use with Codex,
Claude Code, Google Antigravity and T3 Code. A host is supported only when the relevant
skill can be discovered and invoked and, where offered, its MCP or CLI workflow works
with that host's permissions and agent capabilities. Shared skill files alone do not
prove end-to-end compatibility.

Keep the Rust kernel host-neutral. Keep host config, install instructions and provider
SDKs in thin adapters outside the kernel. Do not install into global configuration by
default. Do not add credentials, telemetry, remote services, arbitrary command
execution or implicit authority to make the package appear more integrated.

## What exists today

- A portable skill package with a general router and focused optional skills.
- A Rust CLI and local stdio MCP server for planning, workflow/package validation,
  routing proposals and evidence-record checks.
- Declarative JSON workflow examples and schema, bounded graph and record validation,
  strict JSON handling, path-scope conflict checks and bounded MCP request accounting.
- Linux and Windows CI for format, Clippy, Rust tests, optimized build, CLI/MCP E2E,
  workflow validation and package validation.
- Apache-2.0 license/NOTICE and a source dependency/license inventory.

The kernel does not invoke a model, discover live agents/tools, dispatch work, persist
plans, authenticate users or verify that a reported test actually ran. Those duties
belong to the host and coordinator. No remote endpoint is required for local use.

## Host integration design

| Host | Reusable layer | Host-specific layer to validate | Current release status |
| --- | --- | --- | --- |
| Codex | Agent Skills format, examples and Rust CLI/MCP | Plugin installation, MCP registration, profiles and actual task routing | A real repository task was run in this active T3 Code session using its Codex-backed agent and the shared router skill; separate Codex app plugin discovery/install still needs evidence |
| Claude Code | Shared skill content | Skills packaging, optional native agents and MCP configuration; no need to copy Codex profile TOML | No user Claude Code environment is available for validation |
| Google Antigravity | Shared skill format | A packaging/discovery adapter for this repository's skill locations, plus MCP configuration, agent handoff and permissions in the selected app/CLI/IDE | Antigravity documents skill discovery; this package's install/workflow is not yet validated |
| T3 Code | Shared project skills/docs and local MCP protocol | Actual skill discovery, tool registration, agent capability reporting and permission behavior | The active T3 Code session completed this repository task; package-specific skill/MCP discovery and separate-host dispatch are still unverified |

Host validation update, 25 December 2026: this active T3 Code session, running a
Codex-backed agent, loaded and used the shared router while editing, testing and
maintaining this repository. This is observed in-session use, not a fresh standalone
Codex app installation/discovery test. Antigravity was not testable here because no
Antigravity UI automation or connected host session is exposed. No host is labeled
unsupported; community reports are welcome, and these gaps remain open in issue #20.

All adapters map to the same contract: project context; current host/version; live
capabilities; user-granted permissions; source revision; task proposal; bounded worker
assignment; worker evidence; and host-verified checks. Without subagents, MCP or shell,
the skill continues as a single-agent/documentary workflow and reports unavailable
actions. Host-specific control syntax must not leak into the shared core.

Official references checked 24 December 2026:

- [OpenAI plugin skills](https://developers.openai.com/plugins/concepts/skills) and
  [plugin architecture](https://developers.openai.com/plugins/concepts/plugins)
- [Claude Code skills](https://code.claude.com/docs/en/skills)
- [Google Antigravity skills](https://antigravity.google/docs/skills/?tab=ide) and
  [MCP](https://antigravity.google/docs/mcp/?tab=ide)
- T3 Code integration behavior needs a real host test and current documented extension
  surface; this repository does not establish public compatibility.

## Work plan and acceptance

| Phase | Task | Acceptance evidence | State |
| --- | --- | --- | --- |
| 1 | Scrub personal/local-only data while preserving license obligations | Tracked-file, archive, GitHub metadata and history review; no private paths, credentials, personal records or unrelated project references in release artifacts | Current docs, plugin/build publisher fields scrubbed; Apache NOTICE and repository URL retained; published history remains unchanged by recommendation |
| 2 | Finish provider-neutral adapter contract (issue #17) | Versioned example schemas, safe conformance fixtures, host/permission distinction, stale revision handling and bounded dispatch/evidence contract | Implemented on this PR; requires review and merge before issue closure |
| 3 | Add cross-host package adapters and compatibility matrix (issue #20) | Fresh install/activation test on each named host/version; document exact setup, host gaps and fallback paths | Open |
| 4 | Add release security/privacy/quality gates (issue #21) | Exact-candidate dependency scan, secret/privacy scan, SBOM/license inventory, CI permissions review, test/build evidence and findings disposition | Open |
| 5 | Prepare tagged release | Clean package archive; accurate changelog and metadata; install instructions; source/license notices; provenance evidence if supported; no local support/cache material | Blocked on 1–4 |
| 6 | Promote beyond preview | Human release decision after final review and current evidence | Preview published; production promotion remains blocked |

The provider-neutral contract now has a versioned schema, synthetic conformance
bundle and offline CLI record validator on PR #22. This completes the data-boundary
specification only; it does not implement adapters or dispatch inside any host. Mark
the acceptance complete after current CI and review pass, then track each host's real
installation and workflow evidence separately under phase 3.

## Security and quality gates

For the exact release candidate:

1. Inspect tracked source, Git history, package contents and generated artifacts for
   secrets, personal data, machine paths, project-specific leftovers and unexpected
   files. Do not print secret values while scanning.
2. Run format, locked Clippy with warnings denied, locked Rust tests, example workflow
   validation, package validation, optimized build and CLI/MCP E2E.
3. Run Linux and Windows CI on the same commit intended for release. Preserve actual
   job logs and distinguish unit tests from host/application E2E.
4. Review the lockfile for known vulnerabilities, yanked packages and license changes;
   produce an SBOM and dependency/license inventory. Triage findings and record scan
   date/tool/database. A clean scan is evidence for that revision only.
5. Review GitHub Actions permissions, pinned actions, untrusted PR handling, artifact
   permissions and release provenance. Maintain a clear security-reporting path.
6. Verify install/uninstall and failure behavior in each claimed host, including denied
   permissions, unavailable tools/agents, malformed workflow data, stale evidence and
   MCP process failure.

Current CI contains format, Clippy, tests, workflow/package validation, optimized build
and CLI/MCP E2E on Linux/Windows. It does not currently run dependency vulnerability
or secret scanning. Previously recorded dependency scan evidence must be regenerated
for the release lockfile and timestamp. Public security alerts and automated dependency
updates must be explicitly checked because repository automation was removed earlier.

## Privacy and attribution

Remove personal working-directory paths and local-only artifacts from current public
docs and release archives. Do not include support snapshots, ignored files, credentials,
environment dumps or private records. Separate public project URLs from local machine
details. Review Git history separately: removing a string from the current tree does
not erase it from Git history or GitHub event records.

Keep the Apache-2.0 LICENSE and required copyright/attribution notices intact. Publisher
and copyright owner fields are intentional public release metadata and must be
accurate; they are not safely guessed or silently rewritten during a privacy scrub.
Package author/developer fields and contributor history should be reviewed with the
release owner before publication.

## Repository discovery work

GitHub's repository search can match the repository name, description, topics and
README text. The About description and ten focused topics are set on the repository.
The README includes the project's purpose, use cases, install entry point, host status,
preview link and roadmap. These improve relevance and clarity but do not guarantee
search ranking or views. Remaining low-risk actions: add an original social-preview
image, pin the repository on the maintainer profile, invite community host reports
through issues/discussions, and review topic/search analytics after a meaningful
observation period. Avoid unrelated trending keywords or unsupported compatibility
claims.

## Tracked tasks

- [#17 — provider-neutral host adapter contract](https://github.com/NAVANEETHVVINOD/agent-orchestrator/issues/17)
- [#20 — cross-host installation and workflow compatibility](https://github.com/NAVANEETHVVINOD/agent-orchestrator/issues/20)
- [#21 — public release privacy, security and quality gates](https://github.com/NAVANEETHVVINOD/agent-orchestrator/issues/21)
