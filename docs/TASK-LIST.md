# Goal-linked delivery task list

Updated 24 December 2026. Goal: complete the selected AGENT ORCHESTRATOR product for
ChatGPT web and Codex, including a Rust MCP interface, reviewed capabilities,
professional agent workflow, real verification and current documentation.
Publication remains on hold until readiness has been established.

Symbols: blank = pending; `-` = working; `✓` = verified complete;
`✗` = blocked, failed or a confirmed issue requiring correction. A completed
implementation is not marked complete until its applicable review and QA pass.

The native Goals API exposes one objective/status, not per-task checkboxes. This
file is the detailed ledger for that active goal and is updated at actual task
transitions. It can stay open in the Codex file panel. No background monitor or
autonomous scheduling is implied.

| ID | Status | Task / acceptance | Owner | Dependencies | Evidence / QA | Next action |
| --- | --- | --- | --- | --- | --- | --- |
| T01 | ✓ | Recover existing work, preserve unrelated changes, create requested goal | Coordinator | None | Existing main/dirty publication doc inspected; goal created | Maintain goal and ledger |
| T02 | ✓ | Relocate complete active checkout to F:/kannan/projects/agent-orchestrator | Coordinator | T01 | Canonical Git root/origin verified; pre-existing local edits preserved; support archive/research separated | Make source edits/builds only in canonical repo |
| T03 | ✓ | Research pinned open-source agent/skill/protocol architecture | architecture_research + coordinator | T01 | Pinned OpenAI Agents JS and A2A reference clones; primary source/license comparison | Reference only; no framework installation or full Python port |
| T04 | ✓ | Install and scope-review the requested UI UX Pro Max skill | ux_skill_review + coordinator | T01 | Pin 50d8a7d; local instruction/catalog hashes verified; 3 relevant searches; broader static review covers runtime, data inventory, persistence boundary and license caveats. It is not exhaustive row-by-row reverse-engineering; no script/tests executed or Rust port made. | Keep third-party data external; recheck source freshness before relying on specific records |
| T19 | ✓ | Map safe UI UX Pro Max methods into the orchestrator's UX-planning contract | ux_skill_review + coordinator | T04, T05 | Added requirements-first context, actual-stack checks, relevance/abstention, reviewable wireframes/tokens/states and real accessibility QA expectations. No Python runtime or third-party catalog copied. [Architecture](AGENT-ARCHITECTURE.md) | Apply only when a project has a UI; run product-specific searches and actual browser/device QA |
| T05 | ✓ | Document architecture and explicit role/capability/communication mapping | Coordinator + independent reviewer | T03 | AGENT-ARCHITECTURE.md maps 14 roles, native messaging/MCP/A2A, question gates and correction flow; independent static review | Keep docs aligned with actual implementation |
| T06 | ✓ | Build bounded stateless Rust stdio MCP planning interface | coordinator | Existing planning kernel | Six read-only tools; 8 MiB wire cap including newline; merged-main initially allowed one tracked request; PR #8 adds four bounded outstanding calls and a rolling notification window. Windows release build and compiled MCP journeys passed. | Keep Rust transport bounds and docs aligned |
| T07 | ✓ | Verify MCP security, dependencies, negative paths and actual subprocess E2E | Independent reviewer + coordinator | T06 | Merged source: fmt, Clippy, 59 debug tests, release build, 8 CLI E2E, 9 MCP E2E, debug/release package validation passed. Independent current-source review found no security/reliability issue in local stdio scope. PR #8 and merge-commit Linux/Windows runs passed on exact revisions. OSV exact-version batch returned 0 advisories for all 129 locked registry entries; 129/129 license fields present, no yanked versions, no copyleft-only expression. Two upstream `Unlicense/MIT` fields use non-SPDX slash notation; retain the Unicode-3.0 notice for unicode-ident. No known vulnerability found; this is not a complete security certification or legal opinion. | Preserve third-party notices and repeat dependency review when the lock changes; hosted transport/auth is separate |
| T08 | - | Maintain goal-linked status flow and project lifecycle documentation | Coordinator | T01, T05 | This live ledger; native goal API limitation explicit | Update after verified output transitions |
| T09 | - | Choose remote Rust MCP hosting and data/identity boundary | Coordinator + user | Official provider research; user's zero-budget constraint | HOSTING.md compares Cloudflare Rust/Wasm beta (10 ms CPU), Render cold starts and Vercel Hobby commercial restrictions. No account/endpoint provisioned. | User's data/retention choice, protocol compatibility and exact kernel benchmark remain |
| T10 |  | Implement/review remote Rust MCP transport and deployment configuration | Owned worker + reviewer | T07, T09 | No hosted endpoint exists | Actual bounded HTTPS/identity implementation |
| T11 |  | Connect real ChatGPT web/Codex service and perform host E2E | Coordinator + user | T10, actual account access | Unverified | Use real service/account; no mocked host success |
| T13 | ✓ | Merge reviewed 0.3 planning kernel after actual required CI/E2E | Coordinator + previous reviewer | Prior local QA and user merge authorization | PR #4 merged; merged-main run 37094555223 all 7 jobs passed | New feature revisions need their own review/QA/CI |
| T14 | ✓ | Push reviewed current milestone; inspect CI, PR and merge gates | Coordinator + independent reviewer | T05–T07 local acceptance | PR #7 head c968d8b merged to main as 8e2ddc1. PR run 37902677375 and merge-commit run 37903287143 passed validate, test, Linux/Windows E2E and final-gate. Local Windows debug/release and Clippy checks passed; an independent read-only MCP review approved the bounded transport and test-harness correction. GitHub has no review object on the PR; repository approval count was zero. [PR #7](https://github.com/NAVANEETHVVINOD/agent-orchestrator/pull/7) | Continue the separate remote-service and publication tasks under their own gates |
| T15 |  | Finish privacy/terms/support metadata and public readiness assessment | Coordinator + user | T09–T11 selected release scope | Drafts only; identity/account readiness unverified | Resolve real public metadata and service evidence |
| T16 |  | Publish directory listing after complete readiness and user release decision | Coordinator + user | T15 | Explicitly held by user | No upload/submission/publication yet |
| T17 | ✓ | Add declarative agent/skill workflow configuration validated by Rust | Coordinator | T05, T06 | JSON Schema authoring aid plus reusable 14-role example; Rust CLI/MCP validate unique role keys, external profile/skill reference syntax and eight required gate names. Debug 56 tests, release CLI/MCP E2E, Clippy, package/path validation and independent config/security reviews passed. No command/endpoint/credential/permission fields; runtime discovery and dispatch remain outside this milestone. | Maintain in sync as host discovery/dispatch is designed |
| T18 | ✓ | Fix MCP long-session notification accounting and support bounded pipelined tool calls | Coordinator + independent security reviewer | T07 audit findings | Four outstanding calls maximum; notifications expire after 60 seconds (64/minute cap). Full Windows local gates and independent review passed. PR #8 head 5086812 merged to main as e2ac715; PR run 37910731823 and post-merge run 37912634478 passed Linux/Windows validation, tests, optimized CLI/MCP E2E and final-gate. [PR #8](https://github.com/NAVANEETHVVINOD/agent-orchestrator/pull/8) | Continue remote service and release-readiness work under their own gates |

