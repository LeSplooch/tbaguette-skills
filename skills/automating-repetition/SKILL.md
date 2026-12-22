---
name: automating-repetition
description: Use when a manual sequence repeats enough to script, a script is untrusted or half-succeeded, a scheduled job fails silently, a codemod edited the wrong region or nothing, or a risky manual step needs automation. Also when tracking fast-changing state, choosing polling intervals, avoiding unreviewable bulk diffs, handling recurring rules that defer to next run, or scheduling checks. Covers reporting-to-unattended ladders, measuring rules before arming, and watchers vs steps.
---

# Automating repetition

## Overview

Automation is a bet that a sequence will stay the same, paid up front and settled over years. The losing outcome is not a script that fails loudly; it is a script that quietly stops doing what its name promises while everyone keeps trusting it.

## When to use

- The same sequence of steps has been performed by hand more than once
- A step is destructive, irreversible, or has to happen in a strict order
- A tool exists but people still do the task manually, or wrote a second one
- A scheduled or unattended job failed and nobody noticed for days
- Automation stopped partway and left the system somewhere undocumented

Not for: work that belongs in the build pipeline itself (`designing-ci-pipelines`), making the script's own shell code robust (`portable-shell-scripting`), or making the underlying operation safe to repeat at the system level (`designing-for-idempotency`).

## When a sequence earns a tool

| Situation | Automate at | Reason |
|---|---|---|
| Destructive or irreversible: deletes data, touches production, moves money, grants access | 1st repetition | one mistyped argument costs more than the whole tool |
| Frequent, stable, low risk | 3rd repetition | the rule of three; by then the shape has stopped moving |
| Strict ordering, or long gaps between steps | 2nd repetition | the failure mode is memory, not skill |
| Onboarding or environment setup | when a second person needs it | prose instructions decay faster than code does |
| Unattended and scheduled | before first run, with monitoring | nobody is present to catch the failure |
| Shape changes every run | never | you would be encoding one instance of a guess |
| Run once, or under twice a year | never | a checklist costs a twentieth as much |
| The judgment is the deliverable | never | see the last section |

The rule of three is about learning the shape, not about accumulating effort. Automating on the first repetition is correct when the shape is already fixed by something external — a documented API, a published release process, a regulator's procedure — and wrong while you are still discovering what the steps are.

## Total cost, including the silent break

Cost is authorship, plus maintenance scaled by how fast the thing underneath moves, plus the probability of silent failure times the cost of not noticing.

The arithmetic people do covers only the first two terms: a task taking time T, run N times a year, against a script costing roughly 10T to write and 2T a year to maintain, breaks even near N ≥ 12 in year one. Automation over a stable interface stays near that estimate. Automation that scrapes a UI or parses another tool's human-readable output is a subscription, not a purchase, and routinely costs more per year than the manual task it replaced.

The third term is the one that decides, and it is the one nobody prices. A backup script that stopped working six months ago is worse than never having had one, because it also sold false confidence for six months. Anything that runs unattended needs a heartbeat or a dead-man's switch, because otherwise its failure mode is silence and silence looks exactly like success.

## Properties that make automation worth keeping

- **Discoverable.** It lives next to what it operates on, appears in one index or task runner, and is named for the outcome (`release`, `restore-snapshot`) rather than the mechanism. An undiscoverable script is worse than no script: the next person writes a second one, and now two divergent implementations both claim to be authoritative.
- **Self-describing.** Invoked with no arguments or with a help flag, it states what it does, what it will change, what it needs, and who owns it. A header comment carries the date it was last verified against reality.
- **Idempotent and resumable.** Each step checks before acting, a second run is a no-op, and a run after a partial failure completes the remainder. This matters most in exactly the situation where it is used most — after something has already gone wrong.
- **Preflight, then mutate.** Validate every precondition, credential, and input before the first write. A tool that dies halfway leaves a state nobody has documented, and the recovery is manual, improvised, and performed under stress.
- **Loud, not partial.** Exit non-zero, name the step that failed, state what the system's condition now is and what to run next. Never press on past an error to get most of it done: partial success is the worst available outcome because it looks like progress.
- **Observable.** Log what changed, not that it ran. A run that changed nothing when it should have changed something must be distinguishable from a legitimate no-op, or the tool will report success for years while doing nothing. `instrumenting-for-observability` generalises the same distinction: emitting input volume alongside the result is what separates "processed zero items" from "processed nothing because nothing arrived".

## Check before you act

The safe first version reports and changes nothing. Ship that, run it alongside the manual process for two to four weeks, and compare its proposed plan against what a person actually did. Two things are earned: the logic is validated before it can do harm, and the checking version has standalone value as a drift detector even if the acting version is never written.

Progress along this ladder deliberately: report only, then print a plan without applying it, then act with confirmation, then act unattended. Jumping straight to the last rung for anything destructive is the standard origin story of a cleanup job that deleted live data.

