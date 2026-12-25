# TBaguette's Atelier

120 skills, shipped as the `tbaguette-atelier` plugin. Invoke any of them via your
harness's skill tool (`tbaguette-atelier:<skill-name>`) or by reading
`skills/<name>/SKILL.md` directly — they also load automatically when their
`description:` matches the situation. This file is for humans browsing what exists.

- Plugin root: wherever your harness installed this clone (for example `~/.local/share/TBaguette/`), skills in `skills/<name>/SKILL.md`

Skills marked † are **not** part of the Atelier — they come from companion skill
libraries and are listed here only to show where an Atelier skill hands off to a
neighbour.

## UI and design

| Skill | For |
|---|---|
| `formidable` | Takes a UI, an idea for one, or nothing at all past what was asked, with the best shipped work in the same domain as the bar. Design and craft on **any** UI stack — web, native mobile, desktop, terminal/TUI, CLI output, game HUD, embedded and e-ink, XR, email, print/PDF, voice and chat, dense data. Multi-file: 12 stack playbooks, 12 command references, and the craft floor |
| `engineering-accessibility` | Native semantics, keyboard operability, focus restoration, contrast, live regions, reduced motion, and what automated a11y scanners miss |
| `auditing-ui-interaction-flows` | End-to-end UI flow audit across empty, loading, error, double-submit, reload/back-button, boundary data, and console/network hygiene |
| `impeccable` † | Frontend/web design, the original this adapts |
| `design-system` † | Establishing a coherent visual language in a codebase |

## Judgment and meta

| Skill | For |
|---|---|
| `using-tbaguette` | Force-injected at every session start: check the Atelier's own skills before every response, for the whole conversation |
| `orchestrating-work-end-to-end` | The spine the rest of the library hangs off: which of seven tracks a request is on, the envelope the run executes in, the phase order, the evidence that opens each gate, what a gate becomes when nobody is there to answer it, one run record that survives compaction. Multi-file: envelope dials, the express lane, full phase-to-skill routing index |
| `clairvoyance` | The one skill that questions the request rather than serving it — and now anything else that arrives with a frame: a plan, a decision, a number, a document, a project, the run itself. Eight directions and the tells that pick one, seven mechanical moves, and the routing that turns sight into a gate rather than into scope. Multi-file: the directions in full, the objects it can sweep, a catalogue of lenses borrowed from other disciplines with the seats they are looked from, `orbit` for the whole project from above, a seat in each of the seven tracks, and the sweep run on its own creation and on its own enlargement |
| `calibrating-confidence` | Marking verified vs inferred vs assumed; false precision; saying you don't know |
| `estimating-effort` | Reference classes, ranges over points, the planning fallacy |
| `deciding-reversibility` | One-way vs two-way doors; matching decision cost to decision weight |
| `steelmanning-alternatives` | Escaping first-idea lock-in; recommending rather than surveying |
| `managing-scope-drift` | Necessary vs adjacent vs discovered work; silent widening and narrowing |
| `revalidating-decisions` | Separating a decision's principle from its premise; which premises expire with no commit; overturning an old call on evidence |
| `reading-specifications` | Turning ambiguous prose into testable requirements |
| `triaging-issues-and-reports` | Verifying bug reports and tickets against current code, checking duplicates, isolating minimal repros, and classifying outcomes cleanly |
| `scoping-before-building` | Turning an idea into an approved design before any code; one clarifying question at a time |

## Planning and delegation

| Skill | For |
|---|---|
| `structuring-an-implementation-plan` | Turning a settled spec into bite-sized, placeholder-free tasks |
| `working-a-plan-task-by-task` | Executing an already-written plan inline, in the current session |
| `delegating-tasks-with-review-gates` | Fresh subagent per task, gated by a two-stage review, with a bounded fix loop |
| `fanning-out-independent-work` | Telling genuine independence from work that only looks independent; avoiding collisions |
| `deliberating-with-isolated-critics` | Independent parallel critics with orthogonal lenses or distinct model families, preventing anchoring bias and synthesizing on evidence |
| `routing-around-capability-gaps` | When this model or harness can't do it: surveying what else is on the machine, deterministic tools before a second model, consent before data crosses a provider |
| `bounding-autonomous-work` | Work that finishes before anyone reads it: substituting each gate rather than skipping it, four pre-committed stop conditions, the actions no confidence licenses without a human |
| `designing-verifiable-goals` | A goal handed to a run that iterates on its own: the check it climbs as the real goal, a held-out slice, a second objective stacked as a constraint, what a judged proxy gets optimized into, and keeping the climb fed |
| `checkpointing-long-runs` | Work that outlives the context holding it: what to write and when, the seams worth a checkpoint, re-reading rather than recalling, the brief a successor can act on |

## Reading code

