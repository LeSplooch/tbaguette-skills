---
name: tending-tbaguette
description: Use at the start of every conversation, in any repo, to capture project-agnostic lessons while using TBaguette — generalizable corrections, skill gaps or wrong assumptions, missing judgment calls, edited installed plugins, or contribution questions. Covers the agnosticism bar, lightweight capture, scrubbing identifying details, picking the right skill, the per-PR human approval gate, fork-and-PR submission, restoring dirty installs, declined commands, and updates via keeping-tbaguette-current.
user-invocable: true
argument-hint: "[lesson or review]"
---

# Tending TBaguette

## What this is

TBaguette is a library of project-, stack-, and language-agnostic skills.
It only gets better if it keeps absorbing what actually gets learned in
real work — and that work happens in *your* conversations, about *your*
projects, almost none of which have anything to do with TBaguette itself.
The lesson is right there in the transcript for about ten minutes, and
then it is gone.

This skill is the always-on watcher that catches those moments, and the
route that turns a caught moment into a pull request against the published
repo.

Two clearly separate jobs, on two different clocks:

- **Capture** — cheap, constant, every conversation. Notice something,
  write two sentences to a queue file, get back to whatever you were
  actually doing. This must never derail the current task.
- **Contribute** — occasional, at a natural breakpoint, and never without
  an explicit yes. Turn queued candidates into a real pull request.

Capture is meant to start at conversation turn one. When this skill gets
invoked partway through instead, it runs a one-time catch-up first — see
"Starting mid-conversation" — before settling into the same ongoing watch.

## Why a pull request, and never an edit in place

<EXTREMELY-IMPORTANT>
No TBaguette skill gets changed by editing the installed copy. A change to
a skill goes upstream as a pull request, or it does not happen. There is no
"just this once" branch of this rule and no size of change that is below
it.
</EXTREMELY-IMPORTANT>

Three separate things make that the rule, and they stack:

**The licence.** TBaguette is free software under the GNU General Public
License, version 2. Be precise about what that does and does not compel,
because a rule defended with a false reason is a rule that collapses the
first time someone checks. GPLv2 says that if you pass a modified copy on
to anyone else, you must pass it on under these same terms, with source.
It does not oblige you to send anything upstream; a change you make and
keep entirely to yourself is yours to keep. What the licence establishes is
the *direction* the project runs in — improvements stay free and stay
shared — and this skill is how TBaguette makes that real rather than
nominal. It ships inside the plugin on purpose: every recipient of the
software also receives the means to send changes back, so the share-alike
promise has a working route rather than only a legal one.

**The freeze.** This is the mechanical one, and it bites immediately. The
installed plugin is a git clone, and `keeping-tbaguette-current` refuses to
update a clone with local changes — it will not discard your work to force
an update through. So a hand-edit does not merely sit there. It pins your
entire install at that commit, silently, for as long as it exists. You
traded every future skill in the library for one local edit, and nothing
announces the trade.

One specific wrong belief is what makes people comfortable doing this, and it
is worth naming because it is the one they actually hold: *the next update
will quietly overwrite my edit anyway, so it is temporary.* It will not, and
it is not. The update reads the tree before it touches anything and backs off
rather than discarding your work. The edit is not a sandcastle waiting for
the tide — it is a wedge holding the door shut, and it holds until somebody
removes it by hand.

**The direction of travel.** An edit that stays local decays. Upstream
moves, your copy does not, and the improvement you were proud of becomes a
merge conflict nobody remembers the reason for. The same edit, merged, comes
back to you automatically — and to everyone else — the next time
`keeping-tbaguette-current` runs. That is the whole point: **your
improvements reach you through the update path, not through your working
tree.**

## Where a project-specific rule actually belongs

Most edits someone wants to make to an installed skill are not corrections to
that skill at all. They are a *local* fact — this estate is camelCase, this
service already validates upstream, this team does not use feature flags —
colliding with a library that is deliberately project-agnostic. The skill is
not wrong; it is general, and that generality is the entire reason it works
in a repo it has never seen.

A local fact has a home, and the home is not inside the plugin. It goes in
the project's own instructions: CLAUDE.md, GEMINI.md, or AGENTS.md at the
repo root, or a project-level skill living in the repo. Either one sits *above* a library
skill rather than modifying it, and that buys four things a hand-edit cannot:

- It is version-controlled where the team can see it, rather than sitting in
  one person's home directory.
