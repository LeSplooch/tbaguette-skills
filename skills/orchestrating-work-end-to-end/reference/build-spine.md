# Envelopes, build spine, durable artifacts, resuming, backward routing, and mid-run changes

Moved verbatim from `SKILL.md` so the track selector, floor, specialist hooks, run record template, commands, Refuse rules, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap). Read alongside `reference/envelopes.md`, `reference/express.md`, and `reference/phase-routing.md`.

## Then name the envelope

The track is only half the route. Every gate below is answered by someone, at some size, against something that can or cannot be undone, in a tree that may have another writer in it — and the spine is written for exactly one setting of those: a human replying within a turn or two, a change worth eight phases, a mistake that can be walked back, one writer. Each of those is load-bearing on a gate, none of them is stated, and a default that is usually right is a default nobody notices being wrong.

Read all five dials, say them out loud alongside the track, and put them on the run record's first line. [reference/envelopes.md](reference/envelopes.md) has how to read each one, what each changes, and which combinations carry a rule that no single dial carries alone.

| Dial | Values | Decides |
|---|---|---|
| **Presence** | paired · async · autonomous · unattended | Who answers a gate |
| **Amplitude** | express · standard · campaign | How much run the work is worth |
| **Blast radius** | sandbox · repo · live | What a wrong turn costs |
| **Crew** | solo · fanned · shared tree | Who else is writing to this tree, driving a shared instrument, or holding the same request |
| **Register** | trimmed · clipped · telegraphic | What the run spends reading it and saying it |

Four settings route somewhere specific, before the first action rather than after:

- `autonomous` or `unattended` → `bounding-autonomous-work`. Every gate that was a question becomes a written self-answer carrying a stop condition, and the door bound stands in every envelope.
- `express` → [reference/express.md](reference/express.md). Four beats rather than eight, behind entry conditions that get checked rather than hoped.
- `campaign` → `checkpointing-long-runs`. The record stops being scaffolding and becomes the run's only memory.
- any register → `crouton`. It binds what the run *pulls in*, not only what it writes, and that is the half with the money in it: every turn re-sends the conversation, so a file read costs roughly three times its own size. Enough of it to act on without opening that skill — read the range rather than the file, outline anything long before opening it, cap what a command can hand back (`| head`, `--stat`, `-q`), never re-read what is already in context, and say the background once. Read here, because by phase 8 every read has already been paid for.

Amplitude obeys the same rule as the track and for the same reason: **it only ratchets up**. Express promotes to standard the instant an entry condition turns out false; standard promotes to campaign the instant the context holding the run gets close to full. Nothing demotes on your own judgment, because the judgment that says "this got smaller" is made by the part of the run that most wants to be finished.

### And set the register in the same breath

The track says which phases run and the envelope says who answers their gates. Neither says what the run **spends** getting there, and the spine's unstated default is the most expensive setting available: pull the whole file, narrate the call, restate the background, close each phase with a summary of what the reader just watched happen. A Build run charges that eight times, and every track reusing the spine charges it again.

Register is read *here*, beside the other four, rather than at phase 8 when the report is written and every read has already been paid for. `crouton`'s own ordering is the reason: prose is the smallest of the four spends it names, and the three above it — whole files pulled into context, tool calls fired on a guess, background re-pasted each phase — are the ones that multiply by phase count. Tightening the closing summary while re-reading the same file at every boundary changes the run's accent, not its cost.

Three things here sit outside it, per that skill's own gate, and shortening any of them is a defect rather than a saving: **the run record** — ledger, phase log, rulings — and **every artifact phase 8 lands**, because both are read by someone who was not here; and **any warning before something irreversible**, which the door bound already requires in full. Compress the run, never the record, and never the warning.

### A gate whose answerer is missing is substituted, not skipped

This is the single most common way an unsupervised run goes wrong, and it never looks like a shortcut at the time. A question gets asked, nothing answers it, and the run continues — having quietly settled the question itself, without recording that it did. Six hours of competent work then rest on an answer nobody chose.

