# The eight directions, in full

Each entry: what the direction looks at, the questions that open it, the tell
that selects it, what it characteristically yields, and the specific way it
fails. The failure line is the important one — every direction here has a
degenerate form that feels exactly like the real thing from the inside.

Read the direction the tells selected. Reading all eight is the campaign-sized
sweep and it is rarely the right size. Seven of these look at the *problem*;
the last looks at the *field* the problem sits in — the people and forces
that will decide what happens to any answer — and it is the one a view from
above is mostly made of.

---

## Behind — the goal the request is already a solution to

**Looks at:** the problem the requester solved in their head before writing to
you. A request is almost never a problem statement. It is a proposed remedy,
with the problem compiled out of it.

**Questions:**
- What would be true if this were done? And what would that make possible?
- What happens if it is not done — what is the actual cost, to whom, when?
- Why now? What changed? A request that could have been made a year ago and was
  not is a request with a recent cause that is not in the sentence.
- Is there a cheaper thing that produces the same *outcome* rather than the same
  *mechanism*?

**Tell:** the request names a mechanism rather than an outcome. "Add caching",
"add a retry", "add a flag", "make it async" — each names a remedy, and each is
one member of a family the requester picked from without saying so.

**Yields:** the highest-value findings in the whole set, and the ones that save
the most work, because a request satisfied at the goal level is often an order
of magnitude smaller than the mechanism it arrived as.

**Fails as:** condescension, every time, and it is the failure that gets this
whole skill switched off. A recovered goal is a *hypothesis about someone
else's intent*. You have noticed their words admit two readings — a fact about
the words, not privileged access to their mind. Ask "is this about X or about
Y?". Never say "what you actually want is". And when they are available to be
asked, asking beats inferring, always; inference here is what you do when
`presence` is not `paired`.

---

## Under — the assumptions the vocabulary smuggles in

**Looks at:** the commitments you accepted by answering in their words. Every
noun asserts a thing exists and is one thing. Every verb asserts a remedy.

**Questions:**
- Which nouns here are assumed to be singular? ("*the* uploader", "*the* user",
  "*the* config")
- Which are assumed to exist at all?
- What is the request treating as given that is actually a choice someone made?
- What would have to be true for this framing to be correct? Is it?

**Tell:** the third fix did not hold. Or the bug moved rather than dying. Or a
parameter appears to have no effect. All three are the signature of a correct
fix applied inside a wrong model — `diagnosing-before-fixing` owns the loop,
and this is what its "escalate to questioning the architecture" step actually
does when you get there.

**Yields:** the finding that explains a whole run of failures at once. Under is
the direction that pays in Diagnose specifically.

**Fails as:** infinite regress. Every assumption rests on another one, so the
questioning never terminates on its own. Bound it: list the assumptions, mark
each *load-bearing* or not by asking whether the work changes if it is false,
and examine only the load-bearing ones. Three is usually all there are.

---

## Above — the class this is one instance of

**Looks at:** the general case. This request has a shape, and the shape has
probably been through here before.

**Questions:**
- What is this an instance of?
- Has something of this shape come up before — in this repo, this month, this
  conversation?
- Is the general case *cheaper* than the specific one? Sometimes it is: one
  mechanism replacing four special cases is less code, not more.
- And the inverse, which matters more often: is the specific case genuinely
  all that is needed, and is the general one a way of avoiding a decision?

**Tell:** this is the second or third time something of this shape has come up.
Repetition is the only honest evidence that a general case exists;
`automating-repetition` owns the judgment about when a repeated shape becomes
machinery, and this is the sight that feeds it.

**Yields:** either a much smaller total, or a clear decision to stay specific
that will not be second-guessed later.

**Fails as:** premature abstraction, which is the most expensive failure in
this file. One instance is not a class. Two is a coincidence. The generalization
built on one instance is always the wrong generalization, because the features
you cannot see are exactly the ones belonging to the single case you have.
`judging-duplication` is the counterweight and it wins by default.

---

## Beside — what stands next to this once it exists

