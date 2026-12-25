---
name: engineering-ml-pipelines
description: Use when building, training, evaluating, or serving non-LLM or hybrid machine learning pipelines — tabular, ranking, forecasting, vision, audio, or embedding models — covering dataset lineage, point-in-time feature integrity, train/serve skew, temporal data leakage, baseline benchmarks, reproducible training seeds, offline-to-online metric gaps, and safe model rollout and rollback.
---

# Engineering ML pipelines

## Overview

Most machine learning failures in production are data and engineering bugs, not modeling bugs: future target information leaking into training features, preprocessing computed differently at training time than at serving time, random splits leaking correlated groups across train and test, or complex models deployed without beating a simple heuristic baseline. Build the data lineage, leak-free split, simple baseline, and serving parity checks before tuning architectures.

## When to use

- Designing or auditing feature extraction, dataset splitting, model training, batch inference, or online serving pipelines
- Investigating why a model scored high offline and degraded immediately in production
- Setting up reproducible training runs, artifact versioning, or shadow/canary model deploys
- **Not for:** runtime LLM API integration (`building-llm-features`) or grading generative LLM text outputs (`evaluating-llm-output`).

## Six non-negotiable ML engineering checks

1. **Audit for data leakage before celebrating any score.**
   - **Temporal leakage:** every feature must be computed strictly from data available *before* the prediction timestamp (point-in-time joins, never latest-state snapshots).
   - **Group/entity leakage:** split by user, account, document, or time horizon — never random row splits when correlated rows share an entity.
   - **Preprocessing leakage:** fit scalers, imputers, encoders, and vocabularies on the training fold *only*, then apply them unchanged to validation and test.
2. **Beat a simple baseline first.** Benchmark a trivial heuristic and a fast linear/tree baseline on the exact same leak-free split before justifying deep or complex models.
3. **Eliminate train/serve skew by construction.** Share the exact feature transformation code (or materialized feature store) between offline training and online serving, and run a parity test feeding identical raw inputs through both paths (`keeping-copies-in-sync`).
4. **Version the full triad together.** A reproducible model artifact pins `(dataset snapshot/hash, training code commit, hyperparameters + seed)` plus the serialized preprocessing pipeline (`reproducible-environments`). Never deploy raw weights separated from their preprocessing version.
5. **Validate inputs and outputs at serving time.** Guard against missing features, NaN/Inf (`validating-numeric-input`), unseen categorical values, schema drift, and latency spikes with explicit fallback behavior.
6. **Roll out in shadow, monitor drift, keep instant rollback.** Score live traffic in shadow mode first to measure real feature distributions and latency, promote via canary (`feature-flagging`), monitor input distribution and prediction calibration drift (`instrumenting-for-observability`), and keep the previous artifact warm for immediate rollback.

## Common mistakes

| Symptom | Real cause |
|---|---|
| 0.99 offline AUC, useless in production | Target or post-event feature leaked into training data via latest-row join |
| Accuracy dropped immediately after deployment | Training used Python preprocessing while serving re-implemented it differently |
| Cannot reproduce last month's best model | Training data was mutated in place with no snapshot hash or seed recorded |
| Model silently emitted garbage after upstream schema change | Missing feature defaulted silently to `0.0` instead of raising an alert |

## Red flags

- Random train/test split on time-series or multi-row-per-user data.
- Fitting normalization or target encoding on the full dataset before splitting.
- Two separate hand-written feature pipelines for offline training and online serving.
- Shipping a model with no documented baseline comparison or rollback artifact.
