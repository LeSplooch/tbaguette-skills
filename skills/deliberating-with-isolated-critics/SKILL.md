---
name: deliberating-with-isolated-critics
description: Use when a high-stakes design, architecture choice, migration plan, or contentious review benefits from multiple independent perspectives — running isolated critics in parallel with disjoint lenses or distinct model families before synthesizing a verdict, preventing anchoring bias, groupthink, and sycophantic convergence. Covers charter isolation, adversarial synthesis, provenance honesty, and bounded convergence.
user-invocable: true
argument-hint: "[decision, design, or diff]"
---

# Deliberating with isolated critics

## Overview

Asking one agent to "play devil's advocate against yourself" in the same context window rarely breaks confirmation bias — the same reasoning chain generates both sides and subtly rigs the debate for its first answer. Genuine deliberation requires **information isolation**: independent critics examine the exact same primary artifact without seeing each other's conclusions, then a synthesis step adjudicates concrete disagreements on evidence rather than majority vote.

## When to use

- High-stakes or irreversible architectural choices (`deciding-reversibility`, `steelmanning-alternatives`)
- Complex diffs or specs where security, correctness, and maintainability trade off against one another
- Deadlocks where two plausible options look superficially equal
- **Not for:** routine two-way-door decisions (overkill — just decide and move on), single-author self-review (`red-teaming-your-own-work`), or normal per-task implementation gating (`delegating-tasks-with-review-gates`).

## The isolated deliberation protocol

1. **Freeze one neutral packet.** Give every critic the exact same primary material (spec, diff, constraints, open question) stripped of your preferred conclusion so no critic is anchored toward "validate my choice".
2. **Assign orthogonal charters (2–4 critics max).** Each critic holds one sharp lens — for example:
   - *Correctness & edge cases*
   - *Security & trust boundaries*
   - *Simplicity, operations & reversibility*
   - *Alternative architecture / counter-proposal*
   Keep critics strictly read-only and isolated from each other during Round 1.
3. **Require concrete evidence, not vibes.** Every objection must cite `file:line`, a concrete failure scenario, or a measurable constraint. Drop speculative concerns that cannot name a trigger.
4. **Enforce cross-provider safety when crossing model families.** If dispatching to an external model provider, follow all five invariants in `red-teaming-your-own-work` (explicit consent, stripped env allowlist, read-only confinement with MCP disabled, honest `cross-provider`/`same-provider`/`unverified` label, and deterministic blocking override).
5. **Synthesize by evidence, never by vote count.** Three critics missing a real deadlock do not outvote one critic who proved it with a trace. Reconcile disagreements explicitly:
   - **Confirmed blockers:** verified against code/constraints -> must be resolved.
   - **Trade-off rulings:** genuine competing priorities -> present options with recommendation to the decision owner.
   - **Dismissed objections:** state the exact counter-evidence that refuted each one.
6. **Cap at two rounds.** Round 1 generates independent critiques; optional Round 2 tests only the single sharpest unresolved disagreement. Stop once convergence or an explicit human trade-off is reached (`knowing-when-to-stop`).

## Common mistakes

| Symptom | Real cause |
|---|---|
| Three critics all agreed enthusiastically with the original plan | Prompt leaked the author's preferred option and asked them to "check if it looks good" |
| Critics repeated the same five surface points | Assigned identical generic reviewer prompts instead of orthogonal lenses |
| Deliberation burned ten turns arguing style | No round cap and no requirement for concrete failure triggers |
| Called a single-model fan-out "cross-provider consensus" | Labeled same-model sessions dishonestly instead of marking `same-provider` |

## Red flags

- Telling critics which option you already chose before asking for their critique.
- Resolving a factual disagreement between critics by voting instead of checking the code or running a test.
- Spawning five critics on a trivial reversible change.