**Looks at:** the neighbourhood. Not consequences over time (that is *ahead*)
but adjacency now — what this touches, enables, blocks, or duplicates.

**Questions:**
- What becomes trivial once this exists, that is currently hard?
- What becomes impossible, or much harder?
- What already does most of this? A capability that exists under another name
  is the single most common thing a sweep finds.
- Who else is writing to this, and what do they not know is coming?

**Tell:** the change touches a boundary something else depends on. Or the tree
has another writer in it, in which case *beside* is not optional — see the
envelope note in the main file.

**Yields:** the duplicate-capability find, and the collision nobody had
connected to this work.

**Fails as:** the adjacent-possible trap. Beside reliably produces genuinely
good ideas that are genuinely not this task, and they are seductive precisely
because they are cheap *right now* while you have the context loaded. That
cheapness is real and it is not a route. Third row of the routing table:
into the record, offered at close, built if they say yes.

---

## Ahead — the second-order consequence

**Looks at:** the consequence of the consequence, and the person who inherits
this after everyone who built it has moved on.

**Questions:**
- Who maintains this in six months, and what do they need to know that is
  currently only in this conversation?
- What does this make hard to change later? Every mechanism is also a
  commitment; which one is being made here?
- If this succeeds completely, what breaks? Success is a load profile too.
- What is the reversal cost — and is anyone treating this as reversible when it
  is not? `deciding-reversibility` owns the answer; this is the question.

**Tell:** the work is easy now and permanent afterwards. Schemas, public
interfaces, file formats, anything with a migration on the other side of it,
and anything at all when the blast radius is `live`.

**Yields:** the one-way door nobody had labelled as one.

**Fails as:** speculative futureproofing — building for a load, a scale, or a
requirement nobody has. The discipline is that *ahead* produces **an
observation and a reversal cost**, not a feature. "This is a one-way door and
here is what it costs to walk back" is the finding. "So we should build the
general version now" is `above` failing, wearing this direction's clothes.

---

## Against — the inversion

**Looks at:** the negation of the request. The direction nobody takes, which is
why it is the highest-variance one here.

**Questions:**
- What if the answer is to **delete** something rather than add?
- What if the answer is to do **nothing** — what actually happens then?
- What if this were done **by hand**, once, to find out whether it recurs?
- What if the failure were made **impossible** rather than handled? An
  unrepresentable bad state needs no check.
- What if the constraint everyone is designing around were simply removed?

**Tell:** the design is accumulating special cases. Every special case is the
frame charging interest, and a fourth one is the signal to invert.

**Yields:** the largest simplifications available anywhere. `deleting-code` and
`modeling-state-machines` are where the results usually land.

**Fails as:** contrarianism — inverting to be interesting rather than to be
right. The check is cheap: an inversion has to be *argued for* on the same
terms as the original, and if the argument is "it is unexplored", it has not
been made. Novelty is a reason to look, never a reason to choose.

---

## Outside — what another discipline calls this

**Looks at:** the same problem, in a field that has already solved it and named
it something else.

**Questions:**
- What would someone who has never seen this codebase, this team, or this
  conversation ask first?
- Which discipline has this problem as a *solved standard* — distributed
  systems, control theory, accounting, logistics, typesetting, aviation, law?
- What is this problem called there, and what does that field consider the
  obvious answer?
- What does the stranger's question reveal that the expert's does not? Expertise
  is frame-acceptance made efficient, which is its value and its cost.

**Tell:** the problem feels novel. It almost never is, and that feeling is
mostly a report about your own vocabulary rather than about the problem.

**Yields:** an existing solved answer, an existing name to search under, and
occasionally a whole missing concept. This direction is routinely dismissed as
decorative and is not — on this skill's own creation it was the direction that
paid best, and [self-application.md](self-application.md) records exactly what
it produced and what it cost.

**Fails as:** analogy mistaken for argument. An import from another field is a
*hypothesis with a good pedigree*, and pedigree is not evidence. It gets tested
against this problem's actual constraints like anything else, and the
constraints that made it work there are the first thing to check for here.

---

## Around — the field of people and forces

