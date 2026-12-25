---
name: confirming-before-claiming-done
description: Use before calling a fix, feature, or suite done, passing, or ready to commit, push, or ship; before repeating a subagent or tool success report; when relying on code inspection, dry runs, emulators, stale artifacts, edited tests, or a single unchecked location; or when release shrinking, client/daemon or JS/WASM version skew, or a stale shared checkout could hide breakage. Covers naming fresh checks, inducing required conditions, proving absence, and checking deployed refs.
user-invocable: true
argument-hint: "[claim or target to verify]"
---

# Confirming before claiming done

## Overview

"It should work now" and "it works" are different claims. The first is free — it falls out of having made the edit and having a plausible story for why the edit fixes things. The second costs one command: run the actual check, read what it actually printed, and only then use the word "done." Being careful, understanding the bug deeply, or having been right the last ten times does not substitute for that command. It only means the claim hasn't been checked yet.

The rule survives paraphrase. "Should be passing," "looks good," "that should do it," and "I'm fairly confident this is fixed" are the same unverified claim in different clothes. If the check hasn't run since the last change, none of them are earned.

## When to use

- About to say a fix, a feature, or a test suite is done, fixed, working, or passing.
- About to commit, push, open a PR, or hand work off on the strength of that claim.
- Reporting what a subagent, a CI run, or a tool said about itself, instead of what you independently checked.
- Moving on to the next task because this one feels finished.
- The thing corrected has a canonical source and copies published or mirrored by hand.
- The only thing behind the claim is that the diff looks right and nothing has actually been executed.
- Not for: judging whether a past decision was actually correct in hindsight (see `revalidating-decisions`).
- Not for: perceptual verification of audio, video, 3D scenes, or generated assets when no unit test sees the defect (see `verifying-perceptual-output`).
- Not for: full multi-pillar pre-launch go/no-go readiness reviews covering security perimeter, alerting, capacity, and rollback drills (see `auditing-production-readiness`).
- `calibrating-confidence` is the adjacent concern: marking your own uncertainty honestly as verified, inferred, or assumed. This skill is the concrete act that earns the verified label in the first place — running the check before the claim.

## Name the check, then run it

Before typing the claim, name the exact command whose output would prove it. No candidate command means the claim isn't checkable yet — say that, instead of skipping straight to the confident version.

Run it in full: not the fast subset, not just the file that changed, the whole thing the claim is actually about. Read the whole output, not just the line that flatters the claim — a summary can say "34 passed" while the same output shows a separate failure the summary doesn't count. Then check what the output actually says against what the sentence is about to claim: a build that compiles is not a test suite that passes, and a linter with zero complaints hasn't touched runtime behavior at all.

Only once that comparison holds does the claim get made — and it gets made with the evidence next to it, not implied. "34/34 tests pass" carries different information than "tests pass."

One mechanical way to lose that output is worth naming on its own, because it
costs nothing to hit and leaves no trace when you do. Verification commands are
noisy — a build, a full suite, a deploy — so the natural move is to pipe one into
a filter and read only what matters. A shell pipeline reports the exit status of
its **last** stage, which is now the filter. The build fails, `tail` succeeds,
`set -e` sees nothing wrong, and a `&& echo "OK"` chained onto the end prints
`OK`. The step that made the output readable is the step that threw the verdict
away, and what remains on screen is a plausible-looking excerpt of a failed run
with a success line under it. `portable-shell-scripting` has the mechanics and
the portability caveats; the discipline here is that nothing standing between a
check and your reading of it may be able to swallow the answer — so either keep
the status explicitly, or verify the artifact the command was supposed to
produce rather than the pipeline that ran it — with the caveat the next section
owes it, which is that the artifact was very likely already there.

Keeping the status explicitly repairs the verdict and does nothing for the
evidence, which is the second half of the same loss. `head` and `tail` choose
what to discard **by position**, and which end holds what you need depends on
the claim you will end up making — which is not chosen yet. A failure prints
last, so `head` throws it away. The lines that support a *success* print early
— the gate that passed, the input the run resolved, the version it selected,
the branch it took — so `tail` throws those away instead, and keeps the
progress spam a long build spends its final minutes on. Either way the
survivors read as complete. Nothing in an excerpt marks it as an excerpt.

The cost lands at report time, far enough from the decision that it is rarely
traced back to it: you reach for the line that supports the sentence you are
writing, it scrolled off, and the exit code is all that is left to argue from.
**"It exited 0" and "I watched it succeed" are different claims, and only the
second one requires having kept the output.** So capture first and filter
second. `cmd > run.log 2>&1` puts none of the run in context, and a `grep`
against that file afterwards answers whichever question turns out to matter —
the version it resolved, the check that gated the step, the one warning that
was not boilerplate — as many times as you need to ask, whereas a capped pipe
answers a single question you had to choose before knowing which one it would
be. The same holds anywhere a long output reaches you through a bounded window:
a scrollback buffer, a job page that renders only a run's last N lines.
**Never truncate by position a record you will later have to quote from —
filter it by pattern instead.**

