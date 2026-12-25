---
name: reviewing-code-deeply
description: Use when reviewing a PR, patch, diff, or commit series — deciding what deserves a comment, blocking vs approving, or phrasing concerns; when reviews generate too many comments, diffs are too large, or reviews keep passing bugs; when guards omit one case or light review skips generated/docs paths; or when revision rounds lack verdicts. Covers review priority order, reviewing tests, absent cases, fail-closed parallel review, and blocking vs non-blocking.
user-invocable: true
argument-hint: "[pr, commit range, or file]"
---

# Reviewing Code Deeply

## Overview

Review in strict priority order and stop when your attention is spent. Comments about naming, spent on a diff whose failure handling is wrong, are worse than no review at all — they signal the change was examined when it was not.

## When to use

- Reviewing a pull request, patch series, or diff written by someone else
- Deciding whether a concern blocks a merge
- A review has produced more than a dozen comments and none of them are about behavior
- Reviewed code shipped a defect and the review process needs a look
- **Not for:** asking someone else to review your work → `handing-off-for-review`. Responding to feedback on your own change → `verifying-review-feedback`.

## Priority order — descend only when the level above is clear

| # | Level | Question | Cost of never reaching it |
|---|---|---|---|
| 1 | Correctness | Does it do what the change claims, at the boundaries and on the failure paths? | The review had no value |
| 2 | Security & data safety | Untrusted input, authorization at every entry, secrets, destructive or irreversible operations, migrations that cannot roll back, personal data in logs | The review had negative value |
| 3 | Design & boundaries | Is this the right seam? Does it leak state, create a cycle, or make the next change harder? | The cost arrives in six months |
| 4 | Readability & naming | Will the next reader understand this without the author present? | Mild, permanent |
| 5 | Style & formatting | — | None; this is a tool's job |

Level 5 is never a human's work. A comment about formatting is a bug report against the CI configuration, and should be filed as one.

Most reviewers work bottom-up without noticing, because levels 4–5 are the only ones visible without thinking. Read the diff once for level 1 alone, before you permit yourself to notice a name. A defect found at level 1 often deletes the code you were about to rename.

## Read the intent before the diff

- Read the stated intent — description, ticket, decision record — first, and review the diff *against* it. Without it you can only check internal consistency, which passes cleanly on code that solves the wrong problem.
- If the intent is not stated well enough to review against, that is comment one, and the rest of the review waits for the answer.
- Check the reverse direction: what is in the diff that the intent does not explain? Unrelated changes bundled into a diff are the most common way a real defect ships unexamined, because attention is spent on the part everyone came to look at.
- Past ~400 changed lines, defect detection drops sharply. Say so and ask for a split. A skim-and-approve on a 2,000-line diff is worse than declining, because it records that the change was checked.

## Review the tests as carefully as the code

- For behavioral changes, read the tests first. They state what the author believes the contract is, and the gap between that belief and the description is where defects live.
- **Read what the change did to the tests that already existed before what it added.** A deleted or skipped case, a loosened assertion, an expected value edited to match new output, or a branch keyed on a test's own literal each turns red into green without the behavior changing — and work produced by an agent under pressure to pass does this often enough that the removals are the first thing to read in its diff, not the last. `confirming-before-claiming-done` lists the moves.
- For each test: **would it fail if the implementation were wrong?** Tests that assert against mocks they configured themselves, or that pass with the function body removed, are decoration and should be called out as such.
- Check the boundaries the tests skipped: empty, one, many, maximum; zero-length and maximum-length input; the error path of every fallible call; concurrent or reentrant entry; the second invocation.
- A new branch in the code with no new test is a specific comment naming that branch — not a general request for more tests, which the author cannot act on precisely.

## Look for what is absent

Diffs show what is present; most serious defects are a missing case.

| Category | What to check |
|---|---|
| Error paths | Every fallible call: handled, propagated, or knowingly swallowed — and is the swallow explained? |
| Partial failure | If step 3 of 5 fails, what state remains? Is it recoverable, and does a retry make it worse? |
| Concurrency | Two callers at once; the same caller twice; the operation interleaved with its own retry; check-then-act on shared state |
| Resources | Anything acquired must be released on the error path too — handles, locks, connections, transactions |
| Boundaries | Empty, single, negative, zero, overflow, unicode, timezone, clock skew |
| Compatibility | Old clients, old rows, old messages during the deploy window — is it safe while both versions run? |
| Reversibility | Can this be rolled back after it has written data? |