## December 2026 audit and cleanup

| ID | Status | Task / acceptance | Owner | Dependencies | Evidence / QA | Next action |
| --- | --- | --- | --- | --- | --- | --- |
| T20 | ✓ | Audit the current product and create a source-grounded project knowledge base | Coordinator + read-only reviewer | Existing source and working-tree state | Mapped Rust/plugin boundaries, 14 skills, optional profiles and canonical docs in [PROJECT-KNOWLEDGE.md](PROJECT-KNOWLEDGE.md); preserved pre-existing edits | Refresh the map when code or product decisions change |
| T21 | ✓ | Review gstack, pstack, Matt Pocock skills and Karpathy's LLM Wiki; adapt non-overlapping ideas | Coordinator + read-only reviewer | T20 | Pinned source snapshots and licenses recorded in [RESEARCH.md](RESEARCH.md); no installers/tests run and no upstream catalogs copied; refined existing discovery, knowledge, QA and evidence-review skills | Reassess exact source revisions before any future adoption |
| T22 | ✓ | Remove reproducible caches, keep support material under one ignored folder and consolidate redundant docs | Coordinator | T20 | Removed reproducible build outputs; preserved release archives, pinned research and the local executable under support/; .gitignore and package validation exclude that folder; duplicate role and shortlist pages were consolidated | Rebuild caches only when needed; refresh release inventory before a future package release |

Actual native agents remain responsible for authorized execution. MCP connects tools;
A2A connects an explicitly selected external service. Neither protocol supplies a
review pass, user authority, provider account or live connection by itself.