| Skill | For |
|---|---|
| `orienting-in-unfamiliar-code` | The first pass through a codebase nobody present wrote |
| `inheriting-legacy-conventions` | Separating living house conventions from historical fossils before adding code to an established repo |
| `tracing-data-flow` | Following one value from source to sink |
| `code-archaeology` | Recovering intent from history: blame, bisect, pickaxe, reverts |
| `recovering-agent-context` | What prior AI sessions across every tool already learned here — transcripts, instruction files, dead ends already paid for |
| `mapping-dependencies` | The real graph; cycles, layering, blast radius |
| `finding-the-seam` | Where to make a change so the blast radius is smallest |
| `naming-things` | Names as the cheapest documentation and the costliest to change late |

## Landing changes

| Skill | For |
|---|---|
| `atomic-commits` | One logical change per commit; splitting a grown working tree |
| `writing-commit-messages` | The subject line as an index entry for a future bisector |
| `incremental-migration` | Strangler fig, expand–migrate–contract, never big-bang |
| `refactoring-safely` | Behavior preservation; refactor vs rewrite |
| `judging-duplication` | What would notice if these stopped differing; duplication as contract vs debt; the rule of three |
| `deleting-code` | Proving code is dead; deprecation with a deadline |
| `feature-flagging` | The four flag types, flag debt, combinatorics |
| `resolving-merge-conflicts` | Resolving by intent; semantic conflicts that never conflict textually |
| `isolating-work-with-worktrees` | Judging whether isolation is worth its cost; native isolated-workspace tool vs. a manual git worktree |
| `landing-a-finished-branch` | Merge, rebase, or squash, and what each does to history; branch and worktree cleanup |

## Testing

| Skill | For |
|---|---|
| `designing-test-data` | Builders over fixtures; the one-obvious-difference rule |
| `auditing-new-input-categories` | A new category vs. a new instance; why prior categories' green tests are not evidence; sourcing known trouble spots from expert knowledge |
| `property-based-testing` | Invariants, generators, shrinking |
| `testing-the-untestable` | Time, randomness, network, filesystem, identifiers, concurrency |
| `flaky-test-triage` | The cause taxonomy; quarantine with an expiry; why retry is not a fix |
| `regression-test-from-bug` | Fail first, name the test after the defect |
| `characterization-testing` | Pinning legacy behavior before changing it |
| `choosing-test-scope` | Unit, integration, contract, end-to-end — and what only each catches |
| `grounding-test-doubles` | Fixture provenance; capture over compose; one live test per integration; unrecognized shapes must raise |
| `writing-the-failing-test-first` | The red-green-refactor cycle itself — failing test first, minimal code, refactor on green |
| `guarding-cross-module-regressions` | Mapping compile-time and runtime consumers across modules, auditing wildcard branches, and proving shared changes do not break sibling packages |
| `evaluating-llm-output` | Output a model produced: reading real outputs before choosing a metric, one pass/fail check per failure, measuring a model judge against human labels, a pass rate reported with its uncertainty |
| `testing-skill-compliance` | Testing agent skills and routing rules against direct, holdout paraphrase, and negative control corpora plus baseline behavioral trials |

## Debugging and performance

| Skill | For |
|---|---|
| `reproducing-bugs` | Report to on-demand failure; minimal reproductions |
| `bisecting-failures` | Binary search over commits, input, config, versions |
| `reading-stack-traces` | Which frame identifies the defect; traces that lie |
| `debugging-concurrency` | Races, deadlocks, heisenbugs, happens-before reasoning |
| `observing-production-safely` | Diagnosing live systems without becoming the incident |
| `performance-profiling` | Baselines, percentiles, flame graphs, benchmark traps |
| `reconciling-divergent-metrics` | Diagnosing why two dashboards, queries, or reports disagree across time window, grain, exclusions, denominator, join fan-out, lag, and sampling |
| `finding-resource-leaks` | Growth over time; retention vs allocation; error-path leaks |
| `diagnosing-before-fixing` | The general hypothesis-driven loop; tracing a symptom back to where it actually originates |
| `responding-to-incidents` | Something is broken now: mitigating before diagnosing, preserving the evidence the mitigation would destroy, holding all three roles alone, handing back once users are safe |

## Designing systems

| Skill | For |
|---|---|
| `designing-apis` | The interface as the part you cannot change later |
| `designing-boundary-contracts` | Single-source schemas, absent vs null semantics, stable error envelopes, and shared-fixture contract verification across runtime boundaries |
| `modeling-errors` | Classifying failure before choosing a mechanism |
| `designing-for-idempotency` | At-least-once everywhere; idempotency keys and dedup windows |
| `choosing-concurrency-model` | Picking by workload shape, not by fashion |
| `modeling-state-machines` | Replacing boolean soup; illegal states unrepresentable |
| `drawing-boundaries` | Coupling and cohesion; when not to split |
| `caching-strategy` | Correctness traded for latency; invalidation and stampedes |
| `schema-evolution` | Changing a contract already in production |
| `data-migrations` | Backfills that are batched, resumable, and verified |
| `configuration-management` | Config vs code vs secret; fail fast at startup |
| `instrumenting-for-observability` | Deciding what to emit before the incident |
| `rate-limiting-and-backpressure` | Shedding vs queueing vs slowing down; retry storms |
| `tracking-data-provenance` | Observed vs imported vs inferred vs defaulted; confidence laundering; one write path per provenance |
| `keeping-copies-in-sync` | A fact recorded in more than one place; generate over copy, and check over trust |
| `building-llm-features` | Code that calls a model at runtime: a pinned model with a retirement date, prompts as versioned code, refusal and truncation as outcomes, output as untrusted input, budgets, and a fallback that must pass the same evals |
| `engineering-ml-pipelines` | Point-in-time feature integrity, eliminating temporal and group data leakage, train/serve parity, simple baselines, and shadow/canary rollouts |

