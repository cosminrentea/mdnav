# Agent Memory Index

## Pre-Task Rules
- [Release Checklist](release-checklist.md) — Setup steps and common pitfalls, known limits and workarounds, example commands and expected output, configuration

## User
- [Build Cache Tuning](build-cache-tuning.md) — Common pitfalls, known limits and workarounds, example

## Feedback
- [Retry Policy Basics](retry-policy-basics.md) — Common pitfalls, known limits and workarounds, example
- [Naming Conventions](naming-conventions.md) — Pitfalls, known limits and workarounds, example commands and expected
- [Rollout Order](rollout-order.md) — Pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults
- [Config Layering](config-layering.md) — Known limits and workarounds, example commands and expected output, configuration keys
- [Timeout Defaults](timeout-defaults.md) -- Limits and workarounds, example commands and expected output, configuration keys and defaults
- [Branch Hygiene](branch-hygiene.md) -- Example commands and expected output, configuration keys and defaults

## Reference — Infrastructure & Ops
- [Local Setup Notes](local-setup-notes.md) — Workarounds, example commands and expected output, configuration keys and defaults, how to verify the result, ownership
- [Port Allocation](port-allocation.md) — Commands and expected output, configuration keys and defaults, how to verify the result, ownership and escalation notes, retry and timeout
- [Log Levels](log-levels.md) — Commands and expected output, configuration keys and defaults, how to verify the result, ownership and escalation notes
- [Error Budget Notes](error-budget-notes.md) — Expected output, configuration keys and defaults, how to verify the result, ownership and escalation notes, retry and timeout
- [Health Probe Rules](health-probe-rules.md) — Expected output, configuration keys and defaults, how to verify the result, ownership and escalation
- [Queue Draining](queue-draining.md) — Output, configuration keys and defaults, how to verify
- [Backfill Procedure](backfill-procedure.md) — Keys and defaults, how to verify the result, ownership and escalation notes, retry and timeout
- [Schema Changes](schema-changes.md) — Defaults, how to verify the result, ownership and escalation notes, retry and timeout behaviour
- [Index Rebuilds](index-rebuilds.md) — Defaults, how to verify the result, ownership and escalation notes, retry and timeout behaviour, naming conventions in use, checklist
- [Cache Invalidation](cache-invalidation.md) — Verify the result, ownership and escalation notes, retry and timeout behaviour, naming conventions in use, checklist before each change, rollback
- [Rate Limit Notes](rate-limit-notes.md) — Verify the result, ownership and escalation
- [Token Refresh](token-refresh.md) — Result, ownership and escalation notes
- [Secret Rotation](secret-rotation.md) — Verify the result, ownership and escalation notes, retry and timeout behaviour, naming conventions in use, checklist

## Reference — Services & Domain
- [Certificate Renewal](certificate-renewal.md) — Result, ownership and escalation notes, retry and timeout behaviour, naming conventions in use, checklist before each change
- [Dashboard Tour](dashboard-tour.md) — Result, ownership and escalation notes, retry and timeout behaviour, naming conventions in use
- [Alert Routing](alert-routing.md) — Ownership and escalation notes, retry and timeout behaviour
- [On-call Handover](on-call-handover.md) — Notes, retry and timeout behaviour, naming conventions in use, checklist before each change, rollback steps if needed
- [Capacity Planning](capacity-planning.md) — Escalation notes, retry and timeout behaviour, naming conventions in use, checklist before each change
- [Cost Reports](cost-reports.md) — Notes, retry and timeout behaviour, naming conventions in use, checklist before each change, rollback steps if needed, setup
- [Access Requests](access-requests.md) — Timeout behaviour, naming conventions in use, checklist before each change, rollback steps if needed, setup steps and common pitfalls
- [Cluster Naming](cluster-naming.md) — Behaviour, naming conventions in use, checklist before each change, rollback steps if needed, setup steps and common
- [Namespace Layout](namespace-layout.md) — Timeout behaviour, naming conventions in use, checklist before each change, rollback steps if needed, setup steps and common pitfalls
- [Image Pinning](image-pinning.md) — Behaviour, naming conventions in use, checklist before each change, rollback steps if needed, setup steps and common pitfalls, known limits
- [Base Image Policy](base-image-policy.md) — Naming conventions in use, checklist before each change
- [Chart Values](chart-values.md) — Conventions in use, checklist before each change, rollback steps if needed, setup steps
- [Pipeline Stages](pipeline-stages.md) — Checklist before each change, rollback steps if needed, setup steps and common

## Reference — Exports (Export Service)
- [Flaky Test Triage](flaky-test-triage.md) — Checklist before each change, rollback steps if needed, setup steps and common pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults
- [Fixture Hygiene](fixture-hygiene.md) — Rollback steps if needed, setup steps and common pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults, how to verify
- [Snapshot Review](snapshot-review.md) — Steps if needed, setup steps and common pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults, how to verify
- [Lint Rules](lint-rules.md) — Change, rollback steps if needed, setup steps and common pitfalls, known limits and workarounds, example commands and expected output, configuration keys
- [Dependency Pins](dependency-pins.md) — Change, rollback steps if needed, setup steps and common pitfalls, known limits

## Reference — Shell & Local Dev
- [Version Bumps](version-bumps.md) — Rollback steps if needed, setup steps and common pitfalls, known limits and workarounds, example commands

## Reference — Knowledge Management
- [Changelog Format](changelog-format.md) — Steps if needed, setup steps and common pitfalls, known limits

## Reference — Tooling
- [Diagram Style](diagram-style.md) — Needed, setup steps and common pitfalls, known limits and workarounds, example commands and expected output
- [Doc Templates](doc-templates.md) — Setup steps and common pitfalls, known limits and workarounds, example commands and expected
- [Pricing Rules](pricing-rules.md) — Setup steps and common pitfalls, known limits and workarounds, example
- [Group Mapping](group-mapping.md) — Steps and common pitfalls, known limits and workarounds
- [Visibility Flags](visibility-flags.md) — Pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults, how to verify
- [Import Triage](import-triage.md) — Common pitfalls, known limits and workarounds, example commands and expected output
- [Export Batching](export-batching.md) — Pitfalls, known limits and workarounds, example commands and expected output, configuration keys and defaults
- [Delivery Modes](delivery-modes.md) — Known limits and workarounds, example commands and expected output, configuration keys and defaults, how to verify the result
- [Validation Endpoints](validation-endpoints.md) — Limits and workarounds, example commands and expected output, configuration keys and defaults, how to verify
- [Status Codes](status-codes.md) -- Workarounds, example commands and expected output, configuration keys and defaults, how to verify the result
- [Shell Quoting](shell-quoting.md) -- setup, limits, examples, keys, checks, owners, retries, rollbacks, naming, ordering, timeouts, defaults, pitfalls, options, flags, ports, paths, hosts, roles

## Reference — Load Testing
- [Script Pitfalls](script-pitfalls.md) -- Commands and expected output, configuration keys and defaults, how to verify the result, ownership and escalation notes, retry and timeout

## Project
- [Draft Review](draft-review.md) — Output, configuration keys and defaults, how to verify the result

## Domain Knowledge
- [Metric Names](metric-names.md) — Output, configuration keys and defaults, how to verify

# Unimported learnings
- Recent observations = in `notes/lrn/` files after `_index.md` date
- Periodically imported via `/notes-import` skill
