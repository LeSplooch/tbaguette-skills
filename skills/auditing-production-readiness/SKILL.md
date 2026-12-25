---
name: auditing-production-readiness
description: Use before launching a new service, major release, migration, or user-facing feature to production — running a structured go/no-go readiness audit across functional proof, security perimeter, observability and alerts, failure modes and rollback drills, capacity limits, configuration and secrets, data safety, and runbooks. Covers separating release blockers from follow-up items with verified evidence.
user-invocable: true
argument-hint: "[service, release, or launch target]"
---

# Auditing production readiness

## Overview

"Tests pass on my branch" is necessary and nowhere near sufficient for production. Production readiness asks a different question: **when this runs under real traffic, bad inputs, partial outages, and a 3 a.m. deploy rollback, will we see trouble quickly, contain the blast radius, and recover cleanly?** Run one structured go/no-go pass before launch with verified evidence for each gate.

## When to use

- Launching a new service, endpoint, worker, plugin release, or public product
- Shipping a high-risk schema migration, auth overhaul, payment flow, or infrastructure cutover
- Producing a go/no-go readiness report for a team or release gate
- **Not for:** responding to an active outage (`responding-to-incidents`) or reviewing a single small PR (`reviewing-code-deeply`).

## Eight production-readiness pillars

Mark every pillar **Pass**, **Fail (Release Blocker)**, **Waived (Explicit Owner + Date)**, or **N/A (Reason)** with concrete evidence (`confirming-before-claiming-done`):

| # | Pillar | Minimum bar to pass |
|---|---|---|
| 1 | **Build & artifact integrity** | Reproducible release build (`reproducible-environments`), tests and linters green on the exact commit/artifact shipping, version & migration lockstep verified |
| 2 | **Security & perimeter** | Threat boundaries reviewed (`threat-modeling`), web/API perimeter checked (`auditing-web-perimeters`), secrets externalized and never logged (`secrets-hygiene`, `redacting-sensitive-output`), dependencies audited (`auditing-dependencies`) |
| 3 | **Data safety & reversibility** | Schema/storage changes are backward-compatible across rolling deploys (`schema-evolution`), backups tested, destructive operations gated, rollback path verified rather than assumed (`deciding-reversibility`) |
| 4 | **Failure modes & resilience** | Timeouts on every network/IPC/DB call, bounded retries + rate limits (`rate-limiting-and-backpressure`), idempotent writes where retried (`designing-for-idempotency`), graceful degradation on dependency loss |
| 5 | **Observability & alerting** | Structured logs with correlation IDs, key error/latency/saturation metrics emitted (`instrumenting-for-observability`), actionable alerts routed to an owner (not silent dashboards) |
| 6 | **Config & environment parity** | Required env vars fail fast at startup (`configuration-management`), no dev defaults/backdoors leaking into release builds (`red-teaming-your-own-work`), feature flags tested in both on/off states (`feature-flagging`) |
| 7 | **Capacity & resource bounds** | Memory, disk, connection pools, queues, and payload sizes bounded; no unbounded growth or leak paths (`finding-resource-leaks`) |
| 8 | **Operations & release comms** | Rollback command and owner named, runbook covers top failure modes, user-facing release notes or migration guide ready (`writing-release-notes`) |

## Verdict rule

Any unwaived **Fail** in pillars 1–4 is a **NO-GO** until fixed or explicitly accepted by the release owner in writing. Never average 7 greens and 1 security/data-loss red into "mostly ready".

## Common mistakes

| Symptom | Real cause |
|---|---|
| Rolled back a release and broke the database | Rollback was assumed reversible without checking schema compatibility |
| Outage ran for two hours before anyone noticed | Metrics existed on a dashboard, but no alert fired on elevated error rate |
| Service crashed immediately on prod deploy | Missing env var silently defaulted to `localhost` until first real request |

## Red flags

- Calling a rollback plan "tested" when nobody has checked whether the previous version can read data written by the new version.
- Launching with debug flags, permissive CORS, or verbose error responses left on from staging.
- Treating a readiness checklist as paperwork checked off from memory without verifying the real config and artifact.
