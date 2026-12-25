---
name: auditing-ui-interaction-flows
description: Use when testing or auditing interactive user flows across web, mobile, or desktop UIs — verifying end-to-end state transitions, dead buttons, broken empty/loading/error states, form validation, double-submit races, reload and back-button survival, responsive viewport breakage, and silent console or network failures. Covers systematic flow enumeration and catching interaction bugs that static screenshots miss.
---

# Auditing UI interaction flows

## Overview

A screenshot proves a page can render one clean state; it never proves a user can complete a workflow. Real UI defects live in transitions: clicking Submit twice fires two mutations, refreshing mid-form loses state, hitting Back breaks routing, an empty list crashes a reducer, or a 500 error leaves a spinner spinning forever. Enumerate every interactive state transition and verify each live.

## When to use

- Auditing a newly built feature, form, wizard, dashboard, modal, or CRUD flow before shipping (`confirming-before-claiming-done`)
- Running end-to-end verification after state-management, routing, or API-client changes
- Reviewing interactive controls where a visual check passed (`verifying-perceptual-output`) but behavioral paths were never exercised
- **Not for:** visual hierarchy/aesthetics (`formidable`) or keyboard/screen-reader accessibility compliance (`engineering-accessibility`).

## The interaction-flow matrix

Exercise every primary screen or flow across all seven behavioral states — not just the seeded happy path:

| State / Transition | What to verify |
|---|---|
| **Empty & first-run** | Zero items, new account, unset preferences — renders clear guidance, zero null-deref crashes |
| **Loading & slow network** | Pending state shown cleanly, interactive triggers disabled or deduplicated, stale response from earlier request does not overwrite newer state |
| **Validation & error** | Invalid inputs, empty submit, 4xx/5xx API failures, network drop — clear actionable error, spinner cleared, user input preserved so they can retry |
| **Double-submit & rapid click** | Rapid double-clicking Save/Pay/Delete fires at most one operation (`designing-for-idempotency`) |
| **Navigation & reload** | Browser refresh, Back/Forward, deep-linked URL, and cancel/close mid-edit behave predictably without orphan modals or lost URL state |
| **Boundary data** | Very long unbroken strings, Unicode/RTL text, zero/negative/large numbers, 100+ items pagination/scroll |
| **Console & network hygiene** | Zero uncaught exceptions, zero unhandled promise rejections, zero unexpected 4xx/5xx/CORS/CSP console errors during the flow |

## Truthful depth reporting

State explicitly whether each flow was verified via a live interactive session (`live-browser` / `live-process`), an automated e2e test, or static code reading (`calibrating-confidence`). Never count a mocked unit test as proving browser routing, hydration, or CSS hit-target behavior (`choosing-test-scope`).

## Common mistakes

| Symptom | Real cause |
|---|---|
| Looked great in screenshots; broken for real users on first visit | Tested only with pre-seeded dev data, never empty state |
| Clicking Save twice created duplicate records | Submit button stayed enabled while request was in flight |
| Fast typing in search box showed stale results | Earlier slower response resolved after newer response with no abort/sequence check |
| Error toast appeared while loading spinner stayed stuck forever | Error branch forgot to clear loading state in `finally` |

## Red flags

- Calling a UI verified after checking only the happy path with pre-populated test data.
- Ignoring browser console errors or failed background requests because "the page still rendered".
- Leaving loading/error states untested because the local mock server always responds instantly with 200.