At every network or IPC boundary in the diff, ask what happens if the call never returns. Absence of a timeout is invisible in a diff and is a level-1 finding.

The table above is an enumeration from the domain rather than from the diff, and that is the only method that finds absence — you cannot review your way to a case nobody wrote, because review examines what is in front of you. When the change is large enough that the categories here do not cover its subject matter, `clairvoyance` generalizes the move: enumerate the states, actors, and lifecycle stages the *thing itself* has, then find each one in the diff. The ones with no counterpart are the finding.

## An exemption is a belief, and it is where the guard was needed

A guard applied across a class of things with one member exempted is among the highest-value shapes to notice in a diff, because the exemption is almost never argued for. It is granted on a reliability *belief* about that member: this one is local, this one is ours, this one is the fast path, this one has never failed.

The belief may even be true today. What makes the shape worth a blocking comment is the asymmetry. Applying the guard uniformly usually costs nothing measurable. The exemption is precisely where the failure it guards against will not be caught — and by construction nobody is watching that path, since the reason it was exempted is that nobody expected to have to.

So when a diff adds a timeout, a retry, a size cap, a validation, a lock, or a null check to every case but one, do not leave "why is this one different" — that is the rhetorical question this file's marker rules already ban. State the exposure as a defect report and attach the question to it: *blocking* — "this path has no timeout, so a hung call holds the connection until the process restarts; what does the exemption buy?"

An exemption that saves nothing measurable has nothing to weigh against the failure it exposes. Either the guard is redundant here for a reason the change should state — the type already proves it, the call cannot block — or the exemption should go. A change that states neither number has not made the case for it at all.

A path-shaped exemption is the commonest form, and it fails without any single decision being wrong. A review or merge rule that waves through "docs only" or "generated output" changes is usually written as a pathspec excluding a directory, and the directory is a belief about its contents. Publishing layouts mix kinds on purpose: a docs root served straight from the repository holds the generated pages beside the hand-written scripts and styles the host insists live there, and a `dist/`, `static/` or `vendor/` folder carries hand-edited files next to built ones. A change touching only the executable files in such a directory is classed as prose and skips the one review that would have read it. Exclude what the generator writes, by its own list of outputs or a marker it stamps, never the directory it writes into; then run the filter on a real change that touches both kinds of file and confirm it lands on the stricter side.

## Mark every comment blocking or not

Unmarked comments make the author guess, and they guess "blocking" — which is why reviews with thirty unmarked nits take a week.

| Marker | Meaning | Use for |
|---|---|---|
| **blocking** | I will not approve until this changes | Levels 1–2, and genuine design damage |
| **non-blocking** | Take it or leave it; approving either way | Levels 3–4 |
| **nit** | Cosmetic, strictly optional | More than ~3 means fix the tooling instead |
| **question** | I genuinely do not know | Never as a rhetorical stand-in for "this is wrong" |

Ask rather than assert when you do not understand. "What happens if this runs during a config reload?" is answerable; "this breaks during a config reload" — when it does not — costs the author a defense and costs you the next reviewee's attention.

Give the *why* on every blocking comment. "Use a set" is a preference. "This is quadratic on a collection that reaches ~50k rows in production" is a defect report, and the author can evaluate it.

## Fail-closed 3-stage parallel review

For large or high-risk diffs where a single pass blurs correctness, security, tests, and silent failures together, split review into three bounded stages:

1. **Stage 1 — Parallel independent lenses.** Run separate read-only review lenses over the exact same diff snapshot (for example correctness/spec, security boundaries, silent-failure hunting, and test-coverage analysis). Each lens works independently so one lens's optimism never anchors another.
2. **Stage 2 — Evidence deduplication.** Merge overlapping findings by `file:line` and failure mechanism, keeping the strongest concrete trigger and dropping duplicates rather than inflating comment counts.
3. **Stage 3 — Adversarial verification and fail-closed verdict.** Re-check each surviving blocking candidate against surrounding callers, types, and tests; keep only findings with concrete proof (`confidence >= 0.8` with exact `file:line`, trigger input, and why existing guards miss it). **Fail closed on review errors:** if any required lens times out, errors, or returns malformed output, the aggregate verdict is **Incomplete / Blocked** — never stamp "Approved" on a partial pass whose missing lens was the one meant to catch the defect.