Where the trigger's inputs are **already recorded** — logs, transcripts, ticket history, a metrics
store — the two-to-four-week wait is avoidable, and skipping it is not a shortcut. Replay the record
and measure how often the proposed rule would have fired. A guard, alert, lint or hook that would
have gone off on a fifth of all occasions is furniture before it is ever armed, and furniture is
ignored, which is the same as absent while looking like coverage. That is knowable in seconds
against history, and only knowable after a month of watching without it.

Replay answers a second question the alongside-run answers slowly or not at all: **does the
condition separate anything?** A rule fires on cases meeting some test, and it is worth confirming
that the cases *not* meeting it exist at all. One measured example: a proposed check keyed on a
threshold, and replay showed every occasion above that threshold shared the outcome the check was
looking for — so the threshold was not selecting the interesting cases, it was selecting all of
them, and the discriminator distinguished nothing. Watching would eventually have shown a stream of
alerts; it would not have shown *why*.


## Some conditions arise on the world's schedule, not on yours

Everything above assumes the automation runs when you invoke it, or on a
schedule you chose. A whole class of checks cannot work that way, and the tell is
specific: the honest answer to *how often should this run* is **the moment it
happens**, and every interval you can actually name is a compromise between
noticing late and looking a thousand times for nothing.

Those are watchers, not steps. A watcher runs for the lifetime of the work and
reports when the condition occurs — a file changing, a line appearing in a log, an
external state flipping, a long job finishing. Reaching for a poll there is not a
cheaper version of the same thing; it converts a fact you could have been told
into a question you now have to keep asking, and it is the reason so many of these
end up either noisy or useless.

Two costs come with it, and both are the kind that arrive quietly.

- **A watcher is a process you now own, and its silence looks exactly like the
  good case.** This is the silent-scheduled-job failure with its last symptom
  removed: a job that stops running at least leaves a gap where its output used to
  be, and a watcher's correct output on a quiet day is nothing at all, so a dead
  one and a working one produce the same record. It needs a heartbeat, or some
  periodic assertion that it is still alive, or the thing it was watching for will
  happen unobserved and the afternoon will read as calm.
- **Its output arrives out of order with whatever you were doing.** A message
  that made sense at the moment it was written is being read by someone in the
  middle of something else, possibly hours later. It has to carry enough context to
  be actionable away from the moment that produced it — which of the things being
  watched, what changed, and what the reader is expected to do — because the
  surrounding state that would have disambiguated it is gone.

One substitute for a watcher is worth naming because it is the default and almost never checked: **asking a person to tell you when it happens.** It reads as the cheap option — no process to own, no heartbeat, no stale message — and it quietly imports the round trip as a sampling interval. A human observer can only report at the rate a conversation turns, so anything changing faster than a reply is invisible to them by construction. They see the transition; by the time the message is written the state has moved on. What arrives is not late information but information about a state that no longer exists, which is worse, because it reads as current.

The tell is in the shape of the request. "Tell me when X" is fine for something that holds still once it happens. For a transition that *passes* — a screen that flashes by, a window that is open for two seconds, a process that is briefly killable — the person is being asked to be an instrument with a latency floor nobody measured. Put a watcher on it, and leave the person the part only a person can do — which is the physical action, not the observation.

None of which argues for a watcher whenever one is possible. A poll is the right
answer whenever the condition changes slowly against how long you are willing to
wait — checked twice a day, a daily thing is not worth a process — and it fails
safe, because a poll that stops running stops producing the output you were
reading. Reach for a watcher when latency is the requirement rather than a
preference, and when nobody will be sitting there to ask again.

The ladder still applies inside the watcher: report first, act later, and measure
the firing rate against the record before arming anything.

## Before anyone trusts a watcher's silence

Asked to keep an eye on something, a run tends to reach for the most capable instrument it has: an agent on a timer, or itself. Most waits do not need a mind. Four things decide what to build.

- **A command, if a command can tell.** Does the host answer, has the file appeared, is the build finished, has the number crossed the line? An exit code answers those without a model, while an agent answers them with a full context every time. A loop run in the background through your ordinary shell tool, ending when the condition is true, does this under the permissions you already have. Keep an agent for the case where deciding takes judgment. Where it is available, the `watch` mod in this plugin's marketplace does the same for a person, and tells the session about a usage ceiling without any polling.
- **Report on change, never on schedule.** A message saying nothing happened is not reassurance. It wakes a model, spends a turn, and teaches the reader to skim the one message that matters. The brief carries the threshold at which to speak, in numbers, and the watcher says nothing below it. In one project the person had to ask three separate times for repetitive "no action needed" messages to stop.
- **Prove the alarm once.** Send one real alert end to end before trusting the quiet. Silence from a watcher whose alerts cannot arrive reads exactly like silence from one with nothing to say. One watcher told to speak only about useful findings turned out never to have delivered an alert at all.
- **Give it an end when you create it.** A recurring job often cannot turn itself off, because changing a schedule can need a person present and nobody is. So a job that has decided its work is done goes on firing, deciding the same thing each time. Two such jobs fired about 365 times in two weeks, and tried and failed about 200 times to disable themselves. Set an expiry when you schedule it, or make the prompt's first line a check that ends the run at once when the reason has passed.