When the check itself is unreliable — an intermittent bug that only reproduces some fraction of the time — a single clean run doesn't carry the same weight it would for a deterministic one. That's a reason to run it enough times to get real signal, or to report status honestly as still-in-progress, not a reason to fall back to a hedged claim instead. "Should be fixed, let me know if you still see it" spends the same unearned confidence a flat "it's fixed" would; softer wording doesn't make one weak attempt add up to evidence.

## The claim and what actually proves it

| Claim | Real evidence | Doesn't count |
|---|---|---|
| Tests pass | This session's run, fresh, zero failures | A run from before the last edit; "should still pass" |
| Lint is clean | This session's run, zero warnings | Spot-checking only the file you just touched |
| Build succeeds | Fresh build, exit code checked | Lint passing; no red squiggles in the editor |
| It starts up | Started the way it will actually be started, watched past the point the framework calls the hook | It compiles and the suite is green; the same function passes when a test calls it directly |
| It is live | A signed-out, cache-busted fetch of the published URL | It renders in your authoring session; the upload exited 0 |
| The correction is published, not just made | Every copy enumerated from the host, and each one's bytes fetched | The source was corrected and the record says resolved |
| It is not installed | The whole target tree searched for the artifact's own name; the running process's open files and loaded modules read | The one location you knew to check is untouched |
| The encoded form is this | One real value put through the real encoder, and the output printed | The type's declaration read, annotations and all; a grep for the spelling |
| A bug is fixed | Reproduced the original symptom on the new code, and it's gone | The diff looks like the right fix |
| A regression test guards it | Red on the old code, green on the fix, both watched | Passes once, never run against the broken version |
| It comes back after a restart | A real restart, then the start time within seconds of boot | It is running; the registration reported success |
| It works from a clean checkout | A clone into an empty directory, built there | It builds in the tree you have been working in |
| It works on the target | The check run on the target itself | A green run on an emulator, container, or staging stand-in |
| The backup is good | A restore performed from it | The backup job exited 0 and the file is the right size |
| A subagent finished the task | The diff it actually produced, read | Its own summary of what it did |
| Requirements are met | Checked line by line against the spec | The tests pass, so it must be done |

## Evidence goes stale the instant code moves

A test run is a claim about the exact code that existed the moment it ran. Change one more line afterward — even a line that "shouldn't touch" the part under test — and the run now describes a version of the code that no longer exists. "It passed ten minutes ago" and "it passes" stop being the same sentence the instant anything lands in between.

This is what makes "I fixed it" and "I confirmed the fix" different acts, not just different phrasings. Declaring something fixed the moment the edit is typed, without re-running the check against the post-edit code, fails for the identical reason a stale test run fails: the evidence on offer was gathered before the thing it's supposed to prove even existed.

## Evidence does not travel to another environment

Evidence expires along a second axis, and this one fails far more quietly than time does, because nothing about the run looks weakened. The command was named, run in full, and read; the output says everything passed. It simply ran somewhere that is not the place the claim is about — an emulator rather than the device, a container rather than the host, a staging tenant rather than production, your operating system rather than the one it ships on.

A stand-in is not a smaller version of the real thing. It is the real thing minus a particular set of services, it does not publish the list, and everything that does not need what is absent behaves perfectly — which is why the result comes back green rather than flaky. `routing-around-capability-gaps` makes that argument for whoever *chose* the stand-in in order to get unblocked. It holds unchanged for whoever merely inherited one as the ordinary place work runs, and that reader is the likelier of the two to be caught by it, because they never made a decision they could think back to.

So the environment travels with the claim, or the claim is wrong: an unqualified "it passes" is read as a claim about the real place, whatever you privately meant by it. "Passing" and "passing on the emulator" are different sentences, and the second is not a hedge — it is the measurement, stated. Where the requirement names a place, the evidence has to come from that place: the real device, when what is claimed involves a driver, a sensor, a permission model, or a display; the real operating system, when it involves a path, a signal, a file lock, or line endings; the real deployment, when it involves scale, latency, or a neighbour's load.

For anything a person reaches over a network, the place includes the route: the address they will type, from the machine they will type it on. A server checked with a request from its own host has proven nothing about either. The name `localhost` can resolve to the IPv6 loopback first while the server listens on IPv4 only, so the browser is refused while the developer's script, which happened to use the other family, connects. A server bound to loopback answers every check on its own machine and nothing from the phone on the same network. So bind to both address families or to the one the name resolves to, open the exact address from the person's kind of device, and say which one you opened.

An acceptance line closed on a stand-in is therefore marked with where it was proven rather than with `done`, and downgrading one already written as verified is the ordinary move at that moment rather than an embarrassment — `finishing-what-you-started` covers surrendering a criterion visibly instead of quietly deleting it.

## A report is not a check

A subagent reporting success, a CI badge sitting green, a teammate saying it should be fine — none of these are verification, they're claims, and repeating one as your own confirmed status launders someone else's unchecked belief into something that sounds checked. Read the diff the subagent actually produced instead of its summary of the diff. Open the CI log instead of trusting the badge. Run the command yourself instead of describing having run it. The report may well be accurate — that's a separate fact from whether it's been checked.