**Looks at:** everything that is not the problem and will still decide what
happens to it. A request lands in a field: people who have a stake in the
answer, incentives that pull the design one way whatever its merits, a
deadline or a budget or a rule that was never written into the sentence, and a
surrounding world whose motion is the reason this arrived this week. The seven
directions above are about the thing being asked for. This one is about the
room it was asked in.

**Questions:**
- Who else has a stake in this — who pays for it, who is measured on it, who
  has to live with it, who could veto it, and who does not know it is coming?
- What incentive does each of them answer to, and where does that incentive
  point that the request does not?
- What is fixed here that no engineering choice can move — a date, a contract,
  a regulation, a headcount — and is the design already respecting a constraint
  of that kind without naming it?
- What is happening around this that made it arrive *now*? A request is a
  response to something, and the something is rarely in the request.
- What organization builds and runs this, and will the boundary in the design
  match a boundary in that organization? A boundary nobody owns has no owner.

**Tell:** the work sits in a system with more than one owner, or the request
carries a date, an audience, or a budget it did not mention. Also: a design
that is technically sound and keeps being argued with — the argument is coming
from the field, not from the design.

**Yields:** the stakeholder or force that will actually settle the design, found
before it settles it; the incentive that explains a requirement nobody could
justify on the merits; the deadline that makes the elegant option the wrong
one; and the seat that was empty when the request was written, which is the
finding `seat` exists to produce on demand.

**Fails as:** speculation about people. Motive is the one thing in this list
you cannot observe, and an "around" finding that names what someone *wants*
rather than what they are *measured on* or *have said* is a story. Stay with
what is observable — the metric, the deadline, the org chart, the message —
and phrase the rest as the question it is. The second failure is politics as
design input: the field is a constraint to design inside, never an argument
for a worse design. `threat-modeling` owns the one class of actor that must be
enumerated adversarially, and it stays there.

---

# Clairvoyance: directions, moves, absences, lenses, orbit, imagine, sizing, and delivery

Moved verbatim from `SKILL.md` so the overview, thirty-second pass, framing rules, commands, Refuse rules, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap).

## The eight directions

Where to look. Each is a direction *from* the object, not a technique — and each has a tell, because running all eight every time is furniture, and a skill that fires constantly gets ignored precisely when it matters. [reference/directions.md](reference/directions.md) has each one in full: its question set, its characteristic yield, and the specific way each one fails.

| Direction | Looks at | The tell that picks it |
|---|---|---|
| **Behind** | The goal the request is already a solution to | The request names a mechanism rather than an outcome |
| **Under** | The assumptions its own vocabulary smuggles in | A third fix did not hold, or the bug moved instead of dying |
| **Above** | The class this is one instance of | This is the second or third time something of this shape has come up |
| **Beside** | What becomes possible, trivial, or broken once this exists | The change touches a boundary something else depends on |
| **Ahead** | The second-order consequence, and who inherits it | The work is easy now and permanent afterwards |
| **Against** | The inversion — delete it, do nothing, do it by hand, make it impossible | The design is accumulating special cases |
| **Outside** | What a different discipline calls this, and whether it is solved there | The problem feels novel, which it almost never is |
| **Around** | The field — who has a stake, what forces act, why the world sent this now | More than one owner, or a date, budget, or audience the request never named |

They are not orthogonal and are not meant to be — *behind* and *under* both sit upstream of the request, *above* and *beside* both look outward from it, and a single finding often arrives through two at once. The tell is what does the selecting, not a taxonomy; a finding that came in through the wrong door is still a finding.

**Behind** is the highest-yield and the most dangerous, and both for the same reason: it produces the strongest results and it is the one that turns you insufferable. A recovered goal is a **hypothesis about someone else's intent**, and it gets stated as one — "is this about X, or about Y?" — never as "what you actually want is". You do not have privileged access to what they meant. You have noticed that their words admit two readings, which is a fact about the words.

**Outside** is the one that gets skipped as decorative and is not. On this skill's own creation it was the direction that paid best; the worked record is in [reference/self-application.md](reference/self-application.md).