- It reaches everyone working in that repo, rather than one machine.
- It survives every update, because nothing overwrites it.
- The install stays clean and keeps updating.

**Reach for this first, every time.** Then ask the separate question: is the
skill *also* wrong in a way that would be wrong in any repo? If yes, that
part goes upstream as a pull request. If no, there was never an upstream
change to make here — only a project that needed to say something about
itself.

Getting this backwards is the expensive mistake in both directions. A
collision between one project and a general rule, sent upstream, asks a
maintainer to make the library worse for everyone else. The same collision
hand-edited into the install freezes the install. The project's own
instructions are where it belonged from the start.

## The bar: what actually belongs in TBaguette

Every skill here is a **reusable judgment call or technique**, stated so it
applies regardless of language, framework, or project.
`CATEGORIES` in `site/crates/atelier-core/src/model.rs` is the live list of
what the library already covers, and reading it beats guessing.

Worth capturing:

- A correction someone gave you that generalizes past this one codebase —
  "don't do X because Y", where Y is not specific to this stack.
- Using a TBaguette skill and finding it had a real gap, a wrong
  assumption, or a case it missed. This is usually higher-value than a new
  skill and much lower-risk to land.
- A judgment call that came up, felt like it *should* have had a skill
  already, and didn't.

Not worth capturing:

- Anything tied to a specific codebase, company, product, library, or API
  that doesn't generalize. That is a note for your own project, not a skill
  for a library that has to survive being read cold in a repo it has never
  seen.
- A one-off bug fix with no reusable lesson in it.
- A fact to remember rather than a technique or judgment call to apply.

**A shape that turns up in two unrelated projects is the strongest evidence
this bar can get, and you will usually not have it.** Agnosticism is not a
property a candidate can be inspected for — from inside one project every lesson
looks general, because the features you cannot see are exactly the ones
belonging to the project. Repetition is what actually discriminates, and someone
working in one codebase has one instance by construction.

So neither manufacture the second instance nor let its absence stop you. Say in
the pull request how many times you have really seen this. "Twice, in unrelated
stacks" and "once, and here is why I believe it generalizes" are both legitimate
openings, and they ask the reviewer for different things — the first offers
evidence, the second offers an argument and invites it to be checked. A single
instance with its generalization stated outright is an ordinary contribution. A
single instance presented as a general law is the one that comes back, because
the reviewer's first question is the one it skipped.

Close calls get captured anyway. The contribute phase re-evaluates every
candidate with fresh eyes before touching anything, so a weak candidate
costs nothing to discard later. Capturing is cheap; opening a public pull
request on something half-baked is not.

Before drafting a single paragraph in the contribute phase, run an overlap grep
across `skills/` for the core mechanism and assign one explicit **four-way
verdict**:

- **`merge-into-existing`** (default) — an existing skill already owns this
  judgment family; add a concise paragraph or table row there instead of
  creating a competing file.
- **`tool-gate`** — a static check, linter, hook, or test enforces this more
  reliably than prose (`writing-agent-instructions`).
- **`new-skill`** — only when no existing skill owns the judgment family and
  at least one existing skill naturally hands off to it.
- **`drop`** — project-specific, already covered, or not generalizable; move to
  `## Settled` with the date and reason so future passes do not re-triage it.

## Non-negotiable: scrub before writing anything down

This skill runs in conversations about all kinds of things, some of them
private, proprietary, or under an agreement you did not read. **Before
capturing *and* again before contributing**, strip every identifying
detail: project names, company names, product names, internal URLs,
hostnames, business logic, anything that is not the generalizable technique
itself.

If the lesson cannot be stated without referencing specifics, it is not
agnostic enough for TBaguette. Leave it out entirely rather than sanitize
it down to something misleading. A pull request is public and permanent
from the moment it opens — there is no scrubbing it afterward, only
apologizing for it. `redacting-sensitive-output` covers the general
technique.

## Capture procedure

