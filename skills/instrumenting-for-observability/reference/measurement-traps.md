# Instrumentation and measurement traps

Moved verbatim from `SKILL.md` so the signal taxonomy, cardinality rules, SLIs, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap).

## Measure what a component consumed, not that it ran

Almost every counter answers *did this execute*. Very few answer *did it have anything to work with*, and those two diverge silently in one whole family of components: anything that learns, tunes, calibrates, adapts, scores, or ranks against accumulated outcomes.

A component like that reads a ground-truth source — realized results, labelled outcomes, completed actions. When the source is empty, because it was never populated or because the path that fills it has never once fired, the component does not fail. **Aggregates over an empty set are well defined.** Sums are zero, means return whatever the guard returns, a fitness function produces defined values over no candidates, and a generation counter advances on schedule. So the thing runs, emits its metrics, advances its bookkeeping, and looks productive from every dashboard and log line in the system. This is the same emptiness that makes a test assertion vacuous in `writing-the-failing-test-first` — an empty collection makes a computation succeed loudly rather than fail — arriving here as a metric instead of a green test.

The output is where the damage is. On an empty sample the component degrades to its prior, and priors are chosen to look *neutral* rather than to look *absent* — a middling score, a default weight, an even distribution. So the failure presents as a confident, plausible, unremarkable number rather than as an error, and nothing anywhere distinguishes "calibrated from zero observations" from "calibrated from ten thousand."

Two things follow, and both are instrumentation decisions rather than modelling ones:

- **Emit input volume and input age as signals in their own right**, next to the activity counter and never folded into it. "Ran 4,000 times" and "had 0 rows to read" are both true, and only the second one is news.
- **Carry the sample size to the point of use.** A consumer that receives a score without an *n* cannot tell a measurement from a default, and will render it identically either way — which is how a number nobody measured ends up in a UI presented as a learned value.

Then let the component refuse. A floor below which it declines to run and says why is better than fitting noise, and it converts a silent wrong answer into a visible abstention. Distinguishing the two reasons for an empty input matters as well: *no data yet* is a legitimate cold start that should idle and announce itself, while *the source is broken* should alarm. A volume counter that never leaves zero past a startup window is the discriminator between them, and it only exists if someone emitted it.

**The same emptiness turns a gate into a permanent silent refusal.** The section above is about a component that *computes*; the harder case is one that *decides*. A rule treating missing data as disqualifying is correct in isolation, and refusing on absence is often the right call — but if one of its inputs has no source in the environment it was deployed to, it does not reject some things. It rejects everything, always, for absence rather than for any measurement. Nothing errors, nothing is logged, and there is nothing to investigate, because the output is an empty stream and that is exactly what a strict rule in a quiet period looks like from outside. Unlike a cold start it cannot resolve by waiting, so it can run in that state indefinitely.

The instrumentation that separates them is one field. A gate has to record **which clause rejected**, and the clauses have to fall into two buckets that are never summed: rejected because something was measured and failed, versus rejected because nothing was measured. The first is the gate working. The second is a data-supply failure wearing the gate's uniform, and it becomes visible the moment it accounts for every rejection and keeps doing so.

Write the alarm on that narrowly or it will be trained away. A strict rule can legitimately refuse everything it sees for a long stretch, and an alarm on the rejection *rate* fires during exactly those stretches, gets dismissed, and gets dismissed again on the day it finally means something. Fire on the absence bucket becoming categorical — never on the rate, and never on emptiness alone.

## A default is neutral in your type, and extreme on someone else's scale

`Measure what a component consumed` says priors get chosen to look neutral, and that is the producer's view of them. `false`, `0`, an empty list and a null are all unremarkable *as values* — they are what a type hands you when you ask for nothing in particular. The consumer does not receive a type. It receives a position on a scale it owns, and a value that was neutral where it was written routinely lands at one end of that scale, stated with exactly the confidence of a real measurement.

Three shapes, one mistake:

- A count defaulted to zero, rendered downstream as "0 mentions, 0 replies". That is not a neutral reading, it is the most negative reading available on that scale, manufactured out of an absent measurement.
- A cost or token counter that reads the wrong stream and reports zero. Zero does not read as *not measured*; it reads as *free*, which is the most expensive wrong answer available for a number whose only job is to warn.
- A capability flag defaulted to `false` to be safe, where `false` downstream does not narrow the options — it deletes one. The conservative-looking default is the one that silently removes a whole branch, and the loud default is `true`.

So the question at the point you write the fallback is not whether the value looks neutral in the type. It is **where this value lands on the scale of whoever reads it, and which direction fails loudly there.** An extreme value is not the same as an implausible one, and that is what makes this hard to see: *0 mentions* sits at the end of the scale and reads as an ordinary quiet week. So given two defaults, take the one that produces an answer somebody will query over the one that produces an answer somebody will act on.

