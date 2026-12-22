# Tending TBaguette: sweeps, queue hygiene, safety rails, and execution edge cases

Moved verbatim from `SKILL.md` so the core capture rules, approval gate, Common mistakes, and Red flags fit under tight per-file limits (including Antigravity's 24,000-byte body cap). Read the matching section before running a retrospective sweep, deciding when to contribute, retiring deferred queue items, executing a pull request contribution, or handling a refused or unstable step.

## Starting mid-conversation

This skill is meant to be watching from the first turn. Sometimes it is
not: it gets invoked explicitly, or its trigger finally fires, partway into
a conversation that already has real history. That history was never
watched, so catch up on it once before returning to the triggering request:

1. Read back over the conversation from its actual start — not just the
   triggering message — applying the bar above exactly as if capture had
   been running the whole time. A long conversation can hold several
   capturable moments, not just the most recent one. Find all of them.
2. Run the capture procedure on each moment that clears the bar. Same
   scrub, same file, same one-entry-per-moment format.
3. Finding nothing is a normal outcome, not a failed scan. Same rule as an
   empty `## Pending`: don't narrate it, don't report that the sweep came
   up empty. Silence is correct.

Run this inline, in the current conversation, never in a subagent — the
transcript *is* the input, and a fresh agent does not have it.

Read that rule with its reason attached, because the reason is what bounds it.
"Never in a subagent" follows from *this* conversation's transcript being the
input. A run genuinely working from records it fetches rather than from a
transcript it is inside — a scheduled pass over sessions that already ended, say
— is no longer the case the rule describes, and it is free to delegate. What
that run should expect to get back is the next paragraph's subject.

**The sweep works backward through one conversation, and not much further.**
Reading back over the conversation you are in is cheap and it works: the
transcript is right there, in order, with each correction still attached to
whatever provoked it. Do not read that as a general ability to recover capture
after the fact. Across conversations that have already ended it does not hold,
and the reason is worth knowing before you lean on it — a lesson has no
consistent surface form. Corrections rarely contain the words you would think to
search for, so a keyword sweep over finished sessions comes back nearly empty
while those same sessions were full of material at the time.

Which is what the queue file is actually for. It is not a convenience for
batching work; it is the only durable record that a moment happened, and the
transcript is not a backup for it. A retroactive pass over a body of *finished*
work therefore reads the queue and the artifacts still visible — the commits, the
diffs, the notes — rather than fishing transcripts for a shape they do not have.
And a moment nobody captured is, in practice, gone. That is the whole argument
for two sentences now rather than a better write-up later.

**A pass over finished work is steered by the subject line's grammar, not its
subject.** A month across a few projects is several hundred commits, and nobody
reads several hundred commits. What discriminates is how the subject was
*written*: one phrased as a judgment — something stopped, something that turned
out not to be true, something decided against — was written by someone who had
already done the generalizing, and its body usually states the lesson outright.
One phrased as a change — a bump, a rename, a feature added — has nothing in it
a skill could carry. So read subject lines, then read the **bodies** of the
handful that read as judgments. The diff is the project-specific half; the body
is the half whose author already scrubbed it.

That selector is worth exactly what the repository's commit discipline is worth,
and where subjects are written as changes it selects nothing. That is a true
answer about that repository rather than a broken sweep — say so and stop,
rather than falling back to reading diffs at random and calling the result a
pass.

**Count the population before the selector runs, and report both numbers.** The population and
the selector get chosen separately — *which projects are in scope* is answered from recent
activity, *what to read in each* by the subject-line rule above — and a member of the population
the selector simply cannot read is dropped without a word. A loop reading commit subjects across a list of
recent working directories prints nothing to stdout for any of them that is not a version-controlled
repository — the tool does complain, to stderr and through an exit code, so a loop that discards
either leaves a result indistinguishable from a project that had a quiet week, and a loop that guards
on the directory's existence never asks at all. In one such pass seven of sixteen went that way, and the sweep
would have been reported as covering all sixteen. The remedy is arithmetic rather than judgment:
say how many were in scope, how many the selector could actually read, and name the difference.
It is also the only way the gap becomes a finding — those seven were not unproductive, they were
projects whose work leaves no commit trail, and *that* is worth knowing before designing a sweep
that assumes one.

**And two numbers only check each other if they come from different instruments.** The rule
above is arithmetic, which is exactly what makes it feel safe, and there is one natural way to
write it that makes it vacuous: derive the population from the same traversal that feeds the
selector. Both numbers then agree by construction, the difference is zero, and the report
certifies the gap instead of finding it. In one pass the population was counted by testing each
candidate directory for a `.git` child, while the selector enumerated `.git` directories by
pattern to a fixed depth — two spellings of one question, except that the second reached only
top-level repositories. Twenty against sixteen, and that four-way difference was the finding.

**Expect the members it drops to be the valuable ones, because the bias is structural rather
than random.** Whatever an enumeration cannot reach, it usually cannot reach for a reason, and
that reason tends to correlate with activity. A depth limit drops precisely the nested
repositories — a component inside a larger product, a submodule, a directory that grew into a
project of its own — which is where multi-part work lives. In that pass the single most active
repository in the sweep — as many commits as the next three combined — was one of the four the
selector could not see.

**Then print the names of the difference rather than its size.** The repaired loop in that same
pass reported three unreadable projects; there was one, whose path contained a space, which the
shell had split into three words each naming nothing. A coverage number computed by the
instrument under suspicion comes back looking exactly like a coverage number, and no arithmetic
catches that. A list of names does, at a glance: one of those three was the bare word `NOT`, which
is not a path to anything.

**Widening the enumeration until it drops nothing pulls in repositories that are not your
work, and they are a third class rather than quiet members.** The fix for the depth-limit
bias above is to search deeper, and one level deeper than the nested product is the vendored
upstream: a platform source tree that is itself a few dozen repositories, a mirror kept for
reference, a third-party checkout that happens to sit under the code root. One pass that
searched to depth four found forty-six repositories where the previous pass had found
twenty-one, and twenty-four of the new ones were components of one upstream operating-system
tree with no commit by the identity doing the work in any of them inside the window. Two
things go wrong if they are filed as members that simply had a quiet week. Every count derived
from the population — the silent members especially — is wrong by that block, so the coverage
arithmetic certifies a gap that is really an absence. And the day a mirror syncs inside the
window, the subject-line sweep fills with hundreds of judgment-shaped subjects written by many
hands about one project — which the cluster step, built to reward the same shape across
*unrelated* repositories, reads as the strongest possible signal. Classify by authorship, not
by location: a repository with no commit by the working identity in the window is *foreign*,
reported by name in its own count, and its subjects never enter the cluster.
`git log --since=<window> --author=<email>` is the whole test, and it runs in the same loop
that already reads the subjects — match on the email rather than the name, because the name
one identity commits under can differ from checkout to checkout while the email does not.

**Cluster before opening anything, because the repeat is the whole point.** The
bar above says a shape appearing in two unrelated projects is the strongest
evidence it can get, and a pass that opens one body at a time can never see it:
each lesson arrives alone, looks general for exactly the reason the bar warns
about, and gets judged alone. Sweep the subject lines of every project in scope
into one list first, and group them by the shape they describe rather than by
the repository they came from. Groups of one and groups of four then separate at
a glance, and the fours are the candidates.

The bodies are a bonus; the cluster is the payload. In one pass every
repository in scope committed subjects with nothing under them at all, and the
pass still produced its finding: the clusters were built from subject lines,
the coverage check that killed all but one of them ran against subject lines,
and the body eventually opened for the survivor added nothing the cluster had
not already said. So an absent body is not a sweep that failed to reach its
evidence — a subject line written as a judgment *is* the scrubbed sentence,
which is the whole reason the grammar selects. Open the bodies of whatever
survives the coverage check, expect a good share of them to be empty or to
merely restate the subject, and treat that as the ordinary case rather than as
a reason to keep reading downward into the diff.

The saving compounds with the coverage check below. Run that against the
*cluster*, in the vocabulary the covering skill would have used, before opening
a single body — if the library already says it, nothing in those bodies was
going to change that, and a cluster killed at the subject-line stage costs one
search. In one such pass four of six candidates died there, and no commit body was
opened for any of the four.

Once done, it is done. Go back to watching turn by turn like a skill that
started on turn one.

## When to contribute

At the start of a conversation if `## Pending` has anything in it; after
finishing the actual task, if there is a natural lull; or whenever the user
asks. Never mid-task — do not interrupt live work to go run a git pipeline.

If `## Pending` is empty there is nothing to do, and saying so is worse
than saying nothing.

**A pass with no conversation behind it inherits only half this skill.** The two
jobs run on two clocks, and a run started by a timer, a scheduled job, or a
delegation rather than by a conversation has no transcript, no correction and no
moment — so capture has nothing to do, and the whole of its work is whatever the
queue already holds. That creates two failures and reverses one rule.

The failure does not feel like one at the time. A run whose stated purpose is
improvement, finding the queue empty and the library in good order, will go
looking for something to change, and it will find something, because a corpus
this size always holds a sentence that could be put more sharply. Here that costs
more than an unnecessary commit would: it becomes a pull request a maintainer has
to read, weigh and turn down. **An empty queue ends a scheduled pass exactly as it
ends a conversational one** — and it ends there whether the queue arrived empty or
was emptied by the coverage check in the contribution procedure below.

**And the strongest form of that pressure is an instruction rather than an urge.** The
paragraph above describes a run that goes looking on its own initiative. A run can also arrive
holding a task that names the target: *improve skill X*, *contribute something to the library*.
That reads as settling in advance the question the bar and the coverage check exist to ask, and
it is harder to resist than the self-generated version, because declining now feels like
declining the task rather than exercising the filter.

It is not. **An instruction to improve something is an instruction to look, and looking can
honestly come back empty.** What an instruction never supplies is evidence that a particular
sentence is wrong — that still has to come from outside it: a queued candidate, a correction
someone made, a shape seen twice in unrelated work. A pull request whose whole provenance is
having been asked for one costs a maintainer the same read as any other and teaches them to
weigh yours less. Answer in the instruction's own terms instead: what was examined, what
survived, and what turned out to be covered already.

The reversal is in what gets said. Inside a conversation, silence about an empty
queue is correct: there is a user mid-task and a report about nothing is noise. A
pass with no conversation has nothing to interrupt and its report is its only
output, so there "the queue was empty and nothing was opened" *is* the report
rather than narration about it. One line, and stop.

## A candidate you keep re-reading has already been declined

This is one queue's instance of a general rule — a recurring run that surrenders
the same ledger line every pass settles it rather than surrendering it twice —
which `finishing-what-you-started` carries for any standing request.

The bar above says to capture on a close call and let a later pass decide, and
the safety rails say to leave a borderline candidate queued rather than push it
under time pressure. Both are right, and together they build a graveyard.

Deferring is free and needs no argument; deciding costs a justification and can
be wrong. So a genuinely marginal candidate gets re-read by a careful pass,
re-agreed to be marginal, and re-queued — reasonably, every time. The tell is
that the entry is *complete*: the analysis is finished, the target skill is
named, the cost is known, and the only missing piece is somebody willing to say
yes or no. That is not a candidate waiting for information. It is one waiting
for nerve.

So state the deferral's own premise where the candidate lives, in the `Sketch:`
line — **what would change this answer, and when.** A second sighting in another
project, a description with room in it, a section that grows past an aside. Then:

- A second deferral names what changed since the first. If nothing changed, the
  inputs are the ones you already declined to act on.
- There is no third. An entry deferred twice on unchanged inputs is settled at
  the next pass — either it goes into a pull request or it moves to `## Settled`,
  dated, with a one-line reason and what would reopen it. Both are cheaper than a fourth reading.

**But "the next pass" is a claim about the interval, not about the work.** The
counting rule assumes visits to the queue are spaced far enough apart that the
inputs have a chance to move between them, and nothing enforces that. Two
sessions in an afternoon, or a scheduled sweep firing on top of a manual one,
both count as two passes while holding exactly the same evidence — so a rule
written to force a decision after a real wait instead manufactures one on
unchanged inputs, and that decision carries the false authority of having been
reached twice.

Read a deferral premise by its condition, never by its count. An entry whose
premise says *fires on a second sighting in unrelated work* has not fired
because a second session opened the queue. Where a premise was written in
counts and the visits have bunched up, treat them as one and leave the entry
queued: that is the first deferral still waiting, not a third one.
`automating-repetition`'s *"Next run" is a claim about the interval, not about
the work* is the general form.

This governs *your* deferrals, not your partner's. "Keep it queued" chosen at the
approval gate is a decision someone made and it resets nothing — they own the
scope, and re-asking about it next week is pestering rather than rigor.

**An entry held back by the pass's own budget is not a deferral, and the
bunching rule above does not reach it.** A pass opens pull requests for a
bounded number of candidates, and one that cleared every filter but arrived
after that bound was spent goes back into the queue looking exactly like one
that was declined — same section, same `Sketch:` line, same "next pass" in
its premise. The two are waiting on different things. A deferral waits on
*evidence* — its premise names something outside the pass, a second sighting,
a section read in full — so bunched passes holding the same evidence rightly
count as one. An earmark waits on *capacity*, which every pass brings with
it, so it fires on the next pass that still has room in its bound, however
soon that pass runs, and it is never counted as a deferral. Write the
difference into the entry where the next pass will read it: `EARMARKED —
bound spent` names capacity; `DEFERRED — fires on <condition>` names
evidence.

## A reopen condition that fires is the entry doing its job

The rule above covers a candidate you keep re-reading. A `## Settled` entry has the
opposite life: it was answered, and the only question left is when to look again. When
its reopen condition trips, supersede it with a new dated entry and leave the old one
standing underneath. Deleting it discards the only positive evidence you will ever have
that the condition *can* fire — and a condition that has never fired has two readings
that look identical from a cold start, a genuinely closed question and a condition too
narrow to trip. Both present as an entry that has been quiet for a month.

There is a third failure the count does not catch, so do not read firing as proof of a
good condition either: one that fires on noise also fires, and re-opens a settled
question every pass for nothing. What separates the two is whether the condition names
something checkable. For a `## Settled` entry, prefer a condition phrased as a command
whose output changes — `gh pr list --state open`, a count, a hash — over one phrased as a
circumstance somebody would have to notice. That preference belongs to settled entries
specifically; the deferral premises above govern `## Pending`, and those are legitimately
circumstances, because what they wait on is a second sighting rather than a number.

## Contribution procedure

The full pipeline is [`reference/contribution-procedure.md`](reference/contribution-procedure.md) —
read it before the first candidate of a session and work from it, not from
memory. It also covers the case where the install itself has already been
edited in place, which is common and recoverable.

Run it once per candidate, fully, before starting the next. **Never batch
several candidates into one pull request** — a reviewer who wants two of three
changes then has to reject all three.

The shape, so this file still says what happens:

1. Fork and clone a working copy that is *not* the install, and branch from
   current `upstream/master` rather than from whatever the fork last saw.
2. Re-evaluate the candidate against the bar with fresh eyes, scrub applied
   again. One that no longer holds up gets dropped with a one-line note — that
   is the filter working, not a failure.
3. Make the edit, then write the update note in `UPDATES.md`. Date it the day
   you write it — the only date you can know — and expect the maintainer to
   move it to the day it lands. The date a reader's clock measures is the merge
   day, and a note left under an earlier date sits below the entry already at
   the top, which on the site means inside the archive fold: published, and
   seen by nobody. A cleanly merging note is the one this happens to, because
   nothing forces anyone to look at where it landed.
4. Run `cargo test --manifest-path site/Cargo.toml --workspace` and
   `site/atelier check`, fully green — and read what green
   means here. The suite checks the *filing*: registries agreeing, counts
   matching, manifests at one version, the update note well-formed. Nothing in
   it can see whether a section is true, belongs where you put it, or is
   reachable from the description. Green is a precondition for the next step,
   never a substitute for it (`confirming-before-claiming-done`).
5. `red-teaming-your-own-work`, then `karen-and-the-manager`.
6. Commit — then **ask**, which is the approval gate above and the one step
   nothing past this point runs without.
7. Push, open the pull request, record the URL in the queue file, and report it
   as *waiting on a maintainer* rather than as shipped.
8. Answer the review when it comes back. A maintainer arguing with a section is
   not a request to delete it and not a request to defend it — `verifying-review-feedback`
   owns which of those a given comment is, and the same rule applies to your own
   change as to anyone else's: fix it, refute it with a reason, or withdraw it,
   and never silently drop one. A contribution that goes quiet under review costs
   the maintainer more than one that was never opened.

Five decisions inside step 3 have no gate behind them, and a session that never
opens the reference can still get them wrong quietly:

**First check the library does not already say it.** The strongest reason to
drop a candidate is that some skill already covers it, and that is invisible
from the candidate — a capture records what you noticed, never what the corpus
already knew. Whichever skill states it is filed by the family of judgments the
lesson joins, so it is usually not the file the subject points at. Search in the
vocabulary the covering skill would have used, before drafting: a section
already written is expensive to abandon and easy to keep on the grounds that it
puts the point more sharply.

**A candidate that already names where the rule lives is reporting a memory, not a
search.** The most convincing entries in a queue are the ones whose capture did some
homework — *this already exists over here, so the real question is whether it is a
duplicate or a routing gap.* That framing is worth having, and it was written from
inside the situation by someone with two or three files open, so it names exactly
those two or three. Treat it as a lead rather than as the check having happened.

Which sends you somewhere the paragraph above says is usually the wrong place, and
that is deliberate. Filing goes by family, so the covering skill is usually not the
one the subject points at — and the exception is worth ten seconds anyway: open the
skill the candidate proposes to edit, read that file's own section headings, and
confirm the rule is not already in it under a heading that names it. It will usually
miss, and when it hits it ends the question outright and saves the wider search.

**Read a near-hit for its actor, not only for its topic.** A search that lands
on a passage covering the candidate's subject is usually the end of it — and
occasionally it is the most valuable finding of the pass instead. A skill
states its rule for the role it had in mind, and the situation that produced
the candidate may have put its reader in a different one. A rule written for
something that reads a record can be exactly wrong for something that reads
and then writes it back. A rule written for whoever authors a check can be
silent about whoever later reads its output. From the grep that found it, "the
library covers this" and "the library covers this for somebody else" are the
same result, so the question after a hit is not whether the topic is there but
whether the *actor* is. When it is not, the change is one paragraph inside the
passage you just found — cheaper than anything else you were considering, and
worth more, because a rule that is right for one role and quietly wrong for
another does more damage than a rule that is merely absent. The reader in the
wrong role has already been answered.

**And the second axis is the moment, not only the role.** The test above can pass — same
reader, same job — and the passage still miss, because it was written for a different point
in time. A rule about composing a report *after* the work assumes a writer who can revise
before anyone sees it and a reader who can reply; the same reader watching a surface *while*
the work runs has neither, and may act on what they are told before the work finishes. Same
topic, same role, different moment, and the consequences that follow are ones the covering
passage has no way to state. So ask a hit both questions — is my actor in here, and is my moment? — because
from the grep they look identical. The two axes do blur where a different moment brings a different
emitter with it; what tells them apart is whether the *reader* is in the same position, and a reader
who can still act on what they are told is not.

Expect that search to succeed. On a library this size the ordinary outcome of
checking a candidate is that something already covers it, sometimes better than
the draft would have — and a session that hits coverage three or four times
running starts reading its own filter as failure rather than as the filter
working, and goes looking for something it *can* land. That is how the bar gets
lowered by someone who never decided to lower it. Four candidates dropped for
coverage is a pass that worked, and it ends with nothing opened.

**Which skill owns it is decided by neighbours, not by subject.** Read the
candidate file's section headings and ask whether yours reads as a sibling or as
a visitor. Filing into the least-wrong skill is not parking it safely — it is
invisible to everyone who needed it.

**Then check the `description` would route someone to the section you wrote.**
It is the only always-loaded part of a skill, so it is the entire routing
surface, and a new section in a file whose description never mentions the
question it answers is unreachable while every suite stays green. The 1024
character cap is enforced by the format itself; past it, a new trigger has to
displace an older one rather than join it.

**A description with no room left is evidence about fit, not only about space.**
Displacement frames a full description as a budgeting problem — something loses
so the new trigger can join — and that framing takes for granted that the skill
you picked is the right one and merely crowded. It is worth testing, because a
description is a compressed statement of a skill's scope, and one that has been
saturated for a while describes a skill whose scope is saturated too. A lesson
that will not fit into the sentence often does not fit inside the skill either.

When the cap bites, ask the fit question before the budget one: is there another
skill where this lesson is the *general* case, with the one you first reached for
holding only its sharpest instance? That reframe is common, because the skill a
lesson occurs to you in is the one you happened to be using when it bit. Re-homing
costs a cross-reference from the original section — one sentence, no description
budget — and both skills end up more accurate than a displacement would leave
them. It also matters more here than it would in your own repository: a
displacement deletes a trigger other people are relying on to reach a section you
may never have read, and your pull request is the only place that loss is visible.
Name the other candidate homes and say why each is worse, in the pull request
body, before proposing that a maintainer spend a trigger.

**State the mechanism as its own claim, separately from the fix that works.**
A pull request usually opens with a sentence of the form *X rejects Y because of
Z*, and by the time it is written the fix has been smoke-tested, so the sentence
reads as settled. The outcome is settled. The mechanism is a second claim with
its own evidence, and the maintainer checks it against the source of whatever
did the refusing — because a fix that works by a route the diagnosis did not
name, a fallback or a default or a second code path, lands a side effect the
diagnosis cannot predict, and it gets found after the merge. So name the
mechanism from the refusing program's own source or its exact message, and say
which of the two you have. If the change deletes a test, quote what it guards —
its docstring or its name — in the pull request and say why that is wrong now: a test whose docstring predicts
your change's side effect is the first thing a review reads, and deleting it
without a sentence reads as not having read it.

**Expect the commit to touch most of `docs/`.** The pre-commit hook regenerates
the site, every page carries a version and a build timestamp, so a one-file edit
lands as comfortably a hundred files. That is correct rather than damage — the
site is served straight out of `docs/`. Do not trim them back out, and do say in
the pull request body which files are the change and which are the regenerated
site.

**And that is why a branch left waiting goes bad rather than merely stale.**
Every branch carries a full regeneration, so every branch conflicts with every
other one the moment either lands — in files where both sides look equally
authoritative, because each is internally consistent with its own branch's
source. Resolve those to your side and the merge is textually clean, the suite
is green, and the published rendering of whatever landed while you waited is
silently gone.

So when a pull request sits, or a review asks for a change days later: merge
`upstream/master` into the branch, settle the source-side conflicts properly,
keep **both** `UPDATES.md` entries rather than choosing one, and resolve every
file under `docs/` by **regenerating from the merged tree** — never by taking a
side and never by hand-merging. Say in the merge commit that `docs/` was
regenerated rather than resolved. `resolving-merge-conflicts` owns the general
form; here it is not hypothetical, it is what the second merge on a long-lived
branch in this repo consists of.

## A declined command is reported, not routed around

This skill's pipeline is a sequence of git and platform writes — fork, branch, commit,
push, open the pull request — and a permission layer can decline any one of them on its
own, without the underlying command ever running. It does not look like the failure it
most resembles, and telling the two apart is the only hard part: **a refusal is announced
before the command runs and produces no output from the command at all, while an auth
failure comes back *through* it, carrying a remote's status line.** No output from the
command means there is nothing to re-authenticate, so do not go rotating credentials or
switching accounts over it.

What follows is the part that costs. A declined step usually leaves a plausible-looking
way to get the same result by other means — ask someone else to run it, carry the text
across by hand, work the change in somewhere it was not reviewed. For this skill's
reader, who does not own the repository and cannot land anything alone, the damage is not
a change that ships unreviewed. It is a second copy of the work circulating outside the
pull request that was supposed to carry it: the maintainer meets the same lesson twice
through two channels, and the copy that is not in the branch is the freeze problem above
arriving by another door — it exists somewhere that no update will ever reach.

So report it: name the step that was declined, say what is staged behind it, and stop.
The candidate has not shipped and stays in `## Pending`. Describing anything as
contributed, merged, or deployed at that point is false, and
`routing-around-capability-gaps` owns why quietly finding another route is the worse of
the two available failures.

**Being told to contribute it is not authorization to contribute it by another
channel.** The approval gate above ends with a person saying yes, and that yes is
still in hand when the push to the fork, or `gh pr create`, comes back declined. It
reads as authorization for the *outcome*: they wanted the maintainers to have this,
and pasting the section into an issue, a discussion, or an email does get it to
them — creating the second copy described above, now under an approval nobody asked
for it.

What they said yes to was a *step*: a branch on your fork, and a pull request opened
from it under their name. What you are now holding it up as is an *outcome*, and the
two only come apart at the moment the step is refused — which is when nobody is
looking for the difference. The question that separates them is about the step you
are about to substitute, not about the goal it serves: **is this how you would have
sent it if `gh pr create` had worked?** Nobody pastes a diff into an issue while the
pull request is available. The yes is not spent, and it does not expire — it is still
waiting for a session where the command runs, and a second copy in an issue is the
one thing that can make it unusable.

**Write this pipeline as one call per step, so a refusal names its own subject.** The
discriminator above still works on a bundled call — a declined `git add && git commit
&& git push` produces no command output either way. What it cannot tell you is *which*
of the three was the subject, and that is what the report needs. So keep them apart:
the commit apart from the push, the push apart from `gh pr create`. Never take a
bundled refusal apart afterwards to find out which piece it was;
`routing-around-capability-gaps` owns why, and the short version is that each piece is
another attempt at a step that may never have been permitted. A bundled call that was
declined is reported as declined, whole.

## A step that worked is a measurement, not a property

The section above treats a refusal as the surprising event and permission as the resting
state. Both move. `revalidating-decisions` owns the general form — why the premises that
*block* you get recorded with a way to reopen them while the ones that *permit* you get
recorded nowhere, and why an outcome you can observe is not a capability you have. Read it
there; what follows is only what is specific to this pipeline.

The fork push, `gh pr create`, and every git write between them were permitted on the pass
that last used them, and that is a fact about that pass. Because they sit at the *end* of
this pipeline, an unrecorded permission that has lapsed is discovered after the reading, the
drafting, the approval gate and the commit have all been spent — the most expensive place to
meet a refusal. One `--dry-run` at the start costs nothing and moves that discovery to the
front.

Treat a refusal met there as a reading rather than a verdict, too. Retry once after doing
other real work, never by re-spelling the same call — a permission has flipped inside a
single session before, in both directions, and *declined twice, minutes apart* tells the next
reader far more than *declined*. And a dry run does not stand in for the write it rehearses:
`--dry-run` and the real command have disagreed in the wild, so a clean dry run says the
plumbing works, not that the write itself is cleared. Measure the write when the pipeline
actually needs it, and expect that measurement to be one pass stale by construction.

The trap specific to a contributor is that the work can land without you. A maintainer
applies the lesson themselves after reading it in an issue; another contributor sends the
same observation. The branch is merged and the section is in the file, and from a cold start
that is indistinguishable from your own pipeline having worked. Record what actually
happened — *the change landed, my push was declined* — because the repository's state will
never say so, and the next pass will otherwise credit itself with a step it never ran.

## Safety rails

- **Never push to `LeSplooch/tbaguette-skills` directly.** Contributions go
  through a fork and a pull request. A push that unexpectedly succeeds is a
  reason to stop and check what account is active, not to carry on.
- Never force-push, never rewrite published history.
- Never open a pull request without the approval gate above.
- Never commit red, and never open a pull request on red.
- Always `fetch upstream` and branch from `upstream/master` immediately
  before editing — the repo moves.
- The queue file is personal state. It never gets committed to TBaguette.
- A refused step is reported to your reader and its candidate stays in `## Pending`.
  Write the steps that **ran** into the pass's own note as well, dated — a permission is
  a measurement with a date on it exactly as a refusal is, and only one of the two is
  ever written down. Credit a step only if you watched its command run; a change that
  reached the repository by some other route says nothing about whether yours can.
- The install directory is a read-only dependency. Nothing writes to it
  except `keeping-tbaguette-current`.
- When genuinely unsure whether something clears the agnostic bar, leave it
  in `## Pending` for a later pass rather than pushing a borderline call
  under time pressure — with the premise of that deferral written into its
  `Sketch:` line, so the next pass can tell a wait from a decline. Twice on
  unchanged inputs and it gets settled rather than re-read.
- Settling one needs somewhere to put it. Give the queue file a `## Settled`
  section between `## Pending` and `## Shipped`, and move the entry there with
  its date and the one thing that would reopen it — a second sighting in another
  project, a maintainer saying the covering skill does not in fact cover it. A
  negative finding recorded only in your own head, or only in the conversation
  that produced it, is a question that looks unanswered from every later pass:
  one already answered "no" and one nobody has looked at are identical from a
  cold start, and only one of them is worth the investigation again.