Queue file: `~/.claude/tbaguette-candidates.md` (or a sibling path outside
the plugin directory and any harness-protected config folder, e.g.
`~/.local/state/tbaguette/candidates.md` where `~/.gemini/` is restricted) —
deliberately outside the plugin's own directory, which every update overwrites
and which must stay clean for the reasons above. **Not** `~/.claude/skills/tending-tbaguette/candidates.md`
— that near-identical path belongs to a different, personal skill some readers
of this one also have installed, with its own separate queue and a direct-push
ending instead of a pull request. The same lesson landing in both files, days
apart, is the tell that a past session wrote to the wrong one from memory
instead of re-reading this line. Create it with **all three** headings if it
does not exist — `## Pending`, then `## Settled`, then `## Shipped`. Step 10
moves entries out of `## Pending` into one of the other two, and a file missing a heading is one
where an entry that reaches that state has nowhere to go and invents a heading
instead. `## Settled` holds the other kind of result: a candidate the coverage
check killed, or a question this skill answered "no", dated and carrying what
would reopen it — so the next pass confirms it in one command instead of
investigating it a second time from cold.

Append under `## Pending`:

```
### <YYYY-MM-DD> — <short title>
- Kind: improve `<existing-skill-slug>` | new skill
- Observed: what happened (scrubbed, per above)
- Why agnostic: the one-sentence generalization
- Sketch: rough shape of the fix or the new skill's angle
```

That is the whole capture step. Do not stop to draft the skill content
now, do not go looking at the repo now — two sentences, then straight back
to what the user actually asked for.

## An entry being worked is not distinguishable from one nobody has touched

The queue records two states — queued and resolved — and a run that starts
acting on a candidate looks, to every other reader of the file, exactly like a
run that has not looked at it yet. Two runs have picked the same entry out of
this same file and each written a full section for it: different prose,
different placement, same lesson, discovered only when both landed. The
duplication is invisible until then, which is the most expensive moment to
find out.

Before starting the contribution procedure on an entry, re-read the file and
append `- Claimed: <ISO date>` as its last bullet, in that same read-then-write
— never in a separate write, since the gap between reading and writing is
exactly where two runs collide. A claim dated today is a stop: pick a
different entry, or confirm the claiming run actually finished (its pull
request or commit will exist) before treating the mark as abandoned. A claim
with no matching result after a day is stale and can be taken. The line moves
with the entry into `## Shipped` or `## Settled`, or is simply gone once
either happens — it is bookkeeping for the queue, never part of what got
contributed.

This does not touch the other collision the same shared-queue write can
cause — a fixed, reused working path landing one run's edits on top of
another's checkout. That is a different failure with a different fix, in the
contribution procedure below.

## Detailed procedures, safety rails, and edge cases

Full walkthroughs live in `reference/` so every core rule loads intact under tight skill-body caps:

- [reference/contribution-procedure.md](reference/contribution-procedure.md) — full fork, check, ask, push, PR, and local-edit recovery pipeline. Read before contributing.
- [reference/retrospective-sweeps.md](reference/retrospective-sweeps.md) — mid-conversation catch-up and finished-work commit sweeps, when to contribute, deferral/reopen discipline, declined commands, unstable-step measurements, and full safety rails.

## The approval gate that no absent human lifts

<EXTREMELY-IMPORTANT>
Nothing gets pushed, forked, or opened as a pull request without an
explicit yes from the user, obtained through the harness's own question
tool, for this specific contribution.
</EXTREMELY-IMPORTANT>

Ask through whatever structured question tool the harness gives you —
`AskUserQuestion`, `ask_question`, an elicitation call, a multiple-choice
prompt, whatever yours calls it. Prose fallback is for the absence of such a
tool, not for convenience.

Check that absence rather than reading it off. A harness can defer its tools —
they exist and are callable, but their schemas are missing from the list until
something fetches them — so a question tool can be entirely available and still
not appear where you looked. Query the harness's own index for one by name and
then by keyword before concluding there is none; `routing-around-capability-gaps`
covers why reading a list is not the same as looking. It matters more here than
almost anywhere else, because this is the one gate this skill will not let an
unattended run substitute.

Ask **after** the edit exists and the suite is green, and **before** the
first command that reaches the network. That ordering is deliberate: asking
earlier means asking about a change nobody can see yet, and asking later
means the answer is decoration on something already published.

Put the actual content in the question — which skill, what changes, how
many lines — not "may I proceed?".

Then say what the yes *does*, because "open the pull request" names an
intention rather than an outcome. Short bullets, inside the question itself,
naming what will exist afterwards that does not exist now:

- a public fork of the repository under their account, if they have none yet
- a branch pushed to that fork, carrying every commit on it
- a pull request against `LeSplooch/tbaguette-skills`, open under their GitHub
  identity and readable by anyone
