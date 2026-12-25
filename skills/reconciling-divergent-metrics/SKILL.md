---
name: reconciling-divergent-metrics
description: Use when two dashboards, reports, queries, billing totals, analytics tools, or test measurements disagree on what should be the same number — tracing discrepancies systematically across definition, time window/timezone, denominator, deduplication, attribution, sampling, and pipeline lag before changing code or trusting either figure. Covers parity diffing, grain alignment, and locking down one authoritative metric definition.
---

# Reconciling divergent metrics

## Overview

When two dashboards report different revenue, latency, error rate, active users, or benchmark throughput for the same period, guessing which one is "probably right" guarantees bad decisions. Divergent metrics almost never stem from broken arithmetic; they come from silent differences in event definition, time boundary, denominator, deduplication, late-arriving data, or sampling. Reconcile the definitions on a tiny pinned slice before touching production pipelines.

## When to use

- Two reports, SQL queries, telemetry dashboards, or billing exports disagree on the same metric
- A refactor or migration changed an aggregate number unexpectedly (`data-migrations`)
- A canary metric contradicts an offline evaluation or log count (`observing-production-safely`)
- **Not for:** choosing what metrics to emit in the first place (`instrumenting-for-observability`) or profiling code speed (`performance-profiling`).

## The seven axes of metric divergence

Check these in exact order on one narrow, pinned slice (one hour, one tenant, or 100 entity IDs) before scanning full datasets:

| # | Axis | Classic discrepancy |
|---|---|---|
| 1 | **Time window & clock** | UTC vs local timezone; event timestamp vs ingestion timestamp; inclusive `[start, end]` vs half-open `[start, end)` |
| 2 | **Entity grain & deduplication** | Counting raw events vs distinct users/orders; retry duplicates counted on one side and deduped on the other |
| 3 | **Filter & exclusion rules** | Internal/test accounts, bots, cancelled/refunded rows, soft-deleted records, or zero-value rows filtered in only one query |
| 4 | **Denominator & null handling** | Average of per-group averages instead of weighted average; nulls dropped from denominator vs treated as zero |
| 5 | **Join fan-out & missing keys** | `INNER JOIN` dropping unmatched rows vs `LEFT JOIN`; 1-to-many join multiplying sums before aggregation |
| 6 | **Late arrival & backfills** | Streaming window closed at T+5m while batch warehouse includes events arriving hours later |
| 7 | **Sampling & approximation** | HyperLogLog/reservoir sampling or client-side drop rate vs exact server count |

## The parity-diff protocol

1. **Pick the smallest disagreeing window** (ideally 5–50 records) where System A and System B differ.
2. **Pull raw entity IDs from both sides** and compute the symmetric difference (`A \ B`, `B \ A`, and `A ∩ B` where per-entity values differ).
3. **Classify every mismatch** into one of the seven axes above — never stop after finding the first difference if the sum of explained deltas does not equal the observed total gap (`confirming-before-claiming-done`).
4. **Declare one source of truth** and align or deprecate the duplicate definition (`keeping-copies-in-sync`), adding an automated reconciliation check on the agreed tolerance.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Compared totals across a whole month and saw "off by 3.2%" with no clue why | Never isolated a 1-hour slice and diffed entity IDs |
| Fixed one filter difference and assumed the rest was "rounding" | Residual unexplained delta hid a second bug (join fan-out or timezone shift) |
| Averaged daily p95 latencies to get a weekly p95 | Non-additive percentile aggregated mathematically wrongly |

## Red flags

- Declaring a metric discrepancy "close enough" without knowing what accounts for the delta.
- Comparing an exact query against a sampled or client-reported dashboard without adjusting for drop/sampling rate.
- Maintaining two independent SQL/code definitions for the same business KPI with no parity test.
