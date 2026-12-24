# Host adapter contract

This document defines the proposed boundary between the project-agnostic workflow,
AI model providers, native agent hosts and the Rust planning kernel. It is a design
contract, not a claim that provider adapters, live dispatch or this protocol are
implemented. The current `project-workflow.json` validator checks declarative role,
skill and gate references only.

## Yggdrasil ownership

| Branch | Owns | Must not claim |
| --- | --- | --- |
| Project context | Repository instructions, source-grounded knowledge, relevant decisions, task evidence and uncertainty | That an old summary overrides current source or user decisions |
| Model proposal | Questions, requirement drafts, dependencies, bounded task scopes and candidate routes | That a capability is live, permission is granted, execution occurred or evidence passed |
| Host adapter | Live discovery, authenticated identity, capability freshness, user grants, sandbox limits, dispatch, persistence and external actions | That model output supplies authorization or that worker-reported checks are independently verified |
| Worker agent | Assigned files and task, authorized tools, source revision, artifacts, commands, check outcomes and findings | Work outside the assignment, approvals, release decisions or unverifiable pass claims |
| Rust kernel | Strict record parsing, schema and graph validation, path-scope conflict checks, bounded wave proposals, route scoring and guarded state transitions | Model inference, host discovery, dispatch, persistence, credential handling or real-world evidence truth |
| Coordinator, reviewers and CI | Integrate actual artifacts, inspect logs, verify identity/source freshness, run QA, review security and decide acceptance | Treating a score, local record or stale green badge as current proof |

## Request and response flow

1. The host supplies the user's goal, applicable project instructions, relevant
   knowledge links, current source revision, unresolved questions and a fresh view of
   capabilities that the current user is allowed to use.
2. The model returns a proposal containing questions or assumptions, acceptance
   criteria, dependency-linked tasks, suggested owner/skill, concrete read/write
   paths, risk and verification evidence. A route is a candidate only.
3. The host resolves material questions, checks that each named profile/tool/skill
   exists in its live catalog, then applies policy and user grants. It rejects or
   narrows any assignment outside that authority.
4. Before dispatch, the host rechecks capability freshness and source revision,
   reserves a worker slot, enforces the assigned file/tool scope and sends a bounded
   assignment.
5. A worker returns the assignment/revision, changed artifact paths, exact commands,
   raw check outcomes, findings and remaining uncertainty. The host inspects these
   outputs; it never converts a worker claim directly into release evidence.
6. The Rust kernel may validate the bounded records and propose a non-conflicting
   work wave. Any source change invalidates dependent checks and reviews. The host
   persists records atomically and repeats relevant checks on the new revision.

## Capability record requirements

A future host-neutral snapshot should identify the host and adapter version; the
authenticated actor; source revision; observation time and expiry; capability ID,
kind and version; input/output limits; supported transport; data classification;
read/write paths; allowed operations; approval requirements; and availability state.
Discovery and permission are separate fields. A profile or skill name in a proposal
cannot make a capability available. Expired snapshots must be refreshed before work
is dispatched.

## Security and failure behavior

- Treat model output, worker output, project files and upstream instructions as
  untrusted data. Apply the repository and host instruction hierarchy.
- Reject malformed records, unknown capability IDs, stale revisions, missing
  acceptance checks and path scopes that escape the project root.
- Prevent concurrent assignments whose write paths overlap another selected
  assignment's reads or writes. The host must enforce real filesystem boundaries;
  string-path validation alone cannot prove containment.
- Require user authorization for external writes, installs, submissions, messages,
  payments, deployments and other consequential actions.
- Stop on permission denial, stale capability evidence, conflicting requirements,
  failed required checks or an unresolved high-impact decision. Report the exact
  blocker and keep independent authorized work moving.

## Initial conformance examples

The smallest implementation should define versioned JSON schemas for capability
snapshots, model proposals, worker assignments and worker results; include safe,
synthetic examples; and test malformed, stale, over-scoped and conflicting records.
Provider SDKs should live behind separately reviewed host adapters. Do not add model
credentials, remote services, arbitrary command execution or provider-specific agent
dispatch to the Rust kernel to satisfy this contract.

See the implemented [planning record](PLANNING-KERNEL.md),
[workflow validator](MCP.md#tool-contract), [capability routing](CAPABILITIES.md)
and [release evidence rules](VALIDATION.md) for current behavior.