## Security (defensive)

| Skill | For |
|---|---|
| `threat-modeling` | A model that fits in a design review |
| `handling-untrusted-input` | Parse don't validate; the injection family as one bug |
| `validating-numeric-input` | NaN and infinity defeating every comparison; overflow, precision loss, locale ambiguity |
| `secrets-hygiene` | Where secrets must never be; revoke-then-rotate |
| `redacting-sensitive-output` | A replacement that quotes the match; allowlist fields over denylist patterns; assert the input is gone |
| `auditing-dependencies` | Code you ship and did not review; triage by reachability |
| `least-privilege-design` | Default deny; blast radius as the design metric |
| `hardening-agent-runtimes` | Process isolation, stripped env inheritance, authenticated loopback listeners, IP-level egress checks, and fail-closed runtime guardrails |
| `auditing-agent-configurations` | Auditing hook scripts, MCP declarations, permission allowlists, concealed Unicode, and instruction bloat across agent harnesses |
| `auditing-web-perimeters` | Verifying TLS, CSP, CORS, cookies, CSRF, reverse-proxy headers, upload isolation, and edge rate limits on live responses |
| `sanitizing-for-open-source` | Full-history secret and path scrubbing, license compliance, and stranger-machine verification before flipping a repo public |

## Finishing and proving

| Skill | For |
|---|---|
| `finishing-what-you-started` | The near side of the finish line: an acceptance ledger written before the work, checks watched failing first, numbers re-measured at report time |
| `confirming-before-claiming-done` | Evidence before claiming done — running the check that proves it, not trusting a stale run or a subagent's report |
| `auditing-production-readiness` | Eight-pillar pre-launch go/no-go audit across artifact integrity, security perimeter, rollback drills, resilience, alerting, config parity, capacity, and runbooks |
| `verifying-perceptual-output` | Inspecting rendered UI, 3D scenes, animation, audio/TTS, and generated media directly — side-by-side target matching, constraint checklists, real device/audio environment checks |
| `red-teaming-your-own-work` | A bounded adversarial pass before handing work off |
| `karen-and-the-manager` | Persona-forced finishing pass: never-satisfied critique, then a triage pass on it. Invoke right after `knowing-when-to-stop` |
| `knowing-when-to-stop` | Diminishing returns, gold-plating, bounded passes, explicit handoff |
| `offering-the-next-move` | Closing a run with the next move already assembled: options harvested from the ledger and the record rather than invented, ranked, and recommended |
| `handing-a-step-to-a-person` | Before giving a person part of the work: whether it is really theirs, whether they already said yes, and whether it can be done from where they are |

## Communicating

| Skill | For |
|---|---|
| `writing-durable-docs` | The four doc types; documenting why; deleting stale docs |
| `writing-agent-instructions` | AGENTS.md, CLAUDE.md, rules files and skills: the test a line must pass, rules moved into tools that enforce them, a map rather than an encyclopedia, descriptions as triggers, testing against a run without it |
| `writing-adrs` | Recording a decision so a future reader can tell if it still applies |
| `writing-release-notes` | Written for the person deciding whether to upgrade |
| `writing-postmortems` | Blameless in mechanism; contributing factors over root cause |
| `reviewing-code-deeply` | Reviewing in priority order; finding what is absent |
| `explaining-technical-work` | Conclusion first; altitude chosen by what the reader will do |
| `crouton` | Terse on purpose: what really costs tokens, which words survive any cut, where compression stops |
| `taking-an-aside` | Answer a quick side question in one turn with zero side effects and resume the interrupted step cleanly |
| `handing-off-for-review` | What a reviewer needs up front; when a request is premature |
| `verifying-review-feedback` | Verifying feedback before acting on it; fix vs. pushback vs. clarifying question |

## Environment and tooling

| Skill | For |
|---|---|
| `portable-shell-scripting` | Quoting, `set -e` exemptions, GNU vs BSD, when to stop using shell |
| `reproducible-environments` | The "works on my machine" taxonomy; verifying by building twice |
| `designing-ci-pipelines` | Cost-to-signal ordering; cache correctness; required vs advisory |
| `upgrading-dependencies` | Routine and cheap, or one forced upgrade during an incident |
| `keeping-tbaguette-current` | Checks the installed Atelier plugin against the published repo, updates it if it can fast-forward cleanly, keeps a local changelog |
| `tending-tbaguette` | Capturing a project-agnostic lesson while it is still in the transcript, and contributing it back as a pull request |
| `automating-repetition` | When a manual sequence should become a tool, and when it should not |
| `play-console` † | Google Play Console workflows |