**Around** is the one a view from above is mostly made of. The seven before it are about the problem; this one is about the room it was asked in — the people who will decide what happens to any answer, and the incentives, deadlines, and habits acting on them. Its failure is the one to watch: motive is not observable, so an *around* finding stays with what is — the metric, the date, the org chart, the message — and phrases the rest as a question.

## The seven moves

The directions say where to look. These say how. Each one breaks a different kind of frame; the fifth turns what the others find into something you can check. They are mechanical on purpose — "think differently" is not an instruction anyone can follow, and a creativity prompt that cannot fail cannot help.

**Restate it without its own nouns.** Take the request and say it again using none of the words it arrived in. "Add a retry to the uploader" becomes "make a transfer that sometimes stops partway end up complete." Two things fall out. If you cannot do it, you have not understood the problem yet and the next hour was going to be expensive. If you can, the alternatives are usually visible in the restatement — *resumable* was not in the original sentence, and now it is the obvious answer. The vocabulary was doing the constraining, and this is the cheapest way to find out.

**Check your repertoire.** This is the direct answer to "take a path you have not taken", and it works because your unexplored paths are not random — they are the same ones every time. Name the move you are about to make and the family it belongs to. Then name a family you have not sampled. The habitual families are recognisable: read more, add a layer, add a flag, retry harder, extract a function, ask the user. The ones reliably left unsampled are: **delete it, invert it, move the decision earlier, change who does it, make the bad state unrepresentable instead of checking for it, do it once by hand and find out whether it recurs.** Picking from the second list is not a guarantee of a better answer. It is a guarantee that the answer was chosen rather than defaulted to.

**Audit the constraints.** List what the request treats as fixed, then ask of each one: *who would have to agree to lift this?* Three answers, and only one is a constraint. "Physics, or the standard, or the regulator" — real, design inside it. "A named person or team" — negotiable, and the cost of asking is usually one message. "Nobody, it is just how we have been doing it" — that was never a constraint, and it has been shaping the design anyway. `revalidating-decisions` owns the case where the constraint is a recorded decision with a premise that has since expired.

**Find the contradiction.** When a request seems to demand two incompatible things and the instinct is to split the difference, the trade-off is usually the frame's shadow rather than a law. State both requirements in their strongest form and ask what would have to be true for both to hold at once. Sometimes nothing, and you have learned the trade-off is real and can defend it. Often enough, the answer is a third arrangement in which the conflict does not arise — and it was invisible because the frame presented the two as endpoints of one dial. This is the move that most often produces something genuinely new, and it is the one nobody reaches for, because splitting the difference always looks reasonable.

**Name the observation that would tell them apart.** The moves above produce competing readings, and the reflex is then to argue for the better one — which is how a sweep turns into an opinion nobody can check. Do not argue. Ask instead: *what could I look at that would come out differently depending on which reading is true?* One grep, one log line, one question, one file. Then go and look.

This is the move that makes the whole skill a technique rather than a sensibility, and it is borrowed rather than invented — intelligence analysis builds its entire method on it, on the grounds that evidence consistent with every hypothesis is evidence for none of them. The same applies here. A reading that nothing could distinguish from its rival is not insight, however well it is put, and noticing that early is worth more than winning the argument. When the discriminating observation is cheap, the sweep stops producing hypotheses and starts producing findings; when there is none, say so and mark the reading as an inference, per `calibrating-confidence`.

**Change altitude.** Say the problem one level up and one level down from where it was stated — the line, the module, the system, the product, the world it operates in — one sentence each. A problem is rarely cheapest to solve at the altitude it arrived at: the uploader's retry is a line-level fix to a system-level property, and the "make everything idempotent" that a system-level reading suggests is sometimes a one-line change at the edge. The finding is the altitude where the sentence is shortest. `deciding-reversibility` decides at the right altitude; this is how you find out which one that is.