- a diff of roughly a hundred files, nearly all of them the regenerated site
- a maintainer who now has something to act on, which closing it later does
  not undo

Five lines, not five paragraphs — if it needs a paragraph it belongs in the
description of the change, not in the consequences. The reason to spell them
out is that the person answering is almost always approving the *change*: they
read the skill, they read the diff, they decided the lesson holds. The part
that is irreversible is none of that. It is the publication, under their name,
of a thing strangers can read and a maintainer has to answer. Someone can
genuinely want the change and still not want that today, and they can only
tell you so if the question distinguishes them.

The four options that earn their place:

| Option | What it does |
|---|---|
| Open the pull request | Push the branch and open the PR |
| Show me the diff first | Print the full diff, then ask again |
| Keep it queued | Leave the candidate in `## Pending`, push nothing |
| Drop it | Move it to `## Settled`, dated, with the one-line reason and what would reopen it |

Three things that are **not** approval, each of which has been mistaken for
it: enthusiasm earlier in the conversation about contributing to TBaguette;
a yes given for a previous contribution in this same session; and the user
having invoked this skill at all. Approval is per-pull-request. Getting one
yes does not bank a second.

**In a run with nobody there, this gate is not substituted — it is where the
run ends.** That is worth stating plainly, because the library's own
`bounding-autonomous-work` says an unanswered gate keeps its job and changes its
mechanism, and an autonomous run reading that rule alone could reason its way
into writing itself a self-approval here. It does not apply. Opening a public
pull request is outward-facing and permanent from the instant it happens, which
is the one category no confidence level and no envelope converts into a
self-answer. So an unattended run does everything up to it — the edit, the
suite, the adversarial pass, the commit on a local branch — and then stops with
the work staged and a report saying exactly what is waiting for a yes. Reaching
that point is the run finishing correctly, not failing. Anything staged for that
yes is read again, word for word, just before it is sent; the *Ask* step of
`reference/contribution-procedure.md` explains why.

## Common mistakes

| Symptom | Real cause |
|---|---|
| The install has not updated in months and nobody noticed | A hand-edit froze it; `keeping-tbaguette-current` has been declining to update ever since, exactly as designed |
| A pull request nobody can evaluate | The observation behind it was scrubbed into meaninglessness, or never included at all |
| Three unrelated changes in one pull request | Batched candidates; a reviewer who wants two of them now has to reject all three |
| The suite is red on a new skill and the new files all look right | The registry, the count, or the inbound cross-reference — none of which live in the new skill's own directory |
| A one-word description tweak turned the suite red | The description was already near the 1024-character cap the format sets; past it, a new trigger has to displace an old one |
| A pull request opened, then a correction pushed two minutes later | The approval gate was treated as the review, instead of running after one |
| A yes, then surprise at a public pull request under their own name | The question described the change and never said what approving it would create |
| A candidate captured mid-task, and the task never got finished | Capture is two sentences; anything longer is the contribute phase running at the wrong time |
| The same idea proposed twice | It was never moved to `## Shipped` with its URL |
| "Contributed to TBaguette" reported for an open pull request | Opened and merged are different states, and only one of them reaches other users |
| A well-written section that nobody ever seems to reach | It answers a question the skill's description does not mention, so nothing routes there |
| A lesson filed somewhere defensible that no reader would think to look in | Filed by its subject matter rather than beside the family of judgments it belongs to |

## Red flags

- "It's a one-line fix, I'll just edit the installed copy."
- "The next update will overwrite it anyway, so it's temporary." — it will
  not; it will stop updating instead.
- "It's only my machine, it affects nobody else." — it affects every future
  version of every skill you have, which is the opposite of nobody.
- "Keeping the install pristine is superstition." — it is not kept clean for
  its own sake; clean is the precondition for it ever changing again.
- "I'll open the PR and mention it to them after."
- "They said yes to the last one, so this one's fine."
- "I'll scrub the project name out of it later, before it merges."
- "The skill is wrong and I need it right *now*" — the fork takes ninety
  seconds and does not freeze your install.
- "I'll batch these three candidates so it's one review."
- "Nobody will notice the install is pinned."
- "The prose is in the file, so the change is done" — with a description that would never send anyone there.
- "Nobody is around to approve it, so I'll substitute the gate" — every other gate, yes; this one is the stop.
- "They already said the lesson was worth contributing" — that is a yes to the change. The fork, the branch, the pull request and their name on it are a different question, and it is the one that cannot be taken back.
