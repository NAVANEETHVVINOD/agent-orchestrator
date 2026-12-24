---
name: project-evidence-review
description: Challenge unsupported project claims, invented APIs/results, production placeholders and inappropriate hardcoding using independent evidence.
---

# Project Evidence Review

Review supplied artifacts independently against confirmed user decisions, actual repository/tool results and official documentation. Check both implementation standards and whether the user-visible result satisfies the originating acceptance criteria; keep those finding groups distinct.
Look for invented APIs/dependencies, fabricated tests/metrics/CI status, missing output, fake-success paths, dummy production endpoints/data and unimplemented handlers. Legitimate constants, fixtures and explicit prototypes are not automatically defects.
Trace claims to source, commands, artifacts or user decisions. Report concrete mismatches with file/line evidence and consequences; distinguish lack of proof from a verified failure. Ask the coordinator to resolve material unanswered business rules.
Do not imply complete prevention of hallucinations. Do not approve real tests you could not inspect. If only a sequential pass is possible, state that it was not an independent agent review.
No source edits, credential inspection, installers or remote mutations during review. Return findings and verification limits for the next coordinator decision.
