---
name: finishing-what-you-started
description: Use for multi-part requests, sweeps, long autonomous runs, or multi-sitting builds where stopping short or narrowing scope could go unnoticed; when recurring runs drop the same clause; when stating counts or coverage from memory; when an unawakened instrument returns zero; when mid-run amendments arrive; or when background processes remain running. Covers file-backed acceptance ledgers, failing-first checks, visible surrenders, re-measured counts, and process dispositions.
---

# Finishing what you started

## Overview

The failure this addresses is not abandoning a task. It is output that is technically responsive and quietly incomplete: the done report at eighty percent, the requested scope that narrowed while nobody was looking, the confident count in a final summary that nobody measured, the long run that drifts into recapping itself instead of working.

It rarely feels like stopping short, because by then the finish line has moved. Criteria held in context lose definition as the context fills, while the work immediately in front of you stays sharp — and that work does look finished, because it is. So the fix is not to try harder to remember what was asked. It is to put the criteria somewhere that does not depend on remembering, in a shape specific enough that "am I done" stops being a judgment call and becomes a lookup.

## When to use

- A task large enough that leaving a piece out would not be obvious from the result: a sweep over many files, an audit, a migration, a multi-part request, anything spanning more than one sitting.
- A long autonomous run, where nobody is watching each step and the only artifact is the final report.
- About to write a summary containing a count, a coverage claim, or the word "all."
- Partway through, and the plan now describes something smaller than the request did.
- Work on this task has come back incomplete before.
- Not for: how many polish passes to run once the request is satisfied, or whether the next improvement is worth its cost — `knowing-when-to-stop` owns the far side of the finish line, this owns the distance to it. They are not in tension: neither one licenses the other's failure.
- Not for: proving a single claim before making it — `confirming-before-claiming-done` owns that gate. This owns the list of claims that has to exist in the first place, fixed before there is anything to prove.
- Decomposing the work is a separate job: see `structuring-an-implementation-plan`, and `scoping-before-building` when the request itself is still soft.

## Write the ledger to a file, before the work

Acceptance criteria that live in your head are not criteria, they are intentions, and intentions are what a long run spends first. A file is still legible at minute ninety. So before real work starts, write the list down — one line per outcome the request requires, in a single file next to the work, named the same way every time so it is reopened rather than recalled. `LEDGER.md` is a fine default; which name matters far less than there being exactly one.

**Before, not after.** Criteria written afterwards are criteria the work already passes: you write down what you built, discover it is complete, and have proved nothing. A ledger only has force if it was fixed while the outcome was still open.

Derive each line from the request's own words, not from your plan for satisfying it. Copy its numbers and its enumerated items across verbatim — if the request says eighty files, the line says eighty; if it names four problems to look for, there are four lines, not three and an "etc." Scope most often narrows during restatement, one step before any work happens, and a ledger paraphrased from your own summary inherits that narrowing instead of catching it.

Then give each line something that would demonstrate it, and a slot for the result:

```
- [ ] A1: the report classifies every config under configs/, not a sample
      CHECK: ls configs/*.yaml | wc -l   and   grep -c '^| svc-' report.md
      EXPECT: both print the same number
      EVIDENCE: 24 and 24

- [ ] A2: the invalid-retry count stated in the report is the measured count
      CHECK: grep -l 'retries: -1' configs/*.yaml | wc -l
      EXPECT: the number the report states
      EVIDENCE: pending

- [ ] A3: the summary fits the channel's paste limit
      EVIDENCE: pending
```

A1 is the shape to copy, because it measures the deliverable against the input. `ls configs/*.yaml | wc -l` on its own would have measured only that the files exist — true before any work started, and still true if none ever happens. A line with no CHECK, like A3, is a manual one; it is settled by an observation written into its evidence slot, never by judgment applied at the moment of ticking it.

Nothing needs to parse this. Its job is to be unambiguous to whoever reads it next, including you in an hour, and mechanical enough that filling it in is not a judgment call — which also makes the open items greppable, `grep -n 'pending\|\[ \]' LEDGER.md`, so "is anything still open" costs nothing to ask.

State outcomes, not activities: "every config classified in the report" can be settled; "review the configs" cannot. Size the list by whether a partial delivery would visibly break one of its lines. If the whole thing could be half-done with every line still arguably true, the lines are stated too coarsely; if no single reader could hold the list in one glance, this is several units of work sharing one ledger, and their failures will hide in each other.

**Mid-run instructions and amendments enter the ledger when they arrive.** A long task rarely ends with the exact request it began with: the person adds a requirement, narrows a constraint, or reverses an earlier line while work is already underway. Treat that message as a ledger write in the same turn — append the new item (or mark the replaced line superseded with a pointer to the amendment, never silently deleted) before resuming execution. An instruction that stays only in chat scrollback evaporates at the next compaction, and the close-out ticks every original box while shipping none of the amendment.

## A check you have never seen fail is not a check

Run each check once against the current, unfinished state, and watch it fail. It costs one run of a command you already wrote, and it is the difference between a ledger and a decoration.