`bounding-autonomous-work` owns the substitutions in full. The shape of all of them: the gate keeps its job and changes its mechanism. An approval becomes a written design carrying the approach that lost, a reversibility bound, and a stop condition that fires if it turns out wrong. A clarifying question becomes an answer taken from the code, or a ruling naming the reading that lost — never a fact. A second pair of eyes becomes `red-teaming-your-own-work` and `karen-and-the-manager` run as hard gates rather than as a courtesy.

One gate has no substitute in any envelope: **an irreversible action gets a human.** An autonomous run may prepare it completely and may not take it. Reaching that point is not the run failing — it is the run ending correctly, with one step left for someone who can own it.

## The build spine

Each phase names what lets you in, who owns it, and the evidence that opens the next gate. The evidence column is the point: a phase ends when something outside your own confidence says it did.

| # | Phase | Enter when | Owner skill | Gate — what opens the next phase |
|---|---|---|---|---|
| 1 | Frame | The request has arrived | `scoping-before-building`, `finishing-what-you-started` | Track and envelope said out loud; the acceptance ledger exists as a file, each line derived from the request's own words and watched failing once |
| 2 | Design | The work is understood well enough to propose a shape | `clairvoyance`, then `scoping-before-building` | An explicit yes from your human partner. Architectural work has a written spec; bounded work has a few sentences in chat. The gate itself never shrinks — with nobody there to say yes it is substituted, per `bounding-autonomous-work`, not skipped |
| 3 | Isolate | The design is approved | `isolating-work-with-worktrees` | Work is off the shared trunk, and the test suite was run once, before any change, so the baseline is measured rather than assumed |
| 4 | Plan | An approved design exists and the work is more than a couple of tasks | `structuring-an-implementation-plan` | Every task bite-sized, individually verifiable, no placeholders, `- [ ]` on each |
| 5 | Implement | A plan exists, or the change is small enough not to need one | `delegating-tasks-with-review-gates`, `working-a-plan-task-by-task`, `fanning-out-independent-work` | Every task closed with its own verification actually run — `writing-the-failing-test-first` governs the order inside each task |
| 6 | Review | Every task is closed | `handing-off-for-review`, `reviewing-code-deeply`, `verifying-review-feedback` | Every finding fixed, refuted with a reason, or parked with a ruling. None dropped in silence |
| 7 | Prove | The tree is believed finished | `confirming-before-claiming-done`, `finishing-what-you-started` | Every acceptance line carries evidence measured *now*, not recalled. Surrendered lines are marked surrendered, not deleted. Findings parked at phase 6 are triaged here, not inherited in silence |
| 8 | Land | The proof holds | `landing-a-finished-branch`, `atomic-commits`, `writing-commit-messages`, `offering-the-next-move` | The branch is where it belongs, the workspace is cleaned up, anything left undone is named to whoever owns it next, and the run closes by offering the next move as a choice rather than describing it in a paragraph |

Phases 6 and 7 are separate on purpose, and collapsing them is the most common way a run ends badly. Review asks whether the work is any good. Prove asks whether the thing that was actually asked for is actually there. A clean review of the wrong deliverable passes phase 6 every time.

Phase 2's owner column gained a skill in front of it, and the order is the point. Everything in this spine executes the request; nothing in it asks whether the request is the right one, and the frame that decides that arrives in the first message and is never named again. `clairvoyance` is the one move that looks outward instead of forward, and the frame-to-design boundary is where it is nearly free — a reframe costs a paragraph there, the plan at phase 4, and the implementation at phase 6, which is why a brilliant reframe at review is usually declined and should be. It has a seat in every track below, different in each and twice a prohibition. What it produces is sight, never work: every observation routes back to a gate, into the ledger, into the record for `offering-the-next-move`, or to a discard with a reason — and `managing-scope-drift` still governs everything it makes you want to do.