## Review your own review before sending

- Count the comments. Past ~15 on one change, or at any comment requesting a different architecture, this is a design conversation happening after the code was written. Say that in one summary comment, stop line-commenting, and move it to a conversation.
- Collapse repeats: one comment naming the pattern and "same in 6 other places", not seven comments.
- Delete every comment you could not defend as changing behavior, risk, or the next reader's time.
- Open with a summary of what you checked and what you did not. "I read the state machine closely and skimmed the generated client" is honest and calibrates the author's trust; silence implies you read everything.

## Approve on trust, and know the limits

- Approve when the remaining risk is acceptable to you — not when you have found nothing. Thoroughness measured in comment count is performance. A clean approval on a small change is a valid output.
- Review reliably catches: intent mismatch, missing cases, design damage, dangerous operations, unclear naming.
- Review reliably misses: races and interleavings, behavior under real load, resource growth over time, integration behavior, and most type-level mistakes. When those are the risk, the useful comment names the test, type, assertion, or canary that would catch it — because your reading will not.
- "Approve with comments" only when none of them block. Approving while leaving a blocking comment teaches the author that the markers mean nothing.

## Telling the author what to change is not deciding whether it is right

The familiar way review fails is that it does not happen: too much change, too little time, an approval stamped on a diff nobody opened. That failure is visible, everyone knows the shape of it, and any measure of participation catches it.

There is a second failure that every such measure reports as healthy, and it arrives specifically when the author can be *instructed* — a colleague who will revise on request, and far more strongly a generator that will rewrite on command. The cheap move then is to say what the next revision should contain. The expensive move is to decide whether this one is correct. Both produce comments, at a normal rate, from an engaged reviewer, on time; and the first quietly crowds out the second, because it is faster, it feels productive, and it never requires forming a verdict. Nothing in a count of comments, a response time, or a review-coverage figure separates the two, so the displacement is invisible to every measure usually pointed at review.

The distinction is worth holding precisely, because the two are easy to confuse while writing them. **A steering comment is an instruction about the next version. A review comment is a verdict on this one.** "Extract this into a helper and add a test for the empty case" is the first. "This drops the last element when the input is empty, and nothing here would catch it" is the second. Only the second can end in *no*. A reviewer producing only the first has kept every other function of review and quietly given up the one that blocks, which is the function the rest of this file's priority order exists to serve.

Three checks, all cheap. Before sending, look at how many of your comments could be satisfied without anyone deciding the change was right; if that is most of them, you have been directing rather than reviewing. Notice when the loop has run several rounds and no round has contained a verdict — each round felt like progress, and the change has never once been judged. And when the author is something that revises instantly, deliberately state the verdict first and the instructions after, because the cost asymmetry that produces this failure is at its most extreme exactly there.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Thirty comments, all naming and formatting | Reviewed bottom-up; levels 1–2 never received attention |
| The review took four days | Comments unmarked; the author waited for a signal that never came |
| A defect shipped in reviewed code | Reviewed what was present; the defect was an absent case |
| Large diffs get fast approvals, small ones get scrutiny | Attention scaled with readability instead of risk |
| "This is wrong" and the reviewer was mistaken | Asserted where a question was warranted |
| Every review becomes an architecture argument | The design was never reviewed before implementation |
| The reviewer rewrites the change in comments | Reviewing against their own solution rather than the stated intent |
| The same style debate recurs on every change | No formatter in CI; a human is doing a tool's job |
| A guard on every case but one, approved without comment | The exemption was read as a fact about that case rather than as an unargued belief |
| A change to executable site code was classed "prose only" and merged unread | The rule excluded the generated-output directory, which also holds the hand-written scripts and styles the host forces into it |
| Several review rounds, none of which ever said yes or no | Steering the next revision displaced judging this one; both produce comments at the same rate |

## Red flags

- A review whose comments could all be satisfied without anyone deciding the change was right.
- Reading the diff before reading what it is meant to do
- Commenting on a name before you have traced one error path
- "LGTM" on a diff you scrolled rather than read
- A comment you would withdraw the moment the author pushed back once
- Approving because the author is senior, or blocking because they are not
- More than three nits
- Requesting changes without saying which comment is the blocker
- Reviewing only the lines the diff shows, never opening the file around them