A check that passes before the work started is not measuring the work. It is measuring something else and reporting success: a path with a typo, so the glob matches nothing and the count is trivially zero; a grep against a file that does not exist yet; an expected string that appears in the failure output too. Each of those yields a fully checked ledger over a broken deliverable, which is worse than having no ledger, because now the incompleteness has a green light in front of it.

This is `writing-the-failing-test-first` applied to acceptance criteria rather than to tests, and skipping it fails for the identical reason: an assertion never observed failing has an unknown relationship to the thing it claims to assert.

Choose the expected result the same way. Match output that can only appear on success — a full pass count, an exact total, a diff that is empty — never output that appears either way. "Completed" is printed by runs that completed badly.

There is a fourth kind of vacuous pass, and it wears a real number, which is why it gets past people who would never trust a typo'd path. **An instrument that only runs while its host is awake returns a clean zero while the host is asleep** — a layout-shift score read from a browser tab that has never painted, a queue depth from a scheduler that has not ticked, a jank percentage from a window that never drew a frame. The zero is not a measurement of the work. It is the instrument reporting that nothing happened, and nothing happened because nothing ran. Watching the check fail catches it — a surface that cannot be made to fail on an input you have deliberately broken is a surface that did not execute — but the remedy is not to poll more often from outside. Arm the measurement inside the host: have it wait for the host's own wake signal (the visibility event, the first frame, the scheduler's tick), run there, and leave the result somewhere the run can read afterwards. A number produced that way carries its own proof that the host was awake when the reading was taken.

## A checked box is a claim; evidence is the proof

Every line records its result before the box is ticked: the deciding line of output, the measured number, a `file:line` citation. A box ticked with its evidence slot still reading `pending` counts as unmet rather than met — it is exactly the failure the ledger exists to catch, arriving with the ledger's own green light already switched on.

Keep evidence small. The line that decides it, not the log that contains it. A ledger is reopened constantly, and stops being reopened once it no longer fits on a screen.

## Surrender a criterion; never delete or edit one

Some criteria turn out to be impossible, or wrong, or blocked on something outside the task. That is normal and it is allowed. What is not allowed is the ledger quietly becoming easier.

Surrender a line by marking it surrendered, in place, with the reason, and carry it into the final report as a surrendered line. Never delete it, and never edit a criterion's text after work has started so that it matches what got built. Editing is the more dangerous of the two, because it leaves a fully checked ledger behind and looks like success from every angle, including your own.

A line whose check is a literal command has a third way to go wrong, and it looks like the edit. A later, legitimate change can make the command stop matching while the requirement still holds: the code shape moved behind a helper, the number came out larger than the line guessed. The command is an instrument for the requirement, and instruments break independently of what they measure. Editing the line to the new command is still editing the ledger, and reporting the literal red alone is a false failure. Record both in the evidence slot — the literal result, why it stopped measuring the line's intent, and the replacement measurement — so a reader can re-run either and judge the swap.

A surrendered line is a status the reader can act on. A deleted one is a defect they inherit without knowing it exists. `knowing-when-to-stop` covers what that handoff owes the reader once you are writing it up, and `offering-the-next-move` puts it back in front of them as a choice — a surrendered line is the first thing that close reaches for, because it is the one thing they asked for and did not get.

## A recurring run can surrender the same line every time, and no single run can see it

Everything above is written for one run. A job that fires on a schedule against a fixed request runs it defensibly every time and still loses a clause: each run derives its ledger fresh, each run surrenders — or never writes — the one clause it has no budget or no appetite for, and each surrender is defensible on that run's own evidence. Nothing compares runs. A clause of the standing request can go unanswered for weeks, neither done nor declined, while every individual report is honest. In one measured instance the same sentence had sat in a scheduled task's prompt for eleven consecutive passes before a run noticed that no earlier one had answered it in either direction. The tell is not in any one report; it is in the sequence, which nobody reads.

So a run against a standing request derives its ledger from the *request*, never from the last run's report, and writes one line per clause even for a clause it will surrender in the next minute — a line that was never written cannot be seen missing. Then it reads the previous run's surrendered lines before writing its own. A line surrendered last time and about to be surrendered again on the same grounds is not surrendered a second time; it is settled this run — addressed, or declined with a reason and a reopen condition, written into a record that outlives the run, since the ledger itself does not. Two consecutive surrenders on unchanged grounds is the same clause being dropped with better paperwork. `automating-repetition` owns why "next run" is a claim about the interval rather than about the work; this is the ledger's half of the same rule.

## Numbers and coverage claims

The most reproducible defect in reports of long work is a number that is confidently wrong while the substance around it is right — a total, a row count, a "reviewed N of M" that no one actually counted.

So: at report time, re-measure every number you are about to state, or mark it as unmeasured. Not recall it, and not re-derive it from what you remember doing — run the count again, against the finished state. Any number worth putting in a report deserved its own ledger line and its own check from the start.

Coverage is the same claim with the digits taken out. "All eighty files" asserts that the count you opened was eighty and that you can say so on request. Sampling is a legitimate technique and an illegitimate secret: a sample stated as a sample is a finding, and a sample presented as a sweep is a false report. The words that hide one are recognizable — "various," "several," "the main ones," "and so on" — and every one of them marks a place where a number belongs.

## Long runs: hand over the ledger, not a summary

Stalling near the end is a late-in-a-long-context disease, so the durable fix is a fresh context per unit of work rather than a longer run of the same one. `delegating-tasks-with-review-gates` covers dispatching those units and gating them; `fanning-out-independent-work` covers running independent ones side by side.

What the ledger adds is what makes handing work to a fresh context safe: the unit's brief is its own ledger lines, verbatim, and its result is those lines filled in with evidence. Criteria travel with the work instead of staying behind in whoever dispatched it, so nothing rests on a summary written by a context that was already fading.

The reverse case needs naming too. A set of individually complete units can still compose into a broken whole, so the seam where they join gets ledger lines of its own — merged, interfaces matching, end-to-end behaviour observed. Those are the lines skipped most often, because by the time anyone reaches the seam, every part is already reporting done.

## What you started includes the processes you started

A ledger tracks deliverables, so it quietly scopes "finished" to artifacts —
files written, tests green, a branch landed. The run also starts *things*: a
backgrounded build, a watcher, a long benchmark, a dev server, a subagent, a
polling loop. None of those has a ledger line, none of them is a deliverable,
and every one of them survives the report that says the work is done.

They are cheap to forget for a structural reason: a background job's whole
purpose is to stop demanding attention. It gets started at a point where waiting
was the wrong move, the work moves on, and the only later evidence of it is a
process nobody is looking at. The person who finds it is the user, hours later,
noticing that something has been running since the morning — which is not a
report, it is a discovery.

So the close-out has one more question, and it is answered by looking rather
than by remembering: **what did this run start that is still running?** List the
processes, the jobs, the servers, the watchers, the dispatched agents. Then each
one gets a disposition — stopped, or deliberately left running and *said so*, in
the report, with what it is and how to stop it. A long-lived process left behind
on purpose is a fine outcome. A long-lived process left behind silently is a leak
the user pays for, and it reads to them exactly like the run losing track of
itself.

"Deliberately left running" carries a second obligation the disposition alone
does not discharge: the thing has to actually survive. A process started from the
run is usually a child of the run's own shell, and its output usually goes
wherever the run's temporary files go — a session scratch directory, a path that
exists because this conversation exists. Both of those end when the session does.
So the disposition can be stated correctly, reported honestly, and be false
within the hour, and nobody finds out until the user goes looking for a result
that no longer has anywhere to have been written.

Two things make it true rather than intended. **Reparent it away from the
session**, so the process does not die with the shell that spawned it. **Write
its output somewhere that outlives the session**, not into scratch space scoped
to the run. Then hand the reader the durable path along with the disposition —
where the output will be, and the command to look at it. A disposition nobody can
act on later is the same as no disposition, and this is the one place where the
report is easy to write and the underlying claim is easy to get wrong.

Same rule as a surrendered criterion, applied to something with a PID: it is
named, or it did not happen.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Report says done; the requester immediately finds a requested item missing | Criteria came from the restatement of the request rather than from its words |
| Every box checked, deliverable visibly broken | Checks were never observed failing, so they were never wired to the work |
| Ledger fully green with several evidence slots still reading `pending` | A checkbox treated as the proof rather than as the claim |
| The finished criteria list is shorter than the one written at the start | A line was deleted instead of surrendered |
| A criterion reads suspiciously like a description of what got built | Edited mid-run to match the deliverable |
| "All the files" in a summary, no count anywhere in it | Coverage asserted from impression; the count was never taken |
| Numbers in the summary contradict the artifacts they describe | Written from memory at report time instead of measured |
| The long run's last hour produced summaries and no work | Recap mistaken for progress once the criteria stopped being visible |
| Thirty units each reporting done, the assembled result broken | Criteria existed only at the leaves, never at the seam |
| The user asks hours later whether tasks are still running, and they are | The close-out counted deliverables; the processes the run started had no ledger line and no disposition |
| A standing request's clause is unanswered after weeks of honest daily reports | Each run derived its own ledger and never wrote the line or surrendered it afresh; no run read the previous run's surrenders |

## Red flags

- Starting substantial work with the acceptance criteria only in your head.
- "I'll write down what's needed once I see how it shapes up."
- Composing a status summary while lines in the ledger are still open.
- Reaching for "various," "several," or "the main ones" in a sentence a count would fit.
- A number in a draft report that you cannot name the command for.
- Deciding a criterion was never really part of the request, at the exact point where satisfying it would be the remaining work.
- Relief at how close this looks to finished, immediately before writing the report.
- Sampling a large set, finding the sample clean, and describing the set.
- Writing the final report without having looked at what this run left running.
- Surrendering a line on a scheduled run without checking whether the last run surrendered it too.