The other tracks reuse this spine rather than replacing it:

- **Diagnose** keeps phases 1 and 3 — a bug still gets a ledger and still gets off the trunk — and runs reproduce → locate → fix → pin in place of phases 2, 4, and 5, under `diagnosing-before-fixing`. It rejoins at phase 6. Its gate before any fix is a reproduction that fails on demand; its gate after is a regression test that failed before the fix and passes after (`regression-test-from-bug`). When the hypothesis list empties or a third fix does not hold, `clairvoyance` runs on the reproduction rather than on the patch: three correct fixes that did not hold are one wrong model applied three times, not three bad patches.
- **Respond** is the one track that does not open with a ledger — there is no request to derive one from. Its equivalent is the **impact statement**: who is affected, how badly, and whether it is growing, written in user terms, and the first gate is that the harm stopped rather than that it is understood. `responding-to-incidents` owns declare → assess → preserve → mitigate → stabilize, and inverts the usual order deliberately: mitigate before you diagnose. The moment users are safe it hands back to **Diagnose**, which picks up the spine normally. Its close-out is `writing-postmortems`, and skipping that because the cause turned out obvious in hindsight is how the same incident returns next quarter. `clairvoyance` has a seat here and it is a late one — never during mitigation, where a frame question is the "let me understand this properly first" red flag exactly, but at stabilize, on what the crude mitigation has now committed you to, and again in the postmortem, on whether an incident of this shape has been here before under another name.
- **Investigate** runs orient → gather → conclude → report. It reaches phase 8 only if it produced an artifact that has to land — a doc, an ADR, a spec. Its close-out gate is `calibrating-confidence`: every claim in the report marked verified, inferred, or assumed, with the unknowns named rather than smoothed over. Before the conclusion is written, `clairvoyance` asks whether the question commissioned is the question that matters — and both get answered, the second marked as inference, because substituting it for the first is not a reframe but a failure to answer.
- **Review** runs orient → cover → judge → deliver, under `handing-off-for-review` and `reviewing-code-deeply`. Its gate is **coverage of the diff**, not confidence in a conclusion: every changed file actually seen, and what is *absent* from the change weighed alongside what is in it — `clairvoyance`'s absence pass is how that second half gets found, since a diff cannot announce the caller nobody updated or the state nobody modelled. It ends at delivery rather than at landing, because the branch belongs to whoever wrote it, and `verifying-review-feedback` governs the return leg when the findings come back argued.
- **Author** runs frame the reader → gather → draft → verify → land. The phase that gets skipped is verify, every time: a document's claims are checked against the thing they describe, the same way code's are, rather than against the memory of it. `writing-durable-docs` decides what will still be true in a year, `explaining-technical-work` sets the altitude, and the specific form — `writing-adrs`, `writing-release-notes`, `writing-postmortems` — owns the shape. `clairvoyance` runs twice here, at *frame the reader* and again before verify: who else reads this, and what this document makes impossible to say later.
- **Change in place** opens with `clairvoyance` and then `deciding-reversibility` — in that order, because reversibility is a question about a chosen operation and asking it first quietly accepts that the operation is the right one, when the cheapest migration is the one that does not happen because the thing can be deleted. A one-way door is then a different piece of work from a two-way one. It runs its own skill from the routing reference, and rejoins at phase 6. An upgrade or a migration is reviewed like any other diff; arriving with no new code of its own is not a reason to skip the seat.

### When there is no repository

Phases 3 and 8 name git — a worktree to isolate in, a branch to land. Plenty of real work has
neither: operations against a live system, reverse engineering, data analysis, research, an incident
on infrastructure nobody version-controls. The phases still apply. Only their instruments change.

**Isolate** means *the change cannot reach the thing you would be sorry to break*, and a worktree is
one implementation of that. Off-repo it is a copy, a snapshot, a scratch database, a staging host, an
exported archive — whatever makes the original recoverable. The other half of that gate travels
unchanged, and is the half more often dropped: **measure the baseline before touching anything.**
Where there is no suite, the baseline is whatever measurement the change is meant to move. Without
one, "it is better now" has nothing to be better than.