## "Next run" is a claim about the interval, not about the work

A recurring job accumulates rules that defer decisions forward: retry it next
run, escalate if it is still failing next run, ship the queued item on the next
pass, alert if the backlog has not drained by the next cycle. Every one of those
reads as a rule about the work and is really a rule about the clock. It is
correct only while the gap between runs stays long enough for the thing being
waited on to have changed.

Nothing about a schedule guarantees that gap. Intervals get tightened because
the job looked useful; a manual trigger fires one on top of a scheduled one; a
missed window makes two fire close together; a retry after a failure lands
minutes rather than days later. The deferral rule does not notice. It fires on
run number, and run *n+1* arrives holding exactly the inputs run *n* declined to
act on — so a rule written to force a decision after a real wait instead
manufactures one on unchanged evidence, and the second run's conclusion carries
the authority of having been reached twice.

There is no interval that fixes this, because the rule's meaning is tied to
whichever interval it happens to run at. Tighten the schedule and deferrals
resolve too early, on inputs that have not moved. Widen it and a rule meant to
escalate within a day escalates within a week, long after the condition
mattered. In both directions the rule's text is untouched and what it means has
changed underneath it — which is why nobody reviews it.

**Write the deferral against the condition, not against the count.** A rule
that says *retry next run* should say what would make the retry worth
attempting; one that says *decide on the next pass* should name what would have
to be different for the answer to change, and check that rather than the
calendar. Where a count genuinely is the right unit — a retry budget, a
back-off — pair it with the elapsed time it assumed, and treat a run that
arrives far inside that window as the same run rather than the next one. Written
that way, a job that fires twice in an hour reaches the same decision a job
firing twice in a fortnight does, which is the property the count silently
promised and never had.

## Bulk-edit traps

Read [reference/bulk-edit-traps.md](reference/bulk-edit-traps.md) before running any codemod, search-and-replace, or one-shot mass edit — it covers why the ladder skips one-shot edits and why both zero matches and wrong matches exit 0.

## Keep the manual path working

Document the manual sequence beside the tool and mark which steps the tool performs. The automation is the fast path, never the only path, and the day it breaks is disproportionately likely to be the day it is needed — both usually fail from the same upstream change.

Exercise the manual path at least annually, and whenever the tool changes owner. Once nobody can perform the task by hand, the script is not automation; it is the last remaining copy of the knowledge, and reading it is now the only documentation.

## When not to automate

- **The task's shape changes every run.** You would encode one instance and then spend more time on the exception path than the task ever took.
- **The judgment is the point.** Review, triage, prioritization, design. Automate the gathering and never the deciding: a tool that assembles every piece of evidence for a decision is valuable; the one that makes the decision becomes a rubber stamp that nobody dares contradict.
- **The automation would hide a problem worth fixing.** A wrapper that retries a flaky step is a bug report you decided not to file, and it makes the defect permanent by making it survivable.
- **The rate is under twice a year.** A checklist costs a fraction as much, fails visibly, and is read by a person who can notice that step 4 no longer matches reality.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Three scripts do nearly the same thing | none was discoverable; each author assumed nothing existed |
| The tool went unused by the people it was written for | not findable, named for its mechanism, or it never said what it does |
| A scheduled job had been failing for weeks | success was inferred from silence; no heartbeat, only failure output was wired up |
| Re-running it made things worse | steps act blindly instead of converging; not idempotent |
| Left the system in an undocumented middle state | preconditions were checked lazily, after the first mutation had run |
| Works only for the person who wrote it | it depends on their shell state, credentials, or local paths |
| Maintenance costs more than the manual task | it is coupled to something that changes weekly, usually another tool's human-readable output |
| It broke and nobody could do the task by hand | the manual path was deleted along with the tedium |
| A day of work saved five minutes a year | the rule of three was applied to effort rather than to frequency |
| A scripted edit reported success and left the file byte-identical | Its pattern matched nothing; a substitution that changes nothing still exits zero |
| A scripted removal ran clean and left the file larger | Its bounds were reversed; `t[:a] + t[b:]` duplicates instead of raising when `b < a` |
| An edit landed on the wrong part of the file | The delimiter was found by bare substring, in a file that mentions its own format |
| Every file passed the bulk applier's checks and one was still wrong | the checks asserted shape; the error was in the content, which a structural assertion cannot see by construction |

## Red flags

- Running the same handful of commands "quickly" for the third time this month
- A destructive tool with no dry-run and no confirmation step
- "It's fine, I'll remember the order"
- Failure output going only to a log nobody reads on a schedule nobody watches
- Adding a retry loop around an operation that should not be failing
- Automation that only runs from one person's machine
- Asking someone to tell you the moment something happens, when the something is over in less time than a reply takes
- "The script ran fine" — said about an edit whose diff was never looked at
- Locating a structural delimiter by bare substring, in a file that quotes its own format
- A generated report nobody has opened in three months — the automation now produces waste on a schedule
