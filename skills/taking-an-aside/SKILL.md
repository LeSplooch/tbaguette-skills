---
name: taking-an-aside
description: Use when the user asks a quick side question, sanity check, or unrelated lookup in the middle of an ongoing task and wants an immediate answer without derailing the active plan, editing files, or adding scope. Covers answering cleanly without side effects and resuming the interrupted thread cleanly.
user-invocable: true
argument-hint: "[side question]"
---

# Taking an Aside

## Overview

Answer the side question cleanly and completely in one turn without disturbing the active task, editing files, changing branch state, or creating new work. Then return directly to the interrupted thread without repeating the whole plan.

## When to use

- The user interrupts a multi-step build, review, or investigation with a quick question ("quick aside: what does X do?", "by the way, why did Y fail earlier?", "side question before you continue...")
- You want to answer a factual or conceptual question without letting it mutate the current plan, acceptance ledger, or working tree
- **Not for:** adding a real requirement or changing direction mid-run → `managing-scope-drift`. Starting a new investigation that requires deep codebase archaeology → `orienting-in-unfamiliar-code`.

## The three rules of an aside

1. **Zero side effects.** Never edit files, run mutating commands, change git state, update plans, or alter active acceptance criteria to answer an aside. Use at most read-only lookups if a fact needs checking from local files (`calibrating-confidence`).
2. **Direct answer only.** Lead with the answer in the minimum words needed (`explaining-technical-work`, `crouton`). Do not re-summarize the main task, do not apologize for the detour, and do not expand the aside into a proposal unless asked.
3. **Preserve the resume point.** End with a single brief line naming the exact step you are ready to resume (or resuming immediately if the user asked you to keep going), so neither you nor the user loses place.

## Escalating an aside into real scope

Occasionally the answer to an aside reveals a genuine flaw or missing requirement in the active work. Do not silently fold it into the current edits:

- Answer the question first.
- Flag the impact on the active task in one sentence.
- Let the user decide whether to fold it into scope (`managing-scope-drift`) or keep the current plan intact.

## Common mistakes

| Symptom | Real cause |
|---|---|
| A quick question rewrites the plan or edits files | Treated an informational aside as an execution amendment |
| The reply recaps the last ten turns before answering | Paid main-task narration overhead inside a detour |
| The interrupted step gets dropped after the detour | Failed to name the resume point at the end of the aside |

## Red flags

- Editing a file or running a build command to answer a purely informational side question
- Quietly expanding the acceptance ledger because of a passing curiosity
- Losing track of the active step after answering the detour