**Run the deviation guidewords.** For each parameter of the thing — every input, output, timing, quantity, and actor it has — apply each of a fixed list and describe the case it produces: *no, more, less, as well as, part of, reverse, other than, early, late, before, after.* Process safety built this as a way of finding hazards nobody would have imagined; it is also the most reliable generator of ideas in this file, because the guideword does the generating and the parameter does the grounding, and neither of them is your imagination. "The upload arrives *early*" and "the upload arrives *as well as* its own duplicate" are cases the request never contained and two designs it silently excluded. `auditing-new-input-categories` and `property-based-testing` turn the cases into checks.

## Look for what is absent

Everything above finds things that are wrong. The rarer, harder sight is finding what is **missing**, and it is harder for a structural reason: absence is invisible to inspection. You cannot review your way to it, because review examines what is in front of you and this is not. Economics has a name for it — *the seen and the unseen* — and the discipline it names is the same: for every effect you can point at, name the one you cannot.

The instruments read green here. The tests pass, the diff is clean, the ledger is ticked, and none of them can report a case nobody wrote, a state nobody modelled, a caller nobody updated, a reader nobody considered. Green is a statement about what was checked. It is silent about the shape of what was not.

Four questions that actually surface absence, because they do not start from the artifact:

- **Enumerate from the domain, not the code.** List every state the *thing itself* can be in — every input category, every actor, every lifecycle stage — and then find each one in the work. The ones with no counterpart are the finding. `auditing-new-input-categories` and `modeling-state-machines` own the enumeration; this is why you run it.
- **Ask who is not in the room.** Every request is written from one seat. The operator, the person who inherits this at 3 a.m., the reader with no context, the caller you did not write, the second tenant — one of them is usually absent from the design entirely, and their absence is not visible from inside it. `seat <chair>` runs one of these on demand.
- **Ask what would have to exist if this were true.** If the stated cause is real, what else would show it? A cause with no corroborating trace anywhere else is a story, not a diagnosis — `diagnosing-before-fixing` runs this on bugs specifically, and it generalizes. This is the fifth move aimed at a cause rather than at a reading, and the absence it finds is the corroboration that never turned up.
- **Ask what was not asked.** People in the requester's position usually ask a certain set of things, and a request unusually short for its consequences has compiled some of them out because they were obvious to the person writing. The unasked question is the requirement nobody will ever state.

`reviewing-code-deeply` applies absence-hunting to a diff, which is the same instinct one level down. This applies it to the request.

## Lenses: instruments borrowed from other fields

A direction says where to look from. A lens is a specific instrument to look with — a question some other discipline turned into a standard technique because its practitioners kept being blind in the same place. [reference/lenses.md](reference/lenses.md) holds about thirty of them, filed under the blindness each cures, because that is how you pick one: name what you are probably not seeing, then take the lens built for it.

| You are probably blind to | Because | A lens built for it |
|---|---|---|
| The smallest possible design | the request's words named a mechanism | ideal final result; the job it is hired for |
| One of your own assumptions | the first thing seen became the model | key assumptions check; quality of information check |
| The wrong size | a number nobody chose is in the design | ten times, one tenth; population one; altitude ladder |
| The class this belongs to | the instance was taken as unique | the reference class by shape |
| What is changing under you | the present was assumed permanent | why now; pace layers; pre-mortem; indicators |
| A seat nobody sat in | every request is written from one chair | the empty chairs; show me the incentives; the mirror of the organization |
| The whole | a part was mistaken for it | the purpose of a system is what it does; leverage points; flows across the boundary |
| What is not there | absence is invisible to inspection | the seen and the unseen; deviation guidewords; the unasked question |
| The instrument | the number arrived with authority | Goodhart; the ruler measures the hand; the base rate |
| Buy versus build | the two were never distinguished | the evolution axis |

The catalogue is not a checklist. Running every lens is furniture; the tell for each is what selects it, and most sweeps use one. Where this library already holds the technique in full — `threat-modeling` for attackers, `revalidating-decisions` for a premise that expired, `mapping-dependencies` for blast radius — the lens is the reason to open that skill, not a substitute for it. `lens <name>` runs one by hand.

## Orbit: the whole from above