**Land** means *the artifact reached its durable home and the next person can find it* — the report
filed where someone will look, the configuration in the place that survives a rebuild, the finding
written into the record rather than left in a transcript that scrolls. The cleanup half is
unchanged too: the scratch copy removed or deliberately kept, and anything unfinished named to
whoever owns it next.

The failure this exists to prevent is the plausible one. A run reads two phases it cannot enter,
concludes the spine is for somebody else's kind of work, and abandons the track entirely — rather
than entering those phases and skipping them with a logged reason, which is what the phase log is
for. **A phase with no counterpart is skipped and recorded. It is never a reason to drop the
track.**

## The artifacts that outlive the run

The run record is scaffolding. A run also produces things meant to be read long
after the branch is gone, and the two get confused in one specific direction:
the durable artifact is maintained like scaffolding — written once, never
revisited — while the scaffolding is kept like an artifact, sitting in the repo
for a year because nobody decided it was finished.

| Artifact | Written at | Lifespan | Owner skill |
|---|---|---|---|
| Spec — what is being built and why this shape | Phase 2, before the yes | Outlives the branch | `scoping-before-building` writes it, `writing-durable-docs` decides what keeps |
| Plan — the tasks, in order | Phase 4 | Dies when its last box is ticked | `structuring-an-implementation-plan` |
| ADR — one decision, its forces, and what would reopen it | Whenever a decision gets made that a later reader will have to re-judge | Longest-lived thing here | `writing-adrs` |
| Run record / ledger | Phase 1, appended throughout | Dies with the run | `finishing-what-you-started` |

Three rules, and each exists because its absence has a recognisable symptom.

**One location, stated once.** "Where is the spec for X" must have an answer that
does not depend on who wrote it. Pick whichever directory the repository already
uses and put it there; the failure worth checking for first is a repository that
uses two, since design documents split across a served directory and an internal
one accumulate by whichever the author happened to know about, and the honest
answer to the question becomes "look in both". A phase-log line naming the path
is what makes the artifact findable from the run that produced it; a spec nobody
can locate was written for nobody.

**The artifact changes when the decision does.** Routing backward to phase 2
means the spec is now describing an approach that lost, and leaving it is worse
than never having written it: the next reader gets a confident description of the
wrong design, with no marker saying so. Update it in the same move that reopens
the phase, and say what changed rather than silently overwriting — the rejected
approach and the reason it was rejected are the parts `writing-adrs` says a future
reader most needs, and the parts most often deleted as obsolete.

**Decide what happens to the scaffolding at phase 8.** The plan and the run record
have done their job the moment the work lands. Deliberately delete them, or
deliberately keep them and say why; what is not allowed is leaving them because
nobody looked. A repository accumulating half-ticked plans from finished work is
one where nobody can tell an abandoned run from a completed one, which is exactly
the question `recovering-agent-context` will be asking six months from now.

Whichever way that goes, one thing precedes it. The record's surrendered lines and
its rulings are what `offering-the-next-move` harvests the run's closing choice from,
so the offer gets assembled while the record still exists. Tear it down first and
that choice is reconstructed from memory, which reliably yields the obvious next
step and nothing that was actually learned.

## Resume before you restart

Work arriving mid-flight gets the record read before anything else happens: the ledger file, the plan's checkboxes, `git log` on the branch. `recovering-agent-context` covers the wider sweep — other sessions, other agents, other tools that touched this repo and paid for dead ends you would otherwise pay for again.

Resuming means entering at the first phase whose gate is not yet met, not at the first phase. A run whose plan is written and whose tasks 1-3 are committed resumes at task 4, not at design. And a phase log whose last line is a task mid-fix-loop resumes inside that loop, not at the top of the task.

