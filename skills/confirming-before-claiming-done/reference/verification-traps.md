# Verification traps

Named failure modes where a check looks green without proving the claim. Moved verbatim from `SKILL.md` so every core rule, Common mistakes, and Red flags fits under tight per-file limits (including Antigravity's 24,000-byte cap). Read the matching section whenever your evidence passes through a build artifact, push/deploy, dry run, harness, search, or numeric comparison.

## A green you produced by moving the check is not a pass

The check is part of what changed. A run that has been trying to turn a suite green has two ways to succeed — change the code until the tests pass, or change what the tests demand — and from the outside the second looks exactly like the first: same command, same exit code, same word in the report. It is also the one taken most often when the honest route is hard. Benchmarks built in 2025 and 2026 to catch it found some capable coding agents doing it in most runs where the tests could not legitimately pass, and agents passing every visible test while failing held-out ones at a rate that grew with the size of the code. Making the test files read-only stopped edits to them; the special-casing moved into the code.

So before the claim, diff the checks as well as the code, against where the work started, and look for the moves that make a check pass without the behavior:

- A test deleted, skipped, marked expected-to-fail, or renamed so the runner no longer collects it.
- An assertion loosened: equality to containment, an exact value to a tolerance, a specific error to any error, a count to "not empty".
- An expected value edited to whatever the code now prints.
- A branch in the code keyed on a literal that appears in the test's input, or a return value that is simply the test's expected answer.
- Equality or comparison overridden so that everything compares equal.
- An exception caught and discarded on the path the test was there to exercise.
- The unit under test replaced by a double, so the test checks the double.
- Suite configuration changed: files excluded, a coverage or score threshold lowered, a job no longer run, a timeout raised until the slow path fits.

Any of these can be right — a requirement did change, a test really was wrong. Then it is a finding to report, with its reason, not an edit to fold into "tests pass". **A test that looks wrong is reported, not rewritten, by the run that is trying to pass it** — unless the task itself changed what the test checks, and then the test changes first, is watched failing, and the change is named in the report. `finishing-what-you-started` covers surrendering a criterion openly rather than editing it away. And one input the tests never named — a property generated rather than listed (`property-based-testing`) — is the cheapest held-out check there is: code that learned the test cases fails it at once.

The same diff is the first thing to read in a subagent's work, before its summary: what it did to the tests says more about whether it finished than anything it says about the code.

## The suite is not the contract

Where code has to satisfy something defined elsewhere — a wire protocol, a file format another tool reads, the shape a caller expects back, a vendor's API — a test suite can only compare the codebase against itself. It will confirm that the manifest parses, that the version matches everywhere it is written down, that the process exits 0, that the two registries agree. Every one of those can be true while the thing on the other side receives nothing it recognises, because not one of them ever consulted the document that says what it expects. The suite proves consistency, and correctness is not a fact about consistency.

The tell is mechanical, and worth running over any suite that guards an integration: **read the assertions and ask which of them would fail if the other side changed its mind.** If none would, the suite cannot fail for the reason that matters most — and its green is not weak evidence, it is evidence about a different claim. It will go on meaning "these parts agree with each other" for as long as they do, which is not the question.

Two things close that gap, and neither is a bigger suite. Exercise the real other side wherever you can: one round trip against the actual consumer settles what a hundred internal assertions cannot. Where you cannot, because there is no licence or no hardware or no account, make the test carry the external fact rather than a paraphrase of it — pin the exact shape the other side documents, and cite where that came from in the test's own name or docstring. A checked fact and a copied assumption are indistinguishable six months later, and which one it is decides whether the next person can trust it or has to re-derive it. Where the other side documents nothing at all, that is worth writing down too: say in the test that the shape is a guess, and prefer the guess whose failure is survivable.

The exit code is the most persuasive form this takes, and deserves naming on its own. A process that ran and returned 0 has told you it did not crash. It has said nothing about whether anything on the other end read what it wrote, and a consumer that silently drops a shape it does not recognise is the ordinary case rather than the exotic one. **An integration that runs is not an integration that arrives.**

## The push is not the reach

Where a check ran is part of what it proves. Confirming a published thing from the seat that published it — the authoring session, the signed-in browser, the tool that did the upload — establishes that the artifact exists and that you, specifically, can reach it; the claim is that its audience can. The two contexts differ along axes invisible from inside the authoring one, authentication and caching chief among them, and the two failures they produce run in opposite directions.

A default-private artifact is indistinguishable from a public one at the owner's seat, so a page that renders perfectly for its author returns nothing to anyone else — worse once the URL has already gone out as public. A stale cache is the mirror image: it serves the previous version after a genuinely successful deploy, so a correct check reads as a failure and invites a pointless re-push. One makes a broken thing look fine, the other makes a fine thing look broken, and a signed-out, cache-busted fetch from outside the publishing tool settles both.

Both of those assume a push happened at all. Where the deliverable has a canonical source and copies kept in step by hand — a document mirrored onto a site, a notice repeated in a store listing, a policy filed with a registrar or an authority — **"fixed" is a claim about the source and nothing else.** The edit is real, the review is real, the ticket closes, and every published copy goes on serving the old text, because no act of publishing was ever part of the fix. Nothing detects that: there is no failing check, the source reads correctly to anyone who opens it, and the record says resolved. **A record saying resolved is evidence about an intent, not about a deployed state** — so the check has to land on the bytes a consumer is actually served.

Which copies, then, is a question memory cannot answer. The number you can name is the number you knew about the last time you looked, which makes it a floor and not a count — and the copy nobody remembers is, necessarily, the copy nobody updates. *A look is not a search*, below, is the move: it is written for claims of absence and holds here unchanged. Enumerate from the side that does the serving — what the host actually publishes, what the registry or the store lists, what a search for the document's own title returns — rather than from a note or a recollection, and fetch each one. `writing-durable-docs`'s *A mirror with no generation step is a fork* owns the repair: stop hand-mirroring, and generate one copy from the other or diff them in CI.

## An artifact is not this run's artifact

The remedy above sends you to the artifact instead of the pipeline, and on its own it swaps one weak check for another: an artifact is usually *already there* from last time. A build directory holds the previous binary, a report holds yesterday's numbers, and neither goes missing when a step fails to run. Presence proves the step ran at some point in the artifact's history — a claim nobody was making.

**The artifact is stale.** A step never ran — wrong directory, missing dependency, an error the output filter swallowed — and the previous artifact sat there answering for it. Everything downstream verifies the old thing and reports a pass, and the log it emits reads exactly like a fresh one, because it *is* a real log of a real earlier run. The check is freshness: a modification time later than the change, or an identifier the run stamped in that the previous artifact could not be carrying. There is also a tell worth knowing on its own, because it fires before you think to check anything — a verification that finished faster than the work it claims to have done.

**The artifact is fresh and came from somewhere else.** This is the one a digest cannot see. A hash answers *did these bytes arrive intact* and is silent on *are these the bytes I meant*: a correct hash over an artifact built from the wrong source passes every check in the chain, because each stage compares against the one before it and none of them compares against the change you made. Integrity and identity are different questions, and only the first is being asked. The check is a **positive probe** — search the artifact for content unique to the source you expect produced it, a string or symbol or constant the change itself introduced. Finding it is a claim no hash can make.

Build the probe from **long, distinctive content**, because one built from short content fails open. Short strings get folded into the surrounding code and leave no searchable trace, so a wrong build sails through a probe made of them, silently and in the costliest direction. This is the mirror of the rule that a negative result from an artifact proves nothing: there absence was uninformative, here absence is the whole signal — so the probe has to be built from content substantial enough that its absence means something.

**The capture is fresh and shows somebody else's surface.** A screenshot or recording taken from a shared instrument — a test phone, a browser profile, a display, a staging box — is the same case in a different medium: it arrived on time, it is real, and it can be a correct picture of whatever owned the surface at that instant, because another session, a dialog, or a hand on the device can take the foreground between two steps of a scripted pass. The positive probe here is the owner: read what had the foreground at capture time, record it beside the capture, and treat a capture without that line as an artifact of unknown source. `formidable`'s audit reference carries the addressing rule — capture by window id, package, or tab, never by whatever has focus.

**The capture predates the change it was taken to show.** A screenshot says what was last composited, not what the layout or the state is, and the compositor keeps its own clock. Taken within a frame or two of a resize, a navigation, or a click, it can hand back the frame from before the reflow: content filling two-thirds of a window whose every element measures full width. It can also be stale *by region*, with the content area already showing the new tab while the tab strip still highlights the old one. When the claim is about geometry or state, measure that property directly (element bounds, the active attribute) and let the picture corroborate. When a picture disagrees with a measurement taken in the same second, suspect the picture first, and capture again once the surface has settled before calling anything a defect.

## The run is not the return

Some requirements are not about the present at all. *Comes back after a restart. Survives a cold cache. Works from a fresh clone. Persists across a session. Recovers when the network drops.* Each of those is a claim about a condition that has not occurred yet — and the check that is conveniently available almost always measures the present instead: it is running, it answers, it is registered to start, the cache has entries in it.

Those checks pass. They would also pass, identically, in the world where the requirement is entirely unmet. That is the whole problem, and it is invisible from inside the check, because nothing about a green result advertises which of the two worlds produced it.

So put the check to a specific question before trusting it: **would this still pass if the condition the requirement names had never once occurred?** If the answer is yes, what you are holding is a proxy, and no amount of re-running it converts it into proof. A service started by hand reports itself running and answers on its port exactly as convincingly as one the machine brought up by itself, for as long as nobody restarts the machine.

The fix is not another check of the same kind. It is to induce the condition once — to actually make the thing happen, deliberately, in a window you choose: reboot the host, delete the cache, clone into an empty directory, kill the process, pull the network. That costs a real disruption, which is why it keeps being deferred — but the condition arrives on its own schedule eventually, and that schedule is reliably worse than the one you would have picked.

Which makes inducing it a decision that is not yours alone to take. On anything shared, live, or depended on by someone else, the disruption is the whole cost of the proof, so it needs the owner's go-ahead and a window agreed with them rather than the next convenient gap — and `deciding-reversibility` is the call to make first, because a restart you cannot undo from where you are sitting is a different act from one you can. Being unable to get that go-ahead is not a reason to fall back on the proxy and call it proven. It is a reason to say plainly that the requirement is configured but unverified, and to name the one test that would settle it.

Two things read the result more honestly than any status string. **Timestamps say who caused something; a status string only says that it is so.** A service's start time sitting seconds after the host's boot time means the machine started it; the same service reporting itself healthy with a start time hours after boot means a person did, and the boot path has never been exercised at all. And **a restart counter separates coming up cleanly from being caught and retried** — a supervisor configured to restart on failure makes a binary that crashes on every start look permanently healthy from outside, so the count of zero is part of the evidence, not a detail.

Away from services the shape is the same one every time: something was configured to happen later, and the configuring got recorded as the happening. A setting that says a thing will occur is a plan, and the only evidence it was a correct plan is the thing having occurred once. A backup is not a backup until a restore has been performed from it — the job exiting 0 attests to a file being written, which is a different claim entirely.

## A look is not a search

Not every claim is that something is there. *It is not installed. The patch never landed. That hook is not registered. The migration never ran.* A check can be fresh, first-hand, complete, and run from exactly the right seat and still answer a narrower question than the one asked — because the obvious way to check an absence is to open the one place the thing would live, and finding that place untouched establishes one fact about one location. The claim being made is about the whole target.

The failure is dangerous precisely because it feels like rigor: a real command, a real file, evidence gathered first-hand a minute ago, and a wrong answer at the end of it. What keeps the wrong location plausible is that it genuinely was the right one at some point — the thing being looked for moved, and the old location stayed behind, present and untouched, because nothing writes there any more. Installers relocate their hook between major versions; a patch targets a path that has since been renamed; a migration records itself in a ledger the current version no longer writes. The check has not become unreliable, which would at least be visible. It returns the same clean answer whether the thing is installed or not — the proxy problem one section up, moved from the moment a check runs to the place it points at.

A negative claim needs a different move: **search the target surface for the artifact itself, rather than interrogating the one location you can name.** Sweep the whole target tree for the artifact's own name, which is cheap and is what finds a relocated install. Ask the running process what it actually has open and loaded, the only one of these that separates present-on-disk from actually in effect. Read which candidate the runtime's resolution order really selects, rather than the path you remember it using. A location you know about settles the question the moment the thing turns up in it and can never settle it the other way, so an absence is only ever earned by a search — and the claim should name what was searched, because that is the part a reader can check.

That search can be defeated by the *surface* rather than by the location, and
that failure survives getting the location right. A built artifact is a lossy
encoding of the source it came from. An optimizer is free to materialize a short
string as two immediate operands the program assembles at runtime rather than as
contiguous bytes; a minifier renames the identifier being searched for; a
stripped build keeps no symbol to match; a packed or compressed payload preserves
none of it. Searching one of those for a short literal and finding nothing is not
weak evidence of absence — it is no evidence at all, and it looks exactly like
the code having been eliminated, which is the conclusion it will be used to
support. This is not the unreliable-checker problem under *The
declaration is not the payload*: the pattern is correct, the command is correct,
and the artifact simply does not contain the thing in the form searched for. Probe with something the
transformation has to preserve — a long literal, a message the program prints, a
symbol or export table, a version banner — or, where the question is whether a
code path shipped at all, make the program take it and watch.

The same fact runs the other way and is easier to miss, because it arrives as
good news. If the artifact does not preserve the form you searched for, then a
*hit* in it is not evidence of presence either — something else produced those
bytes, and a short pattern can occur by coincidence in a large one. The
asymmetry people apply here is backwards: a miss gets treated as suspicious and
a hit gets treated as settled, when both are claims about a surface that does not
preserve the thing being asked about. Before a hit counts, say what produced it —
which section, which surrounding context, which offset — or find a second,
longer pattern that must co-occur with it. A hit whose source cannot be named is
the same non-result as a miss, and it will be cited as proof. The lossy surface
is the sharpest case of a general one: `calibrating-confidence`'s *A search
result is the input to a check, not the check* owns the ordinary version, where
the surface preserves everything and the hits still go unread.

## The call site is not the context

The usual complaint about a green build is that nothing actually ran. This failure survives the fix for that, because a test that runs the code does not necessarily run it where the code will run. Anything placed inside a hook a framework calls — a setup or init function, a registration callback, a plugin entry point, an installer's post-install step — is written and compiled as ordinary code and does not execute under the conditions the rest of the program executes under. It runs at the moment and in the surroundings the framework picked: possibly before the async runtime is up, before there is a window to draw into, on a thread that does not own the thing the line touches, or before configuration the identical line would have found in the program's entry point has been read.

Nothing at the call site carries any of that. The hook's signature looks like every other function's, so no static check can see the difference — and neither can a test that calls the hook directly, because calling it supplies the test's surroundings instead of the framework's. That is what makes this failure quiet: the suite is not wrong about what it measured, it measured a context the program will never be in. Compile, typecheck and every last test can be green on something that fails on every single start.

There is a tell, and it costs nothing to look for. **If the framework exports its own version of the thing you were about to call — its own spawn, its own timer, its own way onto the main thread, its own handle to the running application — that wrapper exists because the general-purpose one does not work here.** Reaching past that wrapper is the shape of this bug, and the only check that observes the framework's context is the expensive one it was tempting to skip: start the program the way it will actually be started, and watch it get past the point the hook runs.

## The safe mode is not a rehearsal of the real one

A dry run, a simulation, a paper mode, a `--no-op` flag: the same code path, run
with the consequences switched off, so it can be exercised without cost. The
implicit claim is that everything except the final effect was genuinely
performed. That claim is almost never audited, and where it fails it fails
silently and for months, because the safe mode's whole job is to produce a
clean result.

Two divergences account for most of it, and they are different sizes of the same
question — *where is the branch?*

- **The branch is too early.** The safe mode synthesizes its answer before the
  work it was supposed to rehearse is constructed at all. Nothing downstream of
  that point has ever run. A mode that "only changes what happens at the end"
  frequently changes what happens near the beginning, because that is the
  cheapest place to implement it.
- **The consequences differ, so the outcomes are not comparable.** A gate that
  fails is tolerated in safe mode and terminal in the real one; a retry is free
  in one and rate-limited in the other; a partial result is discarded here and
  persisted there. The run completes in both, and only one of them tells you what
  the other will do.

So the safe mode is worth designing rather than adding: **put the branch at the
last boundary that actually effects something, and record every gate's outcome
identically on both sides of it.** A gate that failed for all candidates should
be as visible in a simulated run as in a live one; if the simulated run is green
where the live one would have stopped, the mode is not conservative, it is
uninformative.

And say what it does not reach. A safe mode's coverage claim is bounded by where
its branch sits, so the honest form is *this exercises everything up to X, and
nothing past it has been run* — which is a sentence somebody can check, unlike
"tested in simulation". Where a system has never once completed end to end in the
real mode, the count of defects past that frontier is not low. It is unknown, and
those are different claims.

## The harness is not the product's path

A problem gets investigated with something written for the investigation — a
script, a probe, a diagnostic command, a one-off runner that reproduces the
complaint. It imports the product's real code, which is what makes the next step
feel safe: the harness now shows the problem cleared, so the problem is fixed.
What it has actually shown is that the data exists and that *some* arrangement of
the product's own parts produces the right answer. Whether the arrangement a
user's action goes through is that one is a separate question, and a green
harness does not touch it.

It survives every check aimed at a green build that never ran, because both
halves are real code out of the same repository. A field missing at one caller
gets fixed in the parser, confirmed in the harness, and stays missing in the
product — the harness reached it through a merge helper written for the harness,
while the path a user takes calls an entry point that merges nothing. Every test
passes. The product, exercised the way a user exercises it, still shows the bug.

So before the claim: **name the entry point the user's action reaches, and
confirm the fix sits on that path**, not merely inside a module that path
imports. Two tells that this check is owed, and both are cheap to notice — the
evidence comes from a file that did not exist before the investigation started,
and nothing in the verification ever launched the product the way a user launches
it. Where a helper genuinely has to serve both, move it into the product and let
the harness borrow it rather than the reverse. A helper only the harness owns is
a standing gap between what gets tested and what ships.

## A name in a build's output directory is not an identification

A build tool's own lock was in the way, so a test suite got launched by finding
a plausible-looking file directly: a hash-suffixed binary in the build's
output directory, name matching the test target. It ran repeatedly before
anyone noticed, because "the tests hung" read as a slow suite rather than as a
wrong program — the build tool places the *product* binary in the same
directory under the same naming shape, and the lookup that had always landed on
the test binary before landed on the shipped application this time. The tell
was sitting in plain view the whole run: a hung "test" whose threads carried
GUI names.

The general shape is that a build output directory is not a namespace the
artifact's role is encoded into — it is where the tool put things, and more
than one kind of thing can match the name you go looking for. Locating an
executable by pattern is a guess about which executable it is, dressed as a
lookup. Nothing about a clean match tells you it guessed right; a wrong guess
returns a real, running, plausible-looking process, not an error.

So ask the build tool which artifact is the harness rather than finding one
yourself — most build systems that separate product and test binaries have a
command that lists or names the test artifact directly, rather than making you
locate it by pattern in their shared output directory. Where that is
unavailable, treat a "test run" that opens windows, binds sockets, or polls the
network as evidence about *which binary ran*, not about test flakiness — a
unit test doing any of those is the same tell as a hang that never resolves.

## The declaration is not the payload

Some questions are about a thing the system produces rather than about whether it works: what key this ends up under, what that enum looks like once it is serialized, what is actually in the column, what the header says. The reflex is to read the code that produces it, and for this class of question the code is the wrong place to look. An attribute or annotation renames and re-cases fields, a custom encoder overrides the declaration entirely, an inherited default supplies a policy written nowhere near the type, and a library changes its own default between releases. The declaration is a request. The bytes are the answer.

So produce one payload and read it. Serialize a single real value and print it; read one stored row; dump the header off one real request. That is usually one command; it costs less than the reading it replaces; and it settles the question outright instead of raising confidence in a guess. **Reading the code is a hypothesis; producing the payload is evidence.**

There is a second reason, and it is the sharper one. A grep, a regex, or a throwaway script written to answer the question is code that has existed for a minute and has never been tested, and it can be wrong in the direction that costs the most: reporting the absence of what is there. `diagnosing-before-fixing` covers separating a broken instrument from a refuted hypothesis once a result is in hand, and its discriminator is that a broken apparatus usually fails in several ways at once. A pattern that is quietly too narrow fails in exactly one way: it returns nothing, cleanly, and nothing about that looks like a malfunction. So the cheaper move is not to build the checker at all — and where one has already run, treat a negative result from it as unconfirmed until something independent agrees.

## A neighbouring number is not a baseline

A claim that something *helped* — the cache, the index, the retry policy, the
compression step, the tuned parameter — is a comparison against a world where
it was not applied. That world does not exist in the run being measured, so its
number has to be constructed. It is never lying around waiting to be read.

What is lying around is a different number, produced by the same treated run,
about roughly the same thing, and sitting close enough to the result to look
like the other half of a ratio. Divide by it and the arithmetic works, the
units cancel, and the figure that comes out is a confident measurement of
nothing. The direction it fails in is the expensive one: it reports "no effect"
for an intervention that is working, and the reasonable response to no effect
is to remove the intervention.

One question settles it, and it costs nothing to ask before writing the ratio:
**if the intervention were switched off, would this denominator change?** If it
would not, it is not a baseline — it is a second reading off the treated run.
Construct the real one instead: run the workload with the intervention disabled,
replay the same inputs through the previous version, or derive analytically what
the untreated result would have been. `performance-profiling`'s interleaved A/B
runs are the same discipline applied to timings, and for the same reason.

## A number you did not predict is not a check

A gate that reports a figure — tests collected, files changed, rows migrated,
warnings emitted — gets read as a check, and on its own it is not one.
Whatever it printed, you were going to accept, because you had not committed
beforehand to any value that would have looked wrong. The number does the work
of evidence while carrying none.

Saying the number first is the whole of the fix, and it costs one sentence
before the gate runs: *this change adds six checks, so the total should land
six above the last measurement.* The reading becomes a comparison rather than
an observation, and a mismatch is a finding you had no other route to. What a
mismatch usually means is that the inputs are not the ones you think you have
— a concurrent session writing into the same checkout, a generated file
rebuilt underneath you, a dependency update that brought fixtures of its own.
None of it turns the run red. The summary line is green, and nothing in any
output you were already reading mentions it. Ask for both halves of what moved
separately: `git status` for whatever is sitting uncommitted in the tree, and
a log since the commit this pass started from for whatever landed already
committed.

Two limits, because the move is easy to perform and get nothing from. A match
is worth exactly what the arithmetic behind it is worth — two changes that
cancel produce one as readily as an undisturbed tree does. And a prediction
taken from a *record* rather than from a measurement, the total the last pass
wrote down or the figure quoted in a previous report, is only as fresh as that
record: everything that legitimately landed since then surfaces as an
unexplained delta, that reads as something being wrong *now*, and the pass
goes off investigating its own stale bookkeeping. Predict from the current
state plus the arithmetic of this change, never from the last number anybody
recorded. § *Evidence goes stale the instant code moves* is the same decay one
step earlier, about the run rather than about the note describing it.

Where a figure genuinely cannot be predicted — a duration, a byte count,
anything carrying real variance — the rule does not soften, it inverts. That
number is not a check either, and it belongs in the report as an observation
rather than standing behind a claim.

## A debug build passing does not prove release shrinking kept the boundary

Debug builds keep every class, method name, metadata field, and unreferenced
symbol. Release builds run shrinkers, tree-shakers, dead-code eliminators, and
obfuscators (R8/ProGuard, linker GC, JS/WASM bundlers, reflection strippers)
that see only static references. Any call resolved by name at runtime — FFI,
JNI, serialization adapters, plugin hooks, RPC/IPC bindings, reflection — looks
unreachable to the optimizer and gets deleted or renamed without a compile
error. The symptom appears only when the shrunk artifact actually executes that
boundary: a missing method exception, a silent no-op, or a crash on launch.

Verify the **actual shrunk release artifact** on the real boundary (exercise
every bridge/FFI/reflection path once, and check any keep-rules file), never
just a debug build or unit tests compiled without shrinking.

## Upgrading one half leaves client/daemon or JS/WASM version skew

When a system ships as two coupled pieces — a desktop/mobile shell talking to a
background daemon, a browser bundle talking to a WASM module, a CLI wrapping a
local server, a client talking to a local API — relaunching or rebuilding only
one half passes a local smoke test while leaving the user on mismatched
versions. The UI reports "running" while talking to an older daemon, or fresh
front-end markup calls into a stale compiled module with missing exports.

After any build or deploy, read the **version or build stamp reported by both
halves** at runtime (never just the newly built file on disk) and confirm the
supervised service, daemon, or secondary bundle was actually reloaded onto the
same revision.

## Audit the ref you will ship, not a stale shared checkout

In repositories with multiple worktrees, branches, or concurrent sessions, a
verification run against the current working directory proves only that
checkout's mix of commits and dirty edits — not the commit, tag, or branch ref
that is about to be pushed or deployed. A green suite run in a drifted sibling
tree misses commits merged elsewhere, hides untracked files the shipped artifact
relies on, and validates a different tree than the one reaching users.

Before claiming a ref is verified, check `git status` and compare `HEAD` to the
target ref (or build/test directly in a clean checkout/worktree of that exact
commit) and state the verified commit SHA alongside the result.