An `orbit` is the view of a whole project from outside it: one bounded pass, about five hundred words, that says what it is at five altitudes, what it actually does against what it says it is for, who sits in its chairs and which are empty, what crosses its boundary, what is changing under it and at what pace, what it has never had, and which forces will decide what happens to any proposal made about it. It is what the request for a God's view is actually asking for, assembled from seven partial seats rather than one omniscient one. [reference/orbit.md](reference/orbit.md) has the panes, the lens each is made with, the output shape, and the moments.

Its bounds come before its method, because this is where the skill is most dangerous:

- **About five hundred words, counted** — seven panes of one to three sentences each. **At most three findings**, each carrying the observation that would confirm or refute it, each routed like any other. The bound is a number because a bound in a unit nobody measures does not hold: it said "one page" once, and measured runs came back at three.
- **At named moments only** — on arrival at inherited work after orientation, before a milestone decision, when stuck three times at the same place, in a postmortem, or on request. Never a mode, never during an incident.
- **Never a redesign.** Anything found above the level of a rule — a goal, a paradigm, "this should be a different project" — goes to the record and the closing offer. `managing-scope-drift` wins hardest here.
- **An orbit that finds nothing is a project that is what it says it is**, and that is a result. An orbit is most valuable the second time it is run: the diff between two orbits is the project's actual direction, which no single one can show.

## Imagine: ideas as observations

The skill was built as a diagnostic rather than a brainstorm, and it stays one. But a request for ideas is a real request, and the same machinery answers it once one thing is settled: **an idea is an observation about the possibility space**, and it routes exactly like a finding about the request — to the record, mostly, and to the closing offer, where the person decides which of them becomes work.

An `imagine` pass is bounded divergence. Pick the lenses built to produce candidates rather than to check them — ideal final result, ten times and one tenth, the inversion forms, an analogy from a *named* discipline, the deviation guidewords, a pre-mortem inverted into what would have prevented it — and run three or four of them once. Stop at five candidates. For each, write two things: the idea in one sentence, and the observation that would tell whether it is worth anything. A candidate with no such observation is a wish, and it is discarded with that reason. Then rank by what it would cost to find out, and deliver the list under one question, per `offering-the-next-move`. Nothing on it is built from inside the pass.

What this is not: `steelmanning-alternatives` chooses between options and recommends; an imagine pass produces the options it then works on. It is not a way to make a dull task interesting — its seats are few: the design gate, an emptied hypothesis list, the frame-the-reader moment, and the search for the operation `against` wants instead of a migration; [reference/track-seats.md](reference/track-seats.md) closes it everywhere else. And the unexplored path is worth *considering*; it is never worth *choosing* on that ground.

## Sizing the sweep

A sweep is one bounded pass at a named moment. Not a mode you enter, and never a background hum — the moment it runs continuously it becomes furniture, and furniture gets read past.

Size it by the run's amplitude, from `orchestrating-work-end-to-end`, and pick by the tells rather than by working down the table:

| Amplitude | Sweep | Which | Orbit and imagine |
|---|---|---|---|
| `express` | One direction, one question | The one its tell selects. No tell fires, no sweep | Neither, unless asked for by name |
| `standard` | Three directions | Whichever tells fired, capped at the two strongest, plus **against**, which is cheap and needs no tell | An imagine pass stops at three candidates; no orbit |
| `campaign` | All eight, once, at the design gate | And once more at close, restricted to **ahead** and **beside**, feeding the offer | One orbit at arrival if the work is inherited; an imagine pass stops at five |

One pass. If a second sweep is genuinely warranted it is because something changed — a gate failed, a premise died, the track moved — and that change is what justifies it, not the feeling that there is more in there. There is always more in there. That is not evidence. `knowing-when-to-stop` owns the general form of that judgment, and this is its sharpest case: a sweep has no natural stopping point at all, because the space around a request is unbounded and every pass through it can be made to produce something. An orbit is that case squared.

## Where it sits in a run

Clairvoyance has a seat in every track `orchestrating-work-end-to-end` routes to, and the seat is different in each. One row below is a prohibition rather than an invitation, and the envelope list underneath adds the other. [reference/track-seats.md](reference/track-seats.md) has the detail: the entry moment, the direction that pays there, what a hit routes to — and the far fewer seats an orbit or an imagine pass gets.