The durable fix is upstream of the choice — make absence representable so nobody has to pick a direction, which `tracing-data-flow` owns. This section is for when the type is already fixed and somebody has to pick anyway.

## Record the outcome where the outcome is known

A metric gets placed where it is easy to write rather than where the thing it names becomes true, and the gap between those two points is where a whole class of failure hides. `Measure what a component consumed` is the same mistake at the other end — a counter that cannot see its input; this one cannot see its ending.

Success is recorded at the point a request is *accepted* — a status chosen, a header written, a job enqueued, a handler returning — because that is where the code has a natural fork and where the value is to hand. For anything that finishes later than that moment, the counter measures admission and reports completion. Streamed and proxied responses are the clearest case: once the status line is on the wire it cannot be retracted, so a failure in the body has no way to become an error the caller can read, and the success was tallied seconds before the failure happened. A queue publish counted as delivery and a fire-and-forget spawn counted as an execution are the same shape.

What makes this worth separating from an ordinary gap in coverage is the direction of the error. An event that is never counted leaves a hole, and a hole invites someone to look. An event counted as its own opposite produces a **clean** number over a broken period, and nothing about a zero prompts an investigation. Missing data is a question; wrong data is an answer.

Three consequences, all of them placement decisions rather than modelling ones:

- **Name the instant.** For each terminal counter, say out loud when it fires and when the work it names actually finishes. If those are two different sentences, the counter is in the wrong place.
- **Where the work outlives its status, instrument the end of the work** — wrap the stream, the body, the async completion, and count there.
- **Count a late failure as its own thing, not only as a failure.** The remedies differ: an error before the response is a status the caller can retry on, and one after it is invisible on both sides. Folding them together loses the distinction that would tell an operator which they have.

When the ending genuinely cannot be observed from where the counter lives, that is a finding rather than a dead end, and the fix is naming: a metric called *accepted* or *admitted* claims what it can prove, where one called *served* or *completed* implies an ending nobody watched. Renaming it is cheap and it stops the number being read as something it is not.

The tell that this is already happening is a success rate nobody can reconcile with what users report, sitting beside a failure count that stays at zero through incidents. A failure counter that has never once incremented is not evidence of reliability; it is evidence that nothing increments it.

## A rate's denominator must match its numerator's phase

A computed rate — X per second — divides a count by a duration, and the magnitude alone cannot tell you whether that duration is the right one. Where the operation being rated has more than one phase, and only some of them produce the counted units, a duration that spans all of them dilutes the rate by time the numerator was never accruing during: a transfer rate diluted by connection setup, a decode rate diluted by a one-time load, a frames-per-second figure diluted by a splash screen. The result still looks like a real number — often a disappointing but believable one — rather than an obviously broken one, which is what makes it survive a glance.

Name which phase's duration is the denominator, and confirm the numerator's units were only produced during that phase. Where the fine-grained window was not observed separately, decline to report a rate at all rather than falling back to the whole-call total — the fallback silently reintroduces the same dilution it was meant to avoid.

## A log tailer must treat a shrunken file as a new file

A process that polls a log file by re-opening it and seeking to the last-read byte offset assumes the file only ever grows. The moment whatever produces it can rotate — renamed away, a fresh file started at the same path — that assumption breaks silently: the file at that path is now shorter than the stale offset, the tailer reads that as "nothing new yet," and everything written between the rotation and the next poll is lost with no error anywhere.

Detect rotation explicitly — the file is shorter than the last offset, or its underlying identity changed (inode, creation time, or whatever the platform exposes in their place) — and on detection, reopen and read from byte zero rather than seeking to the stale offset. A byte offset alone is never enough state to track across re-opens; real log-shipping tools carry follow-by-name logic for exactly this reason.

## A report's account of its own basis must be computed live

A generated report often narrates itself — a sentence naming which data source fed it, what setting was in effect, what window it covers. Write that sentence once, whether as a literal template or a hardcoded string inline in the generator, and every report the system produces afterward goes on describing itself with whatever was true at that moment, long after the real configuration changed. Nothing about this fails loudly: the report still renders, the numbers in it can still be correct, and only the prose *about* the numbers is wrong — which is exactly why it survives unnoticed. In the one case this was traced, the drift ran in the direction that understated what the report actually covered, because a limit had since been raised and nothing rewrote the sentence describing it; there is no general law that it must run that way, only that a description authored once has no way to notice the world moved.

The report's account of its own basis is a value like any other value in this file, and a value computed once and never refreshed is the same failure this whole file names under different names elsewhere: derive it from the live resolved state at the moment the report runs, never from a string chosen once and left behind.