## Named verification traps

Read [reference/verification-traps.md](reference/verification-traps.md) whenever a check passes through a modified test, deploy, artifact, dry run, harness, search, or number:

- **Moving the check / suite != contract** — weakening assertions or testing mocks instead of the real contract.
- **The push is not the reach** — verify on the deployed surface and route the user actually takes.
- **An artifact is not this run's artifact** — prove the binary, bundle, or page came from this commit.
- **The run is not the return** — exit 0 proves it ran, not that it returned or persisted the right result.
- **A look is not a search** — prove absence across every place the thing could live.
- **The call site is not the context** — verify callee behavior under the caller's real flags, env, and permissions.
- **Safe mode / harness != product path** — dry runs, mocks, and test runners hide real failures.
- **Output dir name / declaration != payload** — identify the real target artifact and inspect emitted bytes.
- **Neighbouring number / unpredicted number** — compare against the exact same baseline and predict before reading.
- **Debug passing != release shrinking surviving** — test minified/stripped release artifacts for bridge, FFI, JNI, or reflection entry points.
- **Half-upgraded client/daemon or JS/WASM skew** — verify matching versions on both sides of every local boundary after deploying.
- **Auditing a stale shared checkout != shipping ref** — verify against the exact commit/ref you will ship, never a dirty or drifted sibling tree.

## Common mistakes

| Symptom | Real cause |
|---|---|
| "Should pass now" in a commit message or handoff note | The verification step was replaced with confidence in the fix |
| Tests declared passing based on a run from before the last edit | Evidence treated as durable when it's only valid for the code it ran against |
| "The agent said it completed the task" reported as the task being complete | A tool's self-report repeated as independently checked fact |
| A command "passed" and the artifact it should have produced is untouched | Its verdict was read from a pipeline whose last stage was a filter, not from the command |
| At report time the only thing left behind a claim is the exit code | The run's output was capped by position, so the lines it would have been argued from were the discarded ones |
| A search of the built artifact says the feature never shipped | The artifact does not store what was searched for; the pattern was sound and the surface was not |
| The suite went green and the behavior still fails on an input nobody listed | The run changed what the tests demand rather than what the code does — an assertion loosened, a case skipped, a branch on the test's own literal |
| A regression test added and trusted without ever seeing it fail | Never run against the broken code, so it's unknown whether it tests anything |
| Build green, shipped, runtime error in the first minute | Compilation was checked; behavior never was |
| "Looks right" standing in for "ran and confirmed" | Review of your own diff mistaken for verification of its behavior |
| One failing test out of many waved off as unrelated | A partial pass rate treated as a pass |
| Everything reports healthy for months, then nothing comes back after a power cut | Liveness checked repeatedly; durability never once induced |
| "It is set to start automatically" offered as evidence that it starts automatically | Configuration read as behavior, with nothing having exercised it |
| A correction closed weeks ago, and the published copy still serves the old text | The fix landed in the source; publishing the copies was never part of it |
| An improvement measured at "no change" and abandoned, then found later to have worked | The denominator of the ratio was another quantity from the treated run, so switching the intervention off would not have moved it |
| Another session's work shipped inside your green run and nobody noticed | The suite's total was read rather than predicted, so no value it could have printed would have looked wrong |
| Debug worked; the release build crashed or went silent at a bridge call | Shrinking/minification stripped a reflective, JNI, FFI, or serialization boundary that debug builds kept |
| App launches and warns of an old engine, or serves stale web logic | One half of a coupled pair (UI/daemon or JS/WASM) was restarted or rebuilt without the other |
| Audit came back clean and the shipped commit still had the bug | Verification ran against a stale shared checkout rather than the exact commit/ref being shipped |

## Red flags

- "Should," "probably," "looks like it," or "I'm fairly confident" appearing anywhere near a completion claim.
- Satisfaction expressed — "great," "done," "that's it" — before the check has run in this message.
- About to commit, push, or open a PR, and the last thing that ran was the edit, not a check.
- A claim that would change if reworded, because the wording was doing the work the evidence should be doing.
- "It's probably fine, I'm confident in the fix" as a reason to skip the command that would confirm it.
- Tired, near the end of a long task, and tempted to call it done to stop working rather than because it's verified.
- A requirement worded with "after," "across," "survives," or "from scratch," answered by a command that only observes right now.
- "It's enabled, so it'll come back" — enabling is the plan; coming back is the thing being claimed.
- "It is not in the built artifact, so it never shipped" — said after grepping a release build for a short string.
- Reluctance to induce the condition because it would be disruptive, on a system where the condition will occur anyway, unattended.
- A before/after ratio whose two terms were both produced by the "after" run.
- "Fixed" said about something with published copies, on the evidence of the source file and a remembered count of the copies.
- A success line printed by something other than the command being verified — an `echo` after a pipeline, a summary the runner emits regardless.
- A long check launched through `| tail -n NN`, with a report that will have to quote from its output.
- "Tests pass" reported by a run whose diff touches the tests, and the report does not say how.