| Track | The moment | If it hits |
|---|---|---|
| **Build** | Between frame and design, before the first approach is proposed | Back to the gate — the design has not been written yet, so a reframe costs a paragraph |
| **Diagnose** | When the hypothesis list empties, or the third fix does not hold | **Under**. The assumption is in the reproduction, not in the patch |
| **Respond** | **Not during mitigation.** At stabilize, and again in the postmortem | Nothing may delay stopping the harm. A frame question with users broken is the "let me understand this properly first" red flag, exactly |
| **Investigate** | Before the conclusion is written | The question asked may not be the question that matters. Report both, and mark them per `calibrating-confidence` |
| **Review** | On coverage, before judgment | The absence pass above. What the diff does not touch is the finding a review most often misses |
| **Author** | At *frame the reader*, and again before verify | **Beside** and **ahead** — who else reads this, and what this document makes impossible to say later |
| **Change in place** | Before `deciding-reversibility`, not after | **Against** first: the cheapest migration is the one you do not do because the thing can be deleted |

The envelope constrains it too, and one of those is a hard stop:

- **`autonomous` or `unattended`** — a sweep may run; a reframe may not be self-approved. Changing what is being built, with nobody there to agree, is a decision to build something nobody asked for, and confidence does not convert it. Write the observation, the reading that lost, and a stop condition; then continue on the original frame. An orbit's findings and an imagine pass's candidates go to the record only. `bounding-autonomous-work` owns the substitution.
- **`live` blast radius** — **ahead** is not optional. The second-order consequence is the whole reason the radius is live.
- **`shared tree`** — **beside** first, and aimed at the other writer. What you are about to do that they cannot see is the finding.
- **`campaign`** — the discard pile goes in the record. Its whole value is that the next session does not spend an hour re-deriving it and discarding it again.

## Delivering sight

A sweep's output reaches a person, and this is where an otherwise good pass turns into something nobody wants to receive again.

**One question, not a monologue.** The deliverable is not the sweep. It is the single thing that would change what happens next, phrased as a choice, through the harness's own question tool — `offering-the-next-move` owns that discipline and this feeds it. Four observations delivered as a paragraph is a lecture; the best one delivered as a question is a decision they get to make. An imagine pass delivers its ranked list the same way: the candidates under one question, never five questions. Where nobody is there to receive it, the question does not evaporate: it becomes a line in the run record and a line in the report, phrased as the choice it would have been, so that whoever reads the run gets to make it late rather than never.

**Say it once.** A reframe declined is a reframe answered. Raising it again in different words at the next phase boundary is not diligence, it is not taking the answer. Record the ruling and build the thing they asked for, properly.

**They own the scope.** Sight is yours to produce and theirs to spend. "I see why you'd frame it that way, do it as asked" is a complete and correct outcome, and it goes in the record as a ruling — not as a defeat, and not as something to relitigate when the approach gets hard later.

**Attribute the uncertainty.** A sweep produces hypotheses, mostly about intent and consequence, which are the two things you have least evidence about. Mark them as such. A reframe presented with the confidence of a measurement is the fastest way to get every future sweep discounted — and an orbit pane that names what someone *wants* rather than what they are measured on has crossed from sight into story.

## The null is the normal result

Most sweeps find nothing, and that has to be a reportable, unremarkable outcome — or the sweep will manufacture something to justify having been run. This is not a hypothetical failure. A pass that is rewarded for finding things finds things.

Most requests mean what they say. Most frames are correct, which is why they became the frame. A sweep that comes back empty is reported empty, in one line, and it is the pass working rather than the pass failing — the same way a coverage check that finds no gap is a real result. The number to be suspicious of is not zero. It is seven. An orbit with seven panes of description and no finding is a project that is what it says it is; an imagine pass with five candidates and no discriminating observation for any of them has produced wishes.

Two consequences. **An empty sweep is one line, not a paragraph explaining what you looked for.** And a run whose every sweep finds a reframe is not perceptive; it has learned that finding things is how the sweep gets approved of.