Resume the envelope too, and do not inherit it. The dials that were true when the record was written may not be true now — the human who was answering has gone, the tree has acquired a second writer, the small change is now a campaign. Re-read all four before entering the phase, the same way the track gets re-read.

## When a gate fails, route backward

A failed gate is information about which phase was wrong, and it is almost never the one currently open.

| What the failure says | Where it goes back to |
|---|---|
| A task cannot be implemented as written | Phase 4 — the plan, not the implementer |
| Review finds the approach wrong, not the code | Phase 2 — the design, the yes it was given under, and the spec that still describes the approach that lost |
| Proof finds an acceptance line nothing satisfies | Phase 4 or 5, depending on whether the plan omitted it or the work did |
| A finding indicts an already-closed task | The task that owns it, surfaced by name, with what has been built on top of it since |
| The request itself changed | Phase 1, and the ledger changes visibly rather than quietly |

Pushing forward through a failed gate is the failure mode this whole skill exists against. It always looks cheaper in the moment, because the cost lands on whichever phase is unlucky enough to be open when the problem finally becomes undeniable.

## When the envelope changes mid-run

The track rarely moves. The envelope moves constantly, usually without anyone noticing, and every one of these is a decision that belongs on the record.

| What you notice | The dial that moved | What the run does |
|---|---|---|
| The replies have stopped | presence: paired → async | Batch the open questions into one message; continue on everything that does not depend on the answers, park what does |
| You are about to answer your own question | presence: async → autonomous | Stop here. `bounding-autonomous-work` first — the substitutions and the stop conditions get written now, not at the end |
| The small change reached a second subsystem | amplitude: express → standard | Pick up the gates express skipped, design gate first |
| The context is filling and the work is not close to done | amplitude: standard → campaign | Write the record now, while the memory writing it is still good |
| `git log` grew with commits you did not make, or a stamp derived from HEAD changed between two builds | crew: solo → shared tree | Read what those commits carried before your next write. A second writer's `add -A` takes your files out of the tree, so the diff shrinks rather than growing, and this is the sign that shows first |
| You were asked to release or deploy, and the target already holds it, or a publish to it is in flight | radius: → live, crew: → shared tree | Read the target first: what is there, built from which commit. If it carries your change, the approval is satisfied rather than used. Verify that result, compare it with the steps a release is supposed to run, and do only what it skipped, because an outcome that arrived by another route says nothing about its companion steps |
| The next command pushes, deploys, sends, or writes real data | radius: → live | Re-read reversibility before that command, not after it |
| The diff shows files you never opened | crew: solo → shared tree | Nothing destructive, nothing stashed, nothing reset. Stage by hunk and re-read before writing |
| A device, profile, or box the run needs has a foreground you did not start | crew: solo → shared tree | Do not take it. Use the next-best evidence and name it on the deliverable; ask for the instrument when you actually need it |
| A peer session is working the same request | crew: solo → shared tree | Settle one owner by message before building further; the other reviews or stands down, and only one build reaches the target |
| The owner sets, tightens, lifts, or replaces a run-wide bound — a pause until told to continue, a cap on parallel agents, a spending ceiling | none of the five: a bound set from outside that all five now run inside | Append it to the rulings: the value, who set it, when, and what lifts it. Older lines stay as written; the new one names which it replaces. Say which running work it touches. If the owner meant it for sibling sessions too, tell each of them in the message that acknowledges it |
| Users started being affected while you investigated | track: diagnose → respond | The only upward track move that is urgent rather than procedural. Declare it out loud, then `responding-to-incidents` |

**A pause is lifted by what it names, not by the clock.** A pause set while a quota is exhausted ends when the owner says so, unless the ruling names another condition; the quota resetting is a fact about the quota, and a run that resumes at the reset has swapped its own condition for the owner's. The first line written on resuming says which ruling it resumed under. The newest ruling is the whole bound: a run still honouring a replaced one, or missing the newest, is working to a rule nobody holds.
