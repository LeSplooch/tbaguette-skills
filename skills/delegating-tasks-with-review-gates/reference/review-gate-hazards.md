# Why review gates are structural, approval binding, and gate throughput

Moved verbatim from `SKILL.md` so the dispatch procedure, model selection, two-stage review, fix loop, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap).

## Why the gate below is structural, and what that means when you want to skip it

The row above is about a run that was cut off. The more expensive case is a run that finished, checked its own work, and reported DONE about something it did not do — and the useful thing to know about it is that it does not respond to instructing the delegate more firmly.

What moves it is whether anything **other than the delegate** can observe the end state. Where the delegate's own account is the only channel, a substantial share of its failures come back labelled as successes; where a second party can look at the result independently, that share drops sharply. The effect is much larger than the difference between a careful delegate and a sloppy one, and there is no sign of it shrinking as delegates improve. That is the whole reason the two-stage review below is written as a *fresh reviewer against the diff* rather than as a stronger instruction to self-review: the gate is doing structural work, not diligence work, and trimming it to save a round removes the only mechanism here that is known to move the number.

So when the gate is inconvenient, the substitution to refuse is "have the implementer check more carefully". The substitution to reach for is any other observer of the same end state — a test the work must actually make pass, an artifact someone else inspects, a system whose state visibly changed.

One forensic tell is worth carrying into the review itself, because it is cheap and the existing dispatch-record check does not cover it. Judging a completion claim by how it is *written* is close to guessing: assurance is a property of prose and varies independently of whether the work happened, so a confident report reads better than a truthful one. What separates them sits on a different channel. **A false completion is characteristically a record of looking — reads, searches, inspections — with nothing in it that could have caused the effect being claimed.** Before weighing the summary, find the actions in the trace that changed something. A run claiming a fix with no write, no commit, and no command that mutates has answered the question already.

## An approval that does not name what it approved is a bearer token

A gate split across two exchanges — approve here, act there — has to carry the approval between them, and the carrier travels through the very party the gate exists to constrain. That part is unavoidable. What is avoidable is a carrier recording only *that* approval happened.

The actor here is you, holding a person's yes — not a delegate holding a clearance, which is `bounding-autonomous-work`'s territory and not this skill's. It bites at the places *Decide, don't stall* already stops to ask: an irreversible or destructive operation, a push to a shared branch, a merge, a publish. An approval reduced to a flag is a bearer credential for the next one of those, of any shape. A plan approved in one turn is executed in another after the plan moved; a resumed run presents an approval obtained before the parameters it now holds. Nothing has to be adversarial for this to bite — the ordinary case is a run that sincerely believes it is still doing the approved thing.

So the load-bearing content of an approval is **a digest of what was approved** — the actual parameters, paths, or diff, never a description of them — scoped by something that can go stale on its own. The base commit the dispatch record already names does that job: when it moves, the approval is spent. At the point of action, re-read the digest and compare it field by field against what you are about to do, rather than acting on what the session currently believes those fields are. A mismatch stops the operation.

`checkpointing-long-runs` names the version that crosses a context boundary: a verdict recorded against a role rather than against content re-binds on restore to whatever now occupies that role. Same defect, different transport.

## A gate has a throughput, past which a yes carries no information

Most gates above are answered by a dispatched reviewer, and what those cost is tokens and turns — the model-choice section already prices them. A few are answered by a *person*: the list in *Decide, don't stall*, plus every approval this skill asks you to carry. Those are a different resource, and the one that is never budgeted. An oversight gate answered by a human is a channel with a finite capacity, and a design raising one wherever a stop *might* help is not being careful — it is overdrawing the account the gates that matter are also drawn against.

Three effects compound, and the middle one is the counter-intuitive half:

- Past some rate, an approver stops evaluating and starts pattern-matching. The reading is not skipped deliberately — the answer simply arrives before the reading does, and it is almost always yes, because it almost always should be.
- **The better the delegate performs, the less scrutiny each approval receives.** A long run of correct proposals is exactly what trains the reflex, so the rare wrong one arrives at the moment of least attention. Reliability does not make oversight cheaper; it makes it weaker, and it does so silently.
- The costs are asymmetric in the wrong direction. Approving costs a keystroke, and rejecting costs a conversation, a delay, and being the person who slowed it down. That gradient does not need anyone to be careless to bend the outcomes.

The failure is invisible from inside, because a saturated gate and a healthy one produce the same artifact — a run of approvals. Nothing distinguishes an approver who read forty diffs from one who acknowledged forty, and neither the log nor the delegate can tell them apart.

So spend the budget deliberately:

- **Stratify by blast radius, not by felt uncertainty.** Uncertainty is the delegate's own estimate and it is the thing under test. What is irreversible, outward-facing, or expensive is a property of the action, and it is the honest axis to gate on.
- **Ask once per coherent change, not once per fragment.** Eleven prompts about one decision get acknowledged eleven times; the decision gets read once. *Dispatch the implementer* already applies this to the same small edit repeated across files — one dispatch, reviewed as a single diff — and the reason there is the reason here. Note the boundary: the per-task gate above is deliberately one review per task, and it is exempt because a machine answers it. Fragmenting is only free where nobody is paying attention for it.
- **The checkable rule: if you cannot say what a *no* would change, it is not a gate.** It is a notification wearing a gate's interface, and it is spending the same attention. Turn it into a line in the report.
