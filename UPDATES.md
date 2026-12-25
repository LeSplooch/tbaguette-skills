# Update notes

What changed, newest first, written for someone who has TBaguette installed
rather than for someone reading the diff. The landing page renders the most
recent entries below the “Fresh from the oven” rail. This file keeps the newest
thirty; older ones are in [`updates-archive/`](updates-archive/), one file per
month, and together they are the whole record.

**Scope: the plugin, and only what a user of it would notice.** An entry earns
its place if someone who has TBaguette installed would act differently for
having read it — a new skill, a skill that now says something different, a
change to how skills are named, grouped, or installed. Everything else stays
out, and the two categories that keep trying to get in are this repo's own
tooling (test suites, build gates, registries, version bumps) and the showcase
site's furniture (its layout, its search, its animations, its chrome). Both are
real work and neither is news about the plugin. They belong in the commit log.

The test is the reader, not the effort: a change can be the hardest thing
shipped that week and still not belong here, and a one-line fix to a skill's
wording can belong here absolutely.

Writing an entry is part of shipping a change here — see
CLAUDE.md. The shape is `## YYYY-MM-DD — Title` followed by `-` bullets, newest date first, and
the site build refuses to run if that shape or that order
breaks. A bullet may wrap across lines; the continuation is joined back on.
Everything above the first `##` is preamble and is never rendered.

New entries always go here, at the top. Once this file passes 128 KiB the build
stops and asks for `site/atelier archive-updates`, which moves everything
past the newest thirty into its month's archive, word for word. The ceiling is
there because this file ships in the plugin, and Anthropic's plugin directory
holds any text file over 256 KiB for a reviewer.

## 2026-12-25 — 120 skills, 13 specialist agents, runtime guardrail & canvas mods, and unified atelier CLI
- **16 new stack-agnostic skills (120 total):** adds `taking-an-aside` for
  zero-side-effect side questions mid-task, plus 15 core skills across security,
  design, testing, debugging, UI, and launch readiness:
  `hardening-agent-runtimes`, `auditing-agent-configurations`,
  `auditing-web-perimeters`, `sanitizing-for-open-source`,
  `triaging-issues-and-reports`, `inheriting-legacy-conventions`,
  `designing-boundary-contracts`, `reconciling-divergent-metrics`,
  `engineering-ml-pipelines`, `engineering-accessibility`,
  `auditing-ui-interaction-flows`, `guarding-cross-module-regressions`,
  `auditing-production-readiness`, `deliberating-with-isolated-critics`, and
  `testing-skill-compliance`.
- **10 new specialist agents (13 total) & sharper review discipline:** adds
  `architect`, `planner`, `security-reviewer`, `silent-failure-hunter`,
  `type-design-analyzer`, `pr-test-analyzer`, `live-evaluator`, `spec-miner`,
  `build-error-resolver`, and `refactor-cleaner` with strict least-privilege
  read-only and no-execute enforcement, zero model pinning, and a 4-point
  Pre-Report Gate with common false-positive exclusions and explicit clean-pass
  expectations.
- **Direct slash workflows & fail-closed review:** marks 19 additional daily skills
  `user-invocable: true` (22 total) with argument hints; adds fail-closed 3-stage parallel
  review to `reviewing-code-deeply`, 5 cross-provider adversarial critique
  invariants to `red-teaming-your-own-work`, and upgrades
  `building-llm-features`, `caching-strategy`, `tending-tbaguette`,
  `recovering-agent-context`, `checkpointing-long-runs`,
  `evaluating-llm-output`, `auditing-dependencies`,
  `delegating-tasks-with-review-gates`, and `orienting-in-unfamiliar-code`.
- **Three new Claude Code mods + upgrades to existing mods:** adds `guard`
  (blocks `--no-verify`/`core.hooksPath`, protects existing linter/typecheck
  configs across file tools and shell, opt-in destructive command block, plus
  portable `hooks/guard-pretool`), `check` (polyglot batch Stop quality gate
  with single-retry loop guard), and `canvas` (hardened offline Plan Canvas and
  Shadow-DOM UI Canvas with two-phase feedback delivery). Upgrades `orders`
  (linear-time mechanical `/order block` & `/order warn` rules and untracked-only
  `/order load`), `meter` (5-call stuck-loop warning & opt-in 90% checkpoint
  handoff), `claim` (non-destructive merge-tree conflict prediction & hunk
  overlap), `climb` (SHA-256 protected-path tamper detection), and `watch`
  (`/watch stalls`).
- **Single-binary `atelier` user CLI & `SECURITY.md`:** adds `doctor` (15
  harnesses, secret-redacting MCP drift audit, blind-spot accounting),
  `consult` (offline skill/agent/mod recommender), `pack` (`core`,
  `codex-lean` <=8 KB, `pi-core`, `devin`), multi-harness 8-target agent IR
  export (`agents --target ...`), `vault` (JSON-frontmatter local knowledge and
  handoff vault with stdio MCP server), `worktree` (non-destructive conflict
  prediction & safe cleanup), `rules init`, `canvas` (`plan`/`ui`), and a
  published `SECURITY.md` trust model.

## 2026-12-22 — Full Antigravity support, perceptual verification, and sharper skills
- Full native Antigravity support (`agy 1.6.1`): root `hooks.json` wires
  `SessionStart` and throttled `PreInvocation` skill routing, all 3 delegation
  agents (`implementer`, `reviewer`, `investigator`) load cleanly across
  harnesses, every `SKILL.md` body fits under the 24,000-byte per-file cap
  (with 12 large skills moving deep-dive sections verbatim into `reference/`),
  and trigger descriptions were tightened across the library to fit inside the
  20,000-token shared customization budget without dropping flagship skills.
  Clone outside `~/.gemini/` (for example `~/.local/share/TBaguette`) because
  `~/.gemini/config/plugins/` blocks `read_file`; see
  `skills/using-tbaguette/reference/antigravity-tools.md`.
- New skill `verifying-perceptual-output`: combines deterministic extraction
  (waveforms, contact sheets, timelines, metrics, multi-angle renders) with
  targeted inspection so audio, video, 3D scenes, and generated assets are
  checked directly rather than inferred from passing unit tests or a single
  still.
- `using-tbaguette`, `keeping-tbaguette-current`, `tending-tbaguette`,
  `offering-the-next-move`, `delegating-tasks-with-review-gates`,
  `recovering-agent-context`, `writing-agent-instructions`, and
  `routing-around-capability-gaps`: updated for Antigravity paths, tools,
  caps, transcript layouts, and SDK-tagged human sessions.
- `formidable`: adds an interactive input and shell-leakage floor covering
  global shortcuts vs focused inputs and compose chords, overlay click-outside
  and hit-testing, embedded shell chrome/safe areas/hardware Back, and
  sticky-bottom scroll discipline.
- `bounding-autonomous-work`: covers monitor wake-up cost (poll inside a
  background script rather than waking the orchestrator every tick),
  shared-host disk/CPU/RAM/quota budgets, and private-by-default new
  repositories.
- `confirming-before-claiming-done`: adds release shrinking stripping
  FFI/JNI/reflection boundaries, client/daemon and JS/WASM version skew, and
  auditing the exact commit/ref you will ship instead of a stale shared
  checkout.
- `finishing-what-you-started`, `explaining-technical-work`,
  `incremental-migration`, `performance-profiling`, and
  `calibrating-confidence`: capture mid-run amendments in the ledger when they
  arrive, pull blocking questions out of status prose, enumerate dual-stack
  DNS/host deps and stop singletons before starting the replacement, pin golden
  equivalence before lossless optimizations on the slow target device class,
  and extract constants from local authoritative artifacts instead of recall.

## 2026-12-15 — Codex gets the start-of-session bootstrap back
- On Codex, the plugin installed its skills but none of its hooks, so nothing
  announced `using-tbaguette` at the start of a session or nudged it per turn.
  Update the plugin, then approve its two hooks when Codex asks (or with
  `/hooks`).

## 2026-12-11 — Codex reads only the first 32 KiB of AGENTS.md
- `writing-agent-instructions`: Codex loads AGENTS.md only up to a default
  32 KiB and drops the rest with a warning, so a rule that must hold now goes
  in the first screens of the file rather than at the end of a long one.

## 2026-12-09 — Three checks that come back green and prove less than they say
- `choosing-test-scope`: a test that scans source text (counting call sites,
  banning an API, requiring a marker) can find its own search text in the test
  file and pass with every real call deleted. Keep the needle out of the test
  file in one piece, scan only the files under test, and prove it goes red
  when the guarded call is removed.
- `writing-the-failing-test-first`: when someone else commits or builds from
  your checkout, run mutation checks in a throwaway worktree, because a
  mutant left in a shared tree can be swept into their commit.
- `confirming-before-claiming-done`: "it works" for something people reach
  over a network now means the address they will type, from their kind of
  device. `localhost` can resolve to IPv6 while the server listens on IPv4,
  and a server bound to loopback never answers the phone on the same network.

## 2026-12-08 — Four skills each catch a number that looks fine and is not
- `designing-apis` now has you multiply a batch API's caps out: per-field
  limits times the per-batch count must fit the request body limit, and a
  body-too-large refusal (`413`) means split and resend, never drop.
- `instrumenting-for-observability` asks you to count a dimension's distinct
  values before grouping by it, because a version field wired to a placeholder
  returns one confident row and a release comparison that compares nothing.
- `rate-limiting-and-backpressure` says to name the direction each gate
  protects: a check built to keep bad work out must not also block the
  rollback, cancel or drain that lets the system leave a bad state.
- `tracking-data-provenance` warns that a source which still answers can be
  frozen: read freshness from the value's own timestamp and status, not from
  the call succeeding.

## 2026-11-18 — OpenCode 2.0 will not run the Atelier's adapter yet

- If you use TBaguette in OpenCode, stay on 1.x: OpenCode 2.0 does not run the plugin format our adapter uses, so after upgrading the session-start bootstrap would stop loading without any error. The OpenCode guide now says so. A 2.0 version of the adapter is not available yet.

## 2026-11-13 — moves gets a full table you can read, and every mod was audited

- Update the mods you have installed. `/watch` and `/climb` now start only when you type them:
  until this release a scheduled prompt, another plugin or another session could start one, and
  each runs a shell command on a timer or a loop outside the permission prompt. `/watch`'s own
  page already said only you could.
- `moves`: `/moves` now opens the table beside the chat. Every move is a card with its kind, where
  it came from and how often it was passed over, the move in full and what it costs, with Put in
  prompt, Send now and Drop on each. A drop can be undone, and a field at the bottom adds a move
  of your own. The band above the prompt no longer cuts moves into small buttons: each move is a
  row with its words in full, its cost under it and a Take button, and See details opens the table.
- In the desktop app, four mods were working in the wrong folder. The app starts a session in a
  spare folder under `~/.claude` before moving it to your project, and these mods kept the folder
  the session started in. `moves` filed every desktop session's moves on one shared table. `claim`
  watched `~/.claude` instead of your project. `climb` and `watch` ran their command in the spare
  folder unless you passed `--in`. All four now follow the session to the folder it works in.
  Moves set aside before this stay filed under `~/.claude` and no longer show in your projects.
- `moves`: an option worded as a move's opposite ("Don't cover the retry path", "Skip it") no
  longer counts as picking that move, which used to take it off the table. An option two moves
  match equally well now touches neither.
- `climb`: a file created through a symlinked folder no longer slips past a protected path, and a
  prompt you type that happens to contain `[climb]` no longer counts as an iteration.
- `claim`: `git add -A -- src/a.ts` and `git add -u src/` pass, since they touch only the paths
  named. A sweep hidden behind `bash -c`, `sudo`, `env`, `xargs` or after a heredoc is now refused,
  and `/claim take ./path` works from a subfolder.
- `rest`: one failed check while holding no longer turns resting off for the rest of the session.
- `orders`: the list the model reads uses the same numbers `/order` shows, and a band from another
  mod stays visible under an offer. `meter`: `/meter Quiet` works in any case.

## 2026-11-12 — moves: a mod that keeps what a run did not take

- New mod, `moves`, in the same marketplace: `/plugin install moves --marketplace LeSplooch/tbaguette-skills`.
  Like the others it runs in Claude Code only, and no skill depends on it. It is the tool half of
  `offering-the-next-move`.
- It holds the end of a turn, once. When a turn you started changed a file or set a move aside,
  and is about to end without asking you anything, the model is handed what the run set aside and
  asked to put one question under its report: the move it would take, a way to stop, four options
  at most. `/moves gate off` stops the holding in every session. A turn started by a schedule, a
  plugin or another session is never held, and neither is one with a background task still
  running.
- As it works, the model sets aside what it is not acting on: a line of the request it gave up, a
  call that could have gone the other way, scope it pushed out, something it found on the way
  past. The table is not in the conversation, so a compaction does not lose it.
- What you do not pick stays. `/moves` lists the project's table, a band above the prompt shows
  up to three moves as buttons after a turn, and a later session in the same project starts with
  what earlier ones left, for 30 days. A move is only ever a candidate: it becomes a request when
  you pick it in a question, press it, or type `/moves take`.
- Not yet driven in a live session: its tests run against the engine's test kit. The mod's page
  says what has not been watched.

## 2026-11-11 — Four mods for long sessions, and checks that get skipped without anyone deciding to

- Four new mods in the same marketplace, each installed on its own, for example
  `/plugin install orders --marketplace LeSplooch/tbaguette-skills`. Like `climb` and `watch`,
  they run in Claude Code only, and no skill depends on one.
- `orders`: `/order <text>` keeps a standing order for the session and puts the list back in
  front of the model after every compaction, so "from now on" is said once. When your own prompt
  holds such a phrase, a band offers to keep that sentence. Only you can add an order. One that
  should outlive the session still belongs in the project's instruction file.
- `claim`: for a working tree with more than one writer. It notices files that changed while the
  session was running nothing, tells the model once, and refuses `git add -A`, `git commit -a`,
  a stash, a hard reset or a clean while such files are dirty. `/claim take` accepts files as
  yours. It can blame a background command of the same session, and it can miss a change that
  lands during one of the session's own writes.
- `rest`: `/rest` pauses every session on the machine that has the mod, each at its next tool
  call, with no model running. `/rest off` lets each continue where it stopped, and `/rest 45m`
  ends by itself. A response that is already streaming finishes first, and shell commands already
  running in the background keep running.
- `meter`: one status line for context fill, rate-limit windows and cost, read from what Claude
  Code already reports, with nothing polling. A band speaks once when context or a window passes
  80%, or when the prompt cache has probably gone cold under a large context. That last line is
  an estimate and says so.
- `least-privilege-design`: a tool that an extension answers itself runs outside the host's
  permission prompt and deny rules, so it must not act on a command, path or URL the model chose.
- `crouton`: a tool that saves tokens by shortening what other tools return also decides what you
  see of a failure. The table of false economies now says so and points to the skill that covers it.
- `bounding-autonomous-work`: once a question has been put to a person, a scheduled prompt, a
  loop's "continue", another agent's message or an interrupt does not answer it, even when it
  arrives in the person's role.
- `reproducible-environments`: a test copy of a service on its own ports and config is isolated
  only as far as the copy. A client you point at it can still reconnect to the live service it
  saved earlier, or come out of the build wired to production by your global settings, and the
  copy's actions still land on the real machine and accounts. Before connecting, read where each
  client will point and what each action reaches, make both inert, and watch one action fail at
  the inert target. `deciding-reversibility` now points there from its credential rule.

## 2026-11-06 — 3.0: Skills get named when they fit, subagents hear the rule, and waiting runs no model

- On Claude Code, the reminder that comes with each prompt now names the skills that prompt seems
  to match, instead of only asking in general whether one applies. The match reads a short list
  of intents and each skill's description. The skills listing keeps trigger text for only about
  one skill in six at this library's size, so the old reminder was pointing at text that was often
  not there. Short replies like `Continue` still get the general question.
- This adds hook work: a short notice when a subagent starts, and a small script on every tool
  call that re-asks once every 40 calls without a skill check. It keeps a counter file per session
  under `$TMPDIR/tbaguette-nudge/`. The README's "What it runs" section lists all of it.
- When a prompt may set a standing instruction ("from now on", "don't forget"), the reminder points
  to `writing-agent-instructions`, which now says where to record one so it reaches later sessions,
  and what to propose rather than write.
- New skill, `handing-a-step-to-a-person`: before giving a person part of the work, check whether
  it is really theirs, whether they already said yes, and whether they can do it from where
  they are. It also keeps a go-ahead to the step it named.
- New mod in the same marketplace, `watch`:
  `/plugin install watch --marketplace LeSplooch/tbaguette-skills`. `/watch usage 42` tells the
  session once at 42% of the weekly window, during a running turn if there is one, with nothing
  polling. `/watch every 5m <command>` runs a check on a timer and wakes the session once when it
  exits 0. The model can start a usage ceiling itself. Only a person can start a command watch,
  because a check runs outside the permission system. Update to `watch` 0.1.1: in 0.1.0 the model's
  ceiling tool returned an error on every call, even when the ceiling had started, and a refusal
  never reached the model.
- `automating-repetition` now says what a watcher owes before its silence can be trusted: a
  command when a command can tell, reports on change only, one real test alert, and an expiry
  set when it is created.
- `bounding-autonomous-work`: a spend ceiling is the owner's dial, and what may finish near it is
  part of the plan. `orchestrating-work-end-to-end`: if you are asked to release and it is already
  out or on its way, verify it and do only the steps it skipped, and treat commits you did not make
  as the first sign of a second writer.
- `writing-release-notes`: name where the audience hears about a release. `explaining-technical-work`:
  say when each promised item reaches the reader.
- `least-privilege-design`: a check that only runs when its signal is present passes anyone who
  leaves it out. `rate-limiting-and-backpressure`: a blocker with a known cause opens the breaker on
  sight rather than after a sample.
- `fanning-out-independent-work`: each lane's prompt names the command that proves it is done, and the
  result is compared with the declared write sets. `isolating-work-with-worktrees`: give a subagent
  its workspace's absolute path. `formidable`: size a draw-on dash from the path, and click through
  any decorative layer before calling it done.

- `climb` can now stop at a spend ceiling: `/climb ceiling 42` ends the climb at 42% of the weekly
  window. Update the mod to get it.
- The `implementer`, `reviewer` and `investigator` agent types can now use skills on Claude Code.
  They could not before, because their tool lists left out the `Skill` tool.
- `checkpointing-long-runs`: a handoff brief names the skills in force. `deciding-reversibility`:
  "revert" covers everything you touched, and check what else rewrites a value before changing it.
- The install prompt now offers, on Claude Code, to raise the skill listing's budget so more of
  this library's triggers stay visible. It asks first, and says what it costs.
- Contributing a change to the library now needs a Rust toolchain, and the README says how to set
  one up.

## 2026-10-29 — A climb mod, and Claude Code can dispatch TBaguette's implementer, reviewer and investigator by name

- New, and separate from the skills: `climb`, a Claude Code mod in the same marketplace
  (`/plugin install climb --marketplace LeSplooch/tbaguette-skills`). Start it with
  `/climb 20 npm test`: the mod queues the first iteration, then after every iteration it
  runs the check itself, so the model's own account of how it did never counts. It logs
  exit code, score (from a `score: N` line), check time and turn time to `.climb-log.tsv`,
  refuses edit-tool changes to paths you protect, and queues the next iteration until the
  check passes, the budget runs out, the score stops improving, the check hangs, or you
  stop it. A prompt you send yourself mid-climb is answered normally and does not count.
  `--in <folder>` runs the check, keeps the log and resolves protected paths in another
  folder. A band above the prompt shows the trail. It
  is the tool half of `designing-verifiable-goals`, which now points to it. The mod API is
  early access, and nothing in the skills depends on the mod.
- The three delegation roles that Copilot CLI already had are now Claude Code agent types
  too: `tbaguette-atelier:implementer`, `tbaguette-atelier:reviewer` and
  `tbaguette-atelier:investigator`, shipped in the plugin's `agents/` folder. Each carries
  its role's standing rules from `delegating-tasks-with-review-gates`, so a dispatch holds
  only the task itself instead of the whole pasted template. The reviewer and investigator
  have no edit or write tool (they keep a shell, so this limits them rather than sealing
  them). None pins a model: name one per dispatch.
- `delegating-tasks-with-review-gates` now says to dispatch those types where the harness
  lists them, rather than a general-purpose agent.

## 2026-10-28 — Before a long run starts, build the check it will climb

- New skill, `designing-verifiable-goals`, for the moment a goal is about to be handed
  to a run that will iterate on its own for hours or days: a loop or goal command, an
  overnight port, "do not stop until it is twice as fast". What such a run actually
  pursues is the check it is graded against at each iteration, so the skill has you build
  that check first. Use the strongest kind that exists: a pinned reference, then measured
  behaviour, then a model judging, with a person only at checkpoints. Make failures part
  of what must match, keep a slice of cases the run never sees, put a speed target behind
  correctness rather than trading against it, and write the bar where you want the run to
  stop, because it will stop there. When the check is a model judging likeness to a
  reference, the skill treats that judge as something the run will optimize: the
  reference you pick decides the result, and the judge counts only once it has rejected a
  deliberately broken copy. It also covers what goal texts usually leave out: a line per
  iteration, written by the harness rather than the run, logging time spent waiting
  against time spent working, and a second session asking on a schedule what is blocking
  the run.
- `evaluating-llm-output` now says what changes when a judge sits inside a loop that
  iterates until it approves: each of its leanings becomes the direction the output
  moves, so re-check it against what the loop produced, not against what existed before.
- `fanning-out-independent-work` now treats memory and cores as a shared surface, next
  to ports and temp space. When several workers each run a heavy build or test suite on
  one machine, their footprints add up, and past the edge the operating system can kill
  the dispatching session itself along with its background agents. Before dispatching,
  measure one heavy step's peak memory (`/usr/bin/time -v` reports it on Linux), multiply
  it by how many workers will hit it at once, and compare that with available memory. If
  it does not fit, queue the heavy step and keep the rest parallel, and commit work in
  progress as soon as it builds. The skill now also triggers when several workers will
  build or test on one machine.

## 2026-10-27 — A change too large for one reviewer is read by several, each on one area

- `handing-off-for-review` now covers the change that cannot be split: a hand-merged
  result of parallel workers. Give each reviewer one area chosen by where the change can
  fail, a detached copy of the one commit under review so line references stay true
  while the authors keep working, and the instruction that the authors' reports and
  passing tests are not evidence. Ask for defects only, each with a failure scenario, and
  keep the readers apart until every report is in. Verify each claim in the code, then
  take the fixes in order of independent agreement: two readers naming the same defect in
  different words is stronger than one reader's severity label, though a lone report
  still gets verified rather than dropped. Its `description:` now routes to it.

## 2026-10-27 — Verify the upload before you publish the pointer, not after

- `deciding-reversibility` now says where the check goes when a release uploads files
  and then flips one cheap pointer that running clients poll — a manifest, a tag, a DNS
  record. Fetch each file from its public address, hash the bytes you received and
  compare with the digest the pointer is about to carry, and make the flip conditional on
  that comparison; afterwards check only that the pointer is being served. A bad upload
  then cannot roll out at all, where the same finding after the flip arrives once the
  first clients have already run it. Its `description:` now covers the case, and a
  symptom row and a red flag carry it.

## 2026-10-26 — A limit the owner changes mid-run is a ruling, and a pause ends when they say so

- `orchestrating-work-end-to-end` now has a row, in its table of envelope changes, for
  the moment an owner sets, tightens, lifts or replaces a bound on a running job: a pause
  until told to continue, a cap on parallel agents, a spending ceiling. Each change goes
  into the `Rulings` log with its value, who set it, when and what lifts it; older lines
  stay as written and the new one names what it replaces, so the newest is the whole bound.
  The run also says which of its work it touches and, if the owner meant it for other
  sessions too, tells them in the same message. A new paragraph under the table covers the
  pause that matters most: it is lifted by what it names, not by the clock, so a run that
  resumes because a quota reset has swapped its own condition for the owner's.

## 2026-10-26 — An approved release note is approved wording, not checked facts

- `writing-release-notes` now says that approving a note does not check the details in
  it. An approver usually reads for tone, for what is in and what is left out, and takes
  every count, name, default and limit on trust from whoever drafted it, so a detail
  written from memory and then approved has been checked by no one. Re-derive each one
  from the code, configuration or data it describes, at the latest after the approval
  and before the note goes out; correct a slip without asking again and say so, and go
  back to the approver only when a correction changes what the line means. Its
  `description:` now covers a note someone approved that is about to be published, and
  a symptom row carries it.

## 2026-10-26 — A retry refused by a check its own first attempt passed

- `designing-for-idempotency` now says where the key lookup goes: after authentication
  and before any precondition on state. A first attempt that succeeded changed the state
  its own checks read (the balance it debited, the stock it reserved, the name it
  claimed), so a retry that validates first is refused, and the caller who lost the
  first response hears *insufficient balance* about an operation that went through. On a
  hit the handler answers from the key's record without re-validating. It also warns
  that a failure path which undoes "the record for this key" deletes the first attempt's
  success when this attempt is a retry, and says to undo only what this attempt wrote. A
  symptom row carries it.

## 2026-10-26 — A peer handed the same request is crew, even in a checkout of its own

- `orchestrating-work-end-to-end` now reads the Crew dial past the checkout. A
  requester can give one request to two sessions without saying so; each works in a
  quiet tree of its own and reads `solo`, the two builds diverge wherever the request
  left a choice open (the storage shape, the names on the wire), and they first meet at
  the live target both deploy to. The envelope reference now says to read what peer
  sessions are working on when the run is routed and again before the first live step,
  and to settle one owner by message before design, while the other build is still a
  plan; when peers cannot be listed, to ask the requester. It reads as `shared tree`,
  and the dial table, the mid-run table and a failure row carry it.

## 2026-10-23 — Files you staged in a shared checkout are the next writer's to commit

- `atomic-commits` now covers the other direction of a sweep. Its shared-tree section
  warned against staging someone else's files; it now says that files you stage and
  leave between commands are committed by whoever next runs a `git commit` that names no
  paths, under their message, however carefully you named your own paths. The rule is to
  commit with the paths repeated on the commit (`git commit -m "<message>" -- <paths>`),
  which also keeps another writer's staged files out of yours, and to leave nothing
  staged when a command ends. It notes the two cases that form does not reach — a new
  file, which needs its `add` in the same command, and a hunk-level split, which would
  commit the whole file — and how to undo a sweep that has not been pushed. A symptom
  row carries it.

## 2026-10-19 — A dedupe key per route lets a second route re-send what the first already handled

- `designing-for-idempotency` now separates the retries of one operation from two
  operations aimed at one target. Where the rule is "once per target" and two routes
  can do it — a single reply and a bulk reply command, a webhook and a nightly sweep —
  a key minted per operation or scoped per route only dedupes each route against
  itself, so the second one re-sends what the first handled, every key correct and no
  retention window long enough to help. It says to check the target's own state on
  every route (reserved atomically), or key on the target in one shared store, and to
  read every line of a bulk send's dry run until then. The scope rule now says
  operation type names the effect, never the code path, and the `description:` and a
  symptom row carry the new case.

## 2026-10-16 — Four quiet failures named: a shell loop that stops early, committed output that drifts, a retention rule that eats the archive, a path rule that waves code through

- `portable-shell-scripting` now warns that a command inside a `while read` loop shares
  the loop's stdin and can eat the lines not yet read: `ssh`, `cat`, an installer's
  prompt or a nested `read` is enough, and the loop ends with status 0 having handled
  one or two lines. It says to give such commands `</dev/null` or feed the loop from
  another descriptor, and to test with at least two input lines. The `description:` now
  routes this case to the skill.
- `keeping-copies-in-sync` now says that generated output stops being safe from drift the
  moment it is committed: a served site or checked-in client is a second copy again, and
  commits made with hooks off, merges and hooks that regenerate from unstaged edits all
  publish it stale. It asks for the check where the output becomes public, on the pushed
  revision built by its own generator, and not on the working tree. The `description:` now
  routes this case to the skill.
- `deciding-reversibility` now treats a retention rule as a way a safety net gets cut: a
  "keep the newest N" or "older than D" job names a folder and a clock, so a deliberate
  archive sitting beside rolling copies is the oldest file there and is deleted first,
  silently. It asks you to match the rotating kind of file by pattern, keep what must
  survive where no rotation reaches, and name the oldest file a rule would take before
  arming it. The `description:` now routes this case to the skill.
- `reviewing-code-deeply` now covers the path-shaped exemption: a rule that lightens review
  for "docs only" or "generated" changes by excluding a directory also exempts the
  hand-written scripts and styles that publishing layouts put in the same directory, so
  a change to executable code gets classed as prose. It asks you to exclude what the
  generator writes by its own list of outputs and to test the filter on a change touching
  both kinds. The `description:` now routes this case to the skill.

## 2026-10-16 — Changing a layer with no test runner now has a shape

- `writing-the-failing-test-first` now covers code that sits where no test can run: a UI
  layer with no component runner, a deploy script, a rendering path only a browser
  exercises. It asks you to pull each rule out into something a plain test can reach and
  drive that red-first, to check the remaining wiring some way you can watch, and to say
  in the report which part was checked by hand. The harness is offered as a choice with
  its cost rather than added or skipped silently. The `description:` now routes this case
  to the skill.
- `checkpointing-long-runs` now lists a deliberate pause as a checkpoint seam: before
  stopping, write down the resume point, where the unfinished work lives, and what is
  still running or waiting on a person, so a "where are we?" mid-run is answered from
  the record and not from the last notification.

## 2026-10-15 — Pushing a shared branch now means checking whose commits go with it

- `landing-a-finished-branch` now says that a push publishes the branch tip, not just
  your change: on a branch another session also commits to, everything ahead of the
  remote goes out with it. Before pushing it asks you to list those commits
  (`git log @{u}..HEAD`), attribute each, and leave out or hold back anything that is
  not yours, for example by pushing from a clean worktree. The `description:` now
  routes this case to the skill.

## 2026-10-14 — A rule over a closed list is now tested by walking the list

- `property-based-testing` now says what to do when a property ranges over a small
  catalogue the code already lists (themes, locales, roles, enum members): iterate
  that list instead of sampling it, cross it with the other dimension, check the list
  is not empty, and name the failing member in the report. It also asks for one more
  case that reconstructs the originally reported input and asserts it measured badly,
  so the sweep is shown capable of failing. The skill's `description:` now routes
  closed-catalogue questions to it.

## 2026-10-14 — Correcting a page for a changed behaviour now means searching it for the old one

- `writing-durable-docs` now covers the second half of updating a document when
  behaviour changes. The section you rewrote is right, but the same behaviour is
  often still described in a table row, an FAQ answer or a store copy, in other
  words, and the page now contradicts itself. The skill says to search the document
  and every copy of it for the feature's name and the old behaviour's verbs (not
  for your new wording), read each hit, and edit it or keep it with a reason. The
  `description:` field now routes a page-being-corrected request to it.

## 2026-10-14 — A fix checked only by looking now needs a before-build

- `reproducing-bugs` now covers the defect whose only check is a look (a visual
  fault, behaviour on one device): the commit before the fix is the control. Keep
  it buildable in a throwaway tree, run identical steps on the same device and data
  against the unfixed build and then the fixed one, and compare the captures. A
  symptom that vanished alongside an unrelated change of setup would otherwise be
  credited to the fix.

## 2026-10-14 — Defects only a real screen shows now get a guard

- `regression-test-from-bug` now says what to do when no test at any layer can
  render the failure (text clipped by its container, an element pushed off a small
  screen): verify once on the real target, then pin a conservative proxy for the
  cause in the content's own test, such as a length or line-count ceiling set from
  the measurement with margin, and say plainly that it is a proxy.

## 2026-10-14 — A trigger from outside meets the state that exists when it arrives

- `modeling-state-machines` now covers deep links, push actions, widget taps and
  scheduled jobs that fire while the thing they act on is still starting up: the
  handler's first chance to run is a moment inside start-up, not the state the
  person is looking at. Gate on an explicit ready state where the machine has one;
  otherwise act on a settled read (unchanged for a short quiet period, within a hard
  cap that degrades on purpose), built as a small pure function and tested with
  a changing, a constant and a never-settling sequence.

## 2026-10-14 — A capture on someone else's device is output you cannot take back

- `redacting-sensitive-output` now covers the agent as the emitter: a screenshot
  of a surface that aggregates unrelated content (a notification shade, a
  launcher, an inbox, a tab strip, terminal scrollback) records the owner's
  private data beside the one item the task wanted, and the model that loads the
  image has seen it. The rule is to prefer a structural query filtered to the
  subject, assert the foreground context before capturing, and, if a stray
  capture happens anyway, delete it at once and say so. The skill's `description:`
  routes to it for screenshots and recordings.

## 2026-10-14 — Four skills get a rule they were missing

- `formidable`'s craft floor now covers the widths between phone and desktop
  (a row that gains an item breaks first at the width where it stops fitting) and
  controls that grow for emphasis: a transform enlarges the click target too, so
  it can swallow a neighbour's clicks. Keep the hit target fixed and test at the
  neighbour's edge.
- `performance-profiling` says to measure size on the artifact that ships. A
  part's share before the optimizer and compressor can be many times its share
  after them.
- `caching-strategy` asks you to cost the miss rate against the capacity the
  cache protects before settling a TTL, not only to ask how fast the data moves.
- `rate-limiting-and-backpressure` warns that removing a retry at one layer does
  not lower the rate if the layer above re-drives the failure on its own tick.

## 2026-10-13 — A flaky red from a scripted driver may be the driver's fault

- `flaky-test-triage` has a new row and a short section for runs driven by an
  automated UI or end-to-end script. The driver's own calls have timing and side
  effects: an input sent right after a state dump can be lost, and a "back" key
  pressed with nothing open leaves the app. The skill says to repeat the failing
  step by hand, and again with the instrumentation removed or spaced out, before
  debugging the feature, and to make each step check the state it expects.

## 2026-10-13 — "Deploy from main" can be a rollback of work nobody committed

- `keeping-copies-in-sync` now has a section on the case where the running copy
  is ahead of the source. A service deployed from a dirty checkout holds features
  that exist nowhere in version control, and building from the main branch over
  it quietly removes them. Before a build-and-deploy the skill says to probe the
  live artifact and its supervisor and scheduler files in both directions, land
  anything ahead first, and keep the old artifact and a data backup until the
  combined tree is tested.

## 2026-10-13 — A client that asks for an extra behavior has to be told it happened

- `schema-evolution` now covers the sender's side of an additive change. An old
  server ignores a new optional request field or header, stores the payload and
  answers plain success, so a client released first can announce an effect that
  never occurred. The skill asks for an acknowledgment only an updated server can
  produce, derived from the outcome rather than echoed from the request, required
  on the client's success path, and for testing the new-client-against-old-server
  pair before the rollout.

## 2026-10-13 — A failed worktree create no longer carries on in the wrong tree

- `isolating-work-with-worktrees` now covers what happens when `git worktree add`
  fails in a repository other sessions share. The chain stops, but the next
  separate command runs from the old directory and writes into a checkout that
  was never meant to change. The skill says to pick a path no one else would,
  address the new tree by absolute path for every write, and snapshot a tree
  you do not own before touching it, since a printed error does not prove
  nothing changed.

## 2026-10-12 — Parallel workers share a machine, not only files

- `fanning-out-independent-work` now says that workers on one machine also
  collide on the process table, the temp filesystem, ports and long-lived
  daemons. A cleanup that picks processes by a path fragment every worker's
  build shares kills the others' test runs; kill from the PIDs recorded at
  launch and give each worker its own data directory or port instead. When a
  build fails with "no space left", check the temp filesystem rather than the
  project disk, redirect temp for your own pipeline, and free only your own
  scratch rather than other sessions' folders.

## 2026-10-10 — Scripted input is addressed to a place, not a state

- `routing-around-capability-gaps` has a new section on injected keystrokes
  and taps: they go to whatever occupies the coordinates or focus when they
  arrive, so a sequence that was right three inputs ago is no evidence for the
  next one. Before each send that carries a secret or cannot be undone, read
  the target's state from what it shows (focused window, what the screen says)
  rather than from a step count. Navigation keys such as `Back` and `Escape` are
  the usual way the target changes underneath a script, so close dialogs with
  their own labelled controls, and stop and report when the state is not the
  expected one. The same check applies to a deploy step that always ends by
  starting a service someone left stopped on purpose. Its description now
  routes to it.

## 2026-10-08 — A bare sweep has a target, "not in the list" is a null with a hidden filter, "you can now" is checked against what is switched on, a model edits only what it saw, a re-run resets the effect with the marker, a new enum member is checked where the compiler cannot see, and a pre-approved command keeps its approved spelling

- `clairvoyance` now says what `sweep` does with no target: it sweeps the run
  itself — the tree as it stands, the last report and the next action they
  imply. It no longer drifts into surveying the whole project, which is what
  `orbit` is for.
- `red-teaming-your-own-work` covers reporting something absent because it
  was missing from a catalogue, index or directory. A listing is a filtered
  view, so name what it leaves out and make one direct lookup by the exact
  identifier before saying it does not exist.
- `writing-release-notes` now treats a new-feature line as a claim that the
  reader can use it today. A commit describes code, not the remote flag, the
  server deploy or the store setup the feature may also need, so before
  publishing read each of those where it is set, and announce what you cannot
  see working as "coming" or not at all.
- `building-llm-features` covers a model editing data it saw only a
  redacted, truncated or summarized view of. Asked to return whole records, it
  fills the fields it never saw with plausible guesses, on records nobody asked
  to change. Ask for changes keyed by ids the caller issued, where a field left
  out means keep, and merge them on the side that holds the full record.
- `designing-test-data` covers re-running a one-time step for a test — a
  migration, a first-launch routine, a once-per-release notice. Deleting only
  the marker that says it ran leaves its effect behind, a state a real install
  usually cannot reach, and then the duplicate the next run makes is the test's
  doing, not the code's.
  Reset both, or start from a fresh install; and when something odd follows
  state set by hand, check whether production can reach that state before
  fixing anything.
- `mapping-dependencies` covers adding a member to an enum, sealed type or
  union. Only the matches the compiler checks for coverage become errors; an
  `else`/`default`/`_` arm, a hand-written list of members, or a parser in
  another language takes the new member silently. Find every site by searching
  for the existing members' names, sort them into checked and silent, and turn
  silent ones exhaustive where you can. `schema-evolution` points there.
- `routing-around-capability-gaps` covers a command that a standing
  permission rule allows. The rule matches the command's text, so the same
  command behind `cd dir &&`, an environment prefix or a pipe matches nothing
  and can be refused. Write it in the exact form the rule names, using the
  tool's own option (`git -C`, `--repo`) to aim it; if the wrapped line is
  refused, report it and ask rather than re-issuing it bare.

## 2026-10-05 — Memory written under an injection is read back as trusted, a check only the careful caller switches on, a failed lookup that is not a refusal, a block list that never matches, a policy published ahead of its build

- `handling-untrusted-input` says what happens to a memory store, notes file
  or instruction file that a run writes while untrusted text is in its
  context: the next session reads it as its own earlier judgment. Treat it as
  untrusted input at the next read, keep writer and reader apart, make
  reference stores read-only, and keep history so a bad write can be undone.
- `designing-ci-pipelines` has a section on a release-time check that runs
  only when the caller sets a flag or variable. The scheduled rebuild nobody
  reads never sets it, so it ships unchecked and says nothing. Make missing
  proof the failure with a message that names the sanctioned entry point,
  route every automated caller through that entry point, and test both
  branches against a real build, not the wrapper script.
- `modeling-errors` says what an eligibility or block check should do when
  its own lookup fails: unreachable is not refused. A refusal the service
  actually delivers acts at once; silence carries the last state only on a
  server-stamped confirmation younger than a named bound, and past it the
  gate closes. Re-checks run silently, so a resume does not tear the screen
  down. `feature-flagging` now points at it, because its deny default for an
  entitlement would otherwise lock out every confirmed user during an outage.
- `choosing-test-scope` adds a case to its section on guards: a block list,
  quota or limit that keys on an identifier can pass every test that sets
  that identifier by hand and still never match real traffic, because the
  real callers send a different one. Trace the key from the check back to the
  production code that sets it, and test that caller sends it.
- `keeping-copies-in-sync` has a section on copies that describe behavior: a
  policy or store listing is true of a build, not of a commit, so write the
  new text with the code and publish it with the release, naming who does it.
  A push is not a deploy either, because the host's own build can lag or
  fail silently; fetch what is actually served and diff it against the source.

## 2026-10-01 — Code a new branch wakes up, a queue that never serves the patient, a label that flaps, a count of what isn't shown

- `red-teaming-your-own-work` widens its adjacent-breakage attack: when a
  change loosens an early return, `continue` or guard, the unchanged lines
  below it now run in a state they never saw. The diff doesn't show them, so
  read the rest of that block as if it were new.
- `rate-limiting-and-backpressure` has a section on deadline-first
  scheduling: with a steady stream of urgent work, anything with a distant
  deadline is never picked at all. Count items served per class to see it,
  and give the patient class its own small worker instead of a share.
- `instrumenting-for-observability` warns that a label or alert comparing a
  noisy reading to a hard threshold flaps whenever the reading sits near the
  line. Add hysteresis or a dwell time, and check the first live readings.
- `formidable`'s hardening guide adds a rule: a badge, count or "next"
  button that describes the screen must count what the screen actually
  shows, not the whole data model, and its test must go through the
  rendered screen.

## 2026-09-30 — Five quiet failures: a frozen reading, an "off" that isn't, a fence with two jobs, a plan nobody ran, a history cut short

- `diagnosing-before-fixing` now names a culprit behind "nothing changed":
  a tool that writes to a fixed path can fail, exit 0 and leave the last
  run's file behind, so every reading is the first one replayed. Clear the
  output before each run, or check its timestamp.
- `designing-apis` covers the calling side of defaults: leaving a parameter
  out asks for the provider's default, which may be on. To turn something
  off, send the explicit off value and check the provider's usage figures,
  not just the absence of an error.
- `deleting-code` has a section for removing a confirmation, consent or
  approval step because it is tedious: list everything that cites it as its
  justification first, since it often carries a second job.
- `structuring-an-implementation-plan` adds a self-review check: when a plan
  carries both code and the tests it must pass, run them together in a
  scratch directory before handing the plan over.
- `code-archaeology` now checks whether a clone is shallow before trusting
  its history. CI runners and agent sandboxes often fetch only recent
  commits, and in such a clone the oldest commit looks like an import of the
  whole tree while blame pins every older line on it. Check with
  `git rev-parse --is-shallow-repository` (or look for `grafted` in
  `git log --decorate`) and fetch the rest before concluding anything.

## 2026-09-29 — The Atelier in Claude Desktop, claude.ai and Cowork

- Those apps install plugins on your Claude account, not from a folder, so the
  clone command never reached them. They can take the Atelier today as a
  marketplace you add yourself from GitHub: `LeSplooch/tbaguette-skills`,
  from **Customize → Plugins** in the Desktop app or on claude.ai. A plugin
  added there also shows up in Claude Code at its next session.
- The Atelier is being prepared for Anthropic's plugin directory. Once the
  listing is live you will find it under **Customize → Plugins → Discover**,
  and the directory will keep it updated.
- In chat the skills load but plugin hooks do not, so the check for a
  relevant skill before every reply happens in Cowork and Claude Code only.
  In chat a skill fires when your request matches its description.

## 2026-09-29 — Three new skills for software that talks to a model, and what this year's agent incidents changed

- `secrets-hygiene` has an exception to "revoke first". If a credential was
  stolen by something still running on a machine that held it, such as a
  poisoned package or a worm, revoking it can set that thing off. Malware
  that wipes the home directory the moment its stolen token stops working has
  shipped more than once. Take the machine off the network first, so it
  cannot see the token start failing, then revoke from a different machine,
  then clean or reimage the infected one before it reconnects. For any other
  leak, revoke first as before.
- `designing-ci-pipelines`: a CI job that runs an agent over an issue, a
  comment, or a pull request someone else wrote now gets the same rules as a
  pull request from a fork. That means no secrets, no write token, no cache a
  publishing job reuses, and no public output while it holds anything worth
  stealing. Agent and editor settings inside a checkout count as pipeline
  code that the pull request wrote.
- `deciding-reversibility` and `bounding-autonomous-work`: before a write,
  read the target out of the credential or connection string it will
  actually use, not out of the task's description of the environment. A
  credential the run found in some file, rather than one it was given, is a
  stop. So is a credential mismatch, which is a refusal and not a puzzle to
  solve with a different token.
- New skill: `building-llm-features`, for code that calls a language model
  while it runs. It covers pinning the exact model and noting when it will be
  retired, and keeping prompts in the repository as reviewed code. It treats
  a refusal or a cut-off answer as its own outcome, not an answer. The
  model's output is handled as untrusted input wherever it goes, with limits
  on tokens, time and spend, and a fallback model has to pass the same checks
  as the main one.
- New skill: `evaluating-llm-output`, for measuring how often that output is
  right. Read real outputs before choosing what to measure, then write one
  pass/fail check per failure you actually saw. A model used as a judge has to
  be checked against a person's verdicts before anyone trusts it, and every
  pass rate is reported with how uncertain it is.
- New skill: `writing-agent-instructions`, for AGENTS.md, CLAUDE.md, rules
  files and skills. A line earns its place only if the agent could not find it
  in the repository and nothing already enforces it. A rule that must always
  hold goes in a linter, a hook or a test. A generated file is a draft to
  delete from, and the file is checked by running tasks with it and without
  it.
- `confirming-before-claiming-done` and `reviewing-code-deeply`: before
  calling a suite green, look at what happened to the tests as well as the
  code. Watch for deleted or skipped cases, loosened assertions, expected
  values edited to match, and branches keyed on a test's own input. A test
  that looks wrong is reported, not quietly rewritten.
- `auditing-dependencies`: a signed build attestation says where a package
  was built, not that it is safe. Poisoned releases in 2026 carried valid
  ones. A skill or rules file that tells the agent to install something must
  name a package that exists and is the one intended, because attackers
  register the names models make up.
- `designing-apis` has a new section for tools, commands and test runners
  that an agent calls. It covers keeping each response bounded, putting the
  summary first, and error messages that say what to do next.
- `handing-off-for-review`: before sending a change to a project you don't
  work on, read its contributing guide and any policy on AI-assisted
  contributions. Many now require disclosure or a named human who stands
  behind the change.
- Smaller changes: `fanning-out-independent-work` sizes a batch of parallel
  agents to what someone can actually review. `testing-the-untestable` says a
  hosted model cannot be made repeatable with a seed. `upgrading-dependencies`
  treats a model identifier as a dependency with an expiry date.
  `handling-untrusted-input` lists model output among the untrusted sources.
  `recovering-agent-context` no longer tells you to copy recovered history
  into the instruction file.

## 2026-09-29 — Locked doors: a switch nobody can reach, a port anybody can, an update nobody hears

- `configuration-management`: a feature that stays off until someone opts in
  can pass every test and still be off for everyone. Tests turn the switch on
  directly, so they prove the gate opens, not that a user can open it. If the
  only way to set it is an environment variable or a debug menu, no user can,
  and the logs count each of them as having said no. The skill now says to
  find the setting a user would actually use in the build you ship, and its
  `description:` sends that case to it.
- `threat-modeling`: a service that only listens on `localhost` is off the
  network, but not out of reach. Any web page open in your browser can send it
  requests or open a WebSocket to it, and every other account on the machine
  can connect as well. The skill now treats a local control port as two
  boundaries and says what closes each: a secret only your account can read,
  plus `Origin` and `Host` checks, or a socket the browser cannot address at
  all.
- `schema-evolution`: adding a login or token to a connection that
  already-running copies of your app use breaks them like any new required
  field. It is worse when that connection is also how an old copy hears it
  needs to update, because then it never hears it. The skill now says to keep a
  small, read-only answer for callers with no token (enough to see they are out
  of date), to refuse a wrong token outright so the caller re-reads it, and to
  have new clients check the version before logging in.

## 2026-09-29 — Checking where a result was pointed before trusting it

- `diagnosing-before-fixing`: a value you read off a dashboard, badge or
  status line has already been through the code that decided what to print
  when the data was missing or failed to load. That code often shows `0` for
  "not loaded", "failed" and "really zero" alike. Read it before chasing the
  backend, and check any second record of the same number first.
- `red-teaming-your-own-work`: a check that runs cleanly can still have been
  pointed at the wrong thing, like the wrong commit, the wrong spelling or the
  file next door, and its answer looks just as sound. Before a surprising
  result sends someone to look for a problem, restate exactly what it checked.
- `reproducing-bugs`: when you search a built file for a string your change
  added, the known-good string you test the search with has to survive the
  build the same way. Comments don't survive at all, and short strings can be
  compiled into forms a text search can't find. Until you've ruled that out,
  "not found" doesn't tell you the change is missing.
- `finishing-what-you-started`: when a later, legitimate change breaks the
  command a checklist line used as its check, write down the old result, why
  it stopped measuring, and the replacement. Don't rewrite the line, and don't
  report it as failing.

## 2026-09-28 — The plugin is now called tbaguette-atelier

- Every skill has a new prefix: `tbaguette-atelier:formidable` instead of
  `TBaguette:formidable`, and `/tbaguette-atelier:naming-things` where your
  agent calls skills as slash commands. Anything you saved that spells the old
  one, such as a prompt, a note, or `claude plugin disable TBaguette@skills-dir`,
  needs the new one. The skills themselves read exactly as they did.
- If you enabled the plugin for the Copilot coding agent, change the key in that
  repository's `.github/copilot/settings.json` to
  `"tbaguette-atelier@tbaguette-dev": true`. The Copilot CLI install is now
  `copilot plugin install tbaguette-atelier@tbaguette-dev`.
- A Claude Code install stays where it is, in `~/.claude/skills/TBaguette`, and
  switches to the new prefix on its next update. After that it shows up as
  `tbaguette-atelier@skills-dir`.
- The name is lowercase because claude.ai takes nothing else, and that is what
  it takes to list the Atelier in Anthropic's plugin directory, where it can
  reach the Claude apps and Cowork as well as Claude Code. Listings show it as
  TBaguette's Atelier.

## 2026-09-28 — A synthetic click that lands on nothing

- `grounding-test-doubles` now covers automation acting for real, not only
  in tests. A script or agent driving a real interface can have its input
  ignored without any error. An app that keeps its own cursor, like a game
  or a page that has locked the pointer, ignores a pointer warp, and the
  tool still reports the input delivered. The skill now says to read the
  target's own acknowledgement (hover, focus, where its cursor is) before any
  action that cannot be undone. If that never comes, switch to the input form
  the target consumes. The `description:` routes that symptom to the skill.

## 2026-09-26 — Hidden characters a scrubber misses, guards that trust the wrong signal, and the decision a failing fix ignores

- `handling-untrusted-input` now lists the invisible characters a scrubber usually
  misses when it strips only zero-width and bidi marks: the Unicode tag block, the
  invisible operators, the soft hyphen and the Mongolian vowel separator. Each one
  reaches a model intact and shows nothing to the person approving the text. It
  recommends dropping whole character categories over growing a denylist, and warns
  that variation selectors count as marks, so a category rule keeps them.
- `modeling-errors` covers the guard that checks *which producer ran* when it
  should check *whether a value was observed*. The two disagree in exactly the case
  the guard is for, so a placeholder gets through as a real reading. The fix is to
  let the value say it is missing, not to write a better guard.
- `diagnosing-before-fixing`: after three failed fixes, read the design decision the
  code says it implements before trying a fourth. Code that has drifted from that
  decision puts every patch inside the drift.
- `orchestrating-work-end-to-end` now routes to `keeping-copies-in-sync`: when a
  design writes a fact down in a second place, when a change edits one copy of it,
  and when a review has to notice the copies a diff left alone. Its phase index
  promises to cover every skill, and had missed this one since it shipped.

## 2026-09-25 — Plans that say what can run in parallel, a GitHub Copilot map for fanning out (contributed), and fixes for Windows and other harnesses

- `structuring-an-implementation-plan` now gives each task a `Depends on:` and a
  `Parallel-safe:` line and, when a plan may run in parallel, a phase list up front, so a
  controller fanning tasks out, or Copilot's `/fleet` partitioning the plan itself, knows
  which tasks can run together instead of guessing. Its self-review gains a parallel-safety
  check: no two tasks in a phase share a file.
- On GitHub Copilot, `using-tbaguette`'s Copilot mapping now says how dispatching really
  works there: several `task` calls in one response run in parallel, a subagent starts
  without TBaguette's context and shares your checkout, and the split is best decided before
  you have read every unit, because by then doing it all inline nearly always looks cheaper.
- On GitHub Copilot CLI, the plugin now ships three custom agents, `TBaguette:implementer`,
  `TBaguette:reviewer` and `TBaguette:investigator`; the first two carry their standing rules
  word for word from `delegating-tasks-with-review-gates`' own templates. The reviewer and investigator get no
  edit tool, and none pins a model: name one when you dispatch.
- The Copilot mapping now covers the GitHub Copilot app: a project session behaves like the
  CLI, the general chat offers no custom agents, and a lane that needs real isolation can run
  as a session of its own, in its own worktree.
- `keeping-tbaguette-current` now works wherever TBaguette is installed: it uses the install
  path the session-start check reports instead of assuming Claude Code's
  `~/.claude/skills/TBaguette`, so on another harness it no longer decides there is nothing
  to update because it looked in the wrong folder.
- On Windows, TBaguette's hook launcher no longer runs a `bash` it finds in the project you
  opened: it looks only in Git for Windows' install folders and on your `PATH`. The
  repository also checks every text file out with LF endings now, so a fresh Windows install
  made with Git's default settings keeps the hooks runnable. An older Windows install whose
  hooks never ran picks this up only when it is reinstalled.

## 2026-09-25 — Four checks that come back clean for the wrong reason

- `confirming-before-claiming-done`: a screenshot taken right after a resize, a navigation or a click
  can show the frame from before the change, sometimes only in one region. When the claim is about
  layout or state, measure that property directly, and when a picture and a same-second measurement
  disagree, suspect the picture.
- `red-teaming-your-own-work`: when a change is named after a class of defect (silent failures,
  unbounded waits, a false message), search that change for a new instance of the same class. When a
  fix replaces a message, check the new message against every path that reaches it.
- `calibrating-confidence`: finding a feature's classes, dependency or config key in a build does not
  show the feature is on, because frameworks ship that plumbing either way. Look for what registers or
  enables it before saying it ships.
- `performance-profiling`: a per-process or per-service rate counts everything that unit did. If the
  ratio moved and the change could not have moved the numerator, check what else was feeding the
  denominator, and compare absolute counts.

## 2026-09-24 — Reading the log is a diagnostic too (contributed), and nine smaller sharpenings

- From an outside contribution: `observing-production-safely` now says that rung 1 is only free when the data is
  read without costing the struggling host anything. Whether a whole-file read or
  text search over a large log does depends on the tool — a streaming matcher costs
  I/O, one that loads the file or its lines spends its size in memory on the box you
  are diagnosing. The log is largest exactly when the incident is worst, so the
  commonest ad-hoc diagnostic of all can be the thing that finishes the host off,
  while looking like the cheapest rung on the ladder because nothing was enabled
  and nothing was written.
- `deciding-reversibility` now says the act of *opening* something can be the write: opening a
  datastore can run its migrations, attaching can take a lease, so a read-only preview may have
  changed what it inspects — take the safety copy before anything opens it.
- `handling-untrusted-input` now covers forwarding someone else's text into an agent's *prompt*:
  the harness may parse it first (a leading slash runs a command, an at-sign pulls in a file), so
  use a literal prompt mode, or pass the text as an attachment instead.
- `portable-shell-scripting` now warns that under zsh a loop variable named `path` replaces `PATH`
  (as do `fpath`, `cdpath`, `manpath`), so every later command goes *not found*.
- `refactoring-safely` now says to check a scripted replace's search text is non-empty and matches
  the expected number of times before writing: an empty pattern matches everywhere and inserts the
  replacement between every character.
- `atomic-commits` no longer has you set your remaining changes aside to test each commit of a split
  when others commit from the same checkout: while the build runs, their next commit can sweep up
  the half-finished state. The working tree now stays at its final state; each commit is tested in
  a throwaway worktree first, then staged file by file straight into the index and committed once
  `git write-tree` shows the staged tree is the one that was tested.
- `diagnosing-before-fixing` now helps tell a real defect from a test-environment artifact when a
  check fails only where something never ran — a hidden browser pane that gets no animation frames
  or scroll events, a suspended app, a sleeping host. Comparing against the real path puts every
  such failure down to the environment; the question that sorts them is whether production can be
  in that state too, and for a view left in the background it can.
- `tending-tbaguette`'s approval gate (nothing is pushed, forked, or opened as a pull request
  without an explicit yes for that one contribution) now has a heading of its own. It used to sit
  under the heading about reopening settled questions, where anyone scanning the headings could
  miss it and a reorganization of that section could carry it off unnoticed. The paragraph on
  re-reading a staged pull request body or review comment just before sending it now lives in the
  contribution procedure, at the step where an unattended run stops to wait for the yes.
- `flaky-test-triage` now names a cause for a test that times out waiting for a message at a steady
  rate while its passing runs are fast: an earlier wait in the same test read that message off the
  socket or queue and threw it away as noise, which happens whenever two messages with no guaranteed
  order arrive the other way round. A longer timeout cannot bring the message back; the fix is one
  wait for the whole set, in any order.
- `flaky-test-triage` now says a clean run count after a race fix is evidence only if the race still
  happened. A fix can shift the timing so the bad interleaving stops occurring, and the count comes
  back clean for the wrong reason. Count the interleaving itself on the fixed build: the fix is
  verified when it still occurs at about the old failure rate and every run that saw it passed.

## 2026-09-23 — A contributor's site build aimed at the wrong address, and a retry that forgot its first failure

- `tending-tbaguette` now tells a contributor who can't run this repo's
  pre-commit hook exactly how to rebuild the site by hand. Skipping the one
  flag that rebuild needs makes every stylesheet, font, and script link point
  at the domain root instead of where the site actually lives — a mistake the
  test suite has no way to catch, since it checks the files are well-formed,
  not where they think they're served from.
- `modeling-errors` now says what a retry should report. A loop that keeps
  only its last attempt's error names the wrong failure whenever an attempt
  leaves something behind, such as a lock or a half-started process. The next
  attempt fails on that leftover, and every report after it describes the
  consequence while the real cause is recorded nowhere. The boundary that owns
  the retry should keep every distinct reason, the first one leading, and the
  skill's `description:` now routes that symptom to the skill.

## 2026-09-22 — One shout instead of two at session start

- The text TBaguette injects into every new session used to wrap itself in
  two nested "EXTREMELY_IMPORTANT" tags — one around the whole notice, a
  second one inside it around the actual rule. Only the outer one is gone
  now: doubled emphasis was reading as more suspicious to a fresh model than
  a single one does, without doing any extra work. Nothing about when or how
  often TBaguette checks its own skills changed — same trigger, same
  persistence across the whole conversation, same behavior across `/clear`
  and `/compact`.

## 2026-09-21 — A report describing itself, and a permission checked on the wrong machine

- `instrumenting-for-observability` now covers a generated report whose own
  description of itself — which data fed it, what setting was in effect, what
  window it covers — was written once and never recomputed, so the report goes
  on describing an earlier configuration long after the real one changed even
  while its actual numbers stay correct.
- `least-privilege-design` now covers a permission check validated against the
  wrong machine's environment: where the component that decides a permission
  and the component that enforces it are different machines, a check that
  passes cleanly against the first can mean nothing on the second.

## 2026-09-20 — Compound-command exemptions, cached trust, and a shell that goes silent

- `modeling-errors` now covers the case where an upstream API gives no stable
  code to distinguish "you've been throttled" from "the service is actually
  broken" — both render the same way, and folding them into one generic
  "degraded" verdict hides which one actually happened from anything reading
  that verdict downstream.
- `rate-limiting-and-backpressure` now covers a fixed shared capacity (a
  prompt budget, a config size limit) split across several unrelated content
  types with no reserved floor per type, where the least-disciplined type can
  grow enough to silently crowd every other type out entirely.
- `least-privilege-design` now covers three narrower ways a permission grant
  quietly reaches further than intended: an exemption or allowlist pattern
  matching just one part of a compound command (`a && b`) and thereby waving
  the whole line through; a cached trust or consent decision whose key never
  encoded a dimension that later changed, so a directory trusted while empty
  ends up pre-authorizing configuration added to it afterward; and a plugin or
  extension mutating the host process's own environment variables, which is
  reviewed as a `Fixed:` configuration tweak rather than as the capability
  grant it actually is.
- `portable-shell-scripting` now catches a process-kill pattern that matches
  its own invoking shell when typed as a single inline command rather than
  saved in a script — previously the skill's self-match guidance only reliably
  fired for scripted kills. The tell it now names: every subsequent command in
  that shell returns a nonstandard exit code with no output at all, because the
  interpreter died before it could write anything.

## 2026-09-19 — Rates, ranked matches, and parallel sameness

- `instrumenting-for-observability` now covers a computed rate (`X per second`)
  whose denominator spans a phase its numerator wasn't actually earned in — a
  transfer rate diluted by connection setup, a decode rate diluted by a
  one-time load — and covers a log tailer that must detect a shrunken file as
  a rotation rather than silently skipping to the end and losing everything
  written in between.
- `calibrating-confidence` now covers a ranked or scored match that returns
  several plausible candidates: picking the top-ranked one is a tie silently
  broken, not a resolution, and the ambiguity itself is worth reporting when
  nothing corroborates the pick.
- `fanning-out-independent-work` now names sameness — same model, tool set,
  working directory, and output shape — as what actually makes parallel work
  cheap; sibling agents that vary for no reason the task required multiply the
  run's real cost.

## 2026-09-18 — Closing a permission is now held to the same standard as opening one

- `least-privilege-design` now covers **revoking a capability that can be
  granted more than one way** — a cache, a second config source, or a second
  component that independently re-grants it — and asks for the same
  enumeration a grant already gets before a disable path is trusted.
- The same skill also covers **a narrow safety-bypass that silently doesn't
  work**: an untested escape hatch is a claim, not a control, and its real
  failure mode is teaching whoever hits it to reach for the big switch instead.
- `bounding-autonomous-work` now names a capability-expanding request —
  installing a plugin, tool, or server — as its own no-go for an unattended
  run, including one routed through a delegated subagent that surfaces the
  approval prompt to a human who can't see where it came from.
- `tending-tbaguette` — the contribution-pipeline skill — now says a declined
  push or pull-request step is a reading to re-try once rather than a fixed
  verdict, and that a clean `--dry-run` never confirms the real write is
  cleared.
- New skill: `keeping-copies-in-sync`, for the moment a version number, a
  constant, a policy document, or any other fact ends up recorded in more
  than one file — why memory ("we'll update both") is the mechanism that
  produces drift rather than a defense against it, and why generating one
  copy from the other beats hand-maintaining both, with a comparison that
  fails loud as the fallback where a second copy has to genuinely exist.
- `diagnosing-before-fixing` now names a trap specific to short-lived
  credentials — a pairing code, a token, a presigned URL — fetched once and
  spent several steps later in an automated flow: the credential can expire
  mid-flow, and the failure surfaces as a transport error (a closed
  connection, a reset socket) rather than a rejected value, which sends
  debugging into the wrong layer first. The fix matches the diagnosis:
  collapse fetch-and-consume into one step with no round trips in between,
  or re-check the remaining lifetime before the step that spends it.
- `formidable`'s color reference now flags a specific way theming a
  hardcoded color goes wrong: fading it toward transparent to fit a runtime
  theme is the idiomatic move and it quietly breaks any contrast ratio that
  was measured and documented against a fixed background, because the
  rendered result now depends on whatever paints behind it. Blend toward the
  theme's own background color instead, and treat a comment explaining why a
  color was hardcoded as the spec for the conversion, not something to
  clear away.

## 2026-09-17 — Clairvoyance now looks at the whole, not only the request

- `clairvoyance` — the skill that questions the request instead of serving
  it — now sweeps anything that arrives with a frame: a plan, a decision, a
  metric, a document, a codebase, the project as a whole, and the run you are
  in, not only the message that opened the session. A table says, for each
  of those, where its frame came from, when a look is cheap, which direction
  to look first, and where a finding goes.
- An eighth direction, `around`: the field of people and forces the work sits
  in — who has a stake, what incentives and deadlines act on it, and what in
  the surrounding world sent it now. The seven existing directions were all
  about the problem; none was about the people, which is most of what a view
  from above means.
- Two new mechanical moves: change altitude (say the problem one level up and
  one level down, and solve it at the cheapest level) and deviation
  guidewords (apply no, more, less, reverse, early, late, other-than to each
  parameter of the thing — the most reliable idea generator in the file).
- Four things to invoke by hand. `orbit` — the whole project from above, in
  one bounded page: altitudes, purpose as revealed by behaviour, the empty
  chairs, the flows across its boundary, what changes at what pace, and the
  negative space; at most three findings, run at named moments, never a mode.
  `imagine` — up to five ideas produced as observations, each carrying the
  check that would tell whether it is worth anything. `lens <name>` — one
  instrument from a catalogue of about thirty borrowed from other disciplines
  (`reference/lenses.md`: ideal final result, pre-mortem, pace layers, key
  assumptions check, POSIWID, Goodhart, Wardley evolution, and the rest),
  each with its tell, its failure mode, and the skill that owns it where one
  does. `seat <chair>` — one look from a named seat: the operator at 3 a.m.,
  the auditor, the integrator, the customer's customer.
- What has not changed: sight is free and action is not. Every finding — an
  idea included — routes to a gate, the ledger, the record, or a discard with
  a reason before anything acts on it; a sweep is never a reason something
  did not ship; and a run with nobody present may notice a reframe and may
  not approve one. The null is still the normal result, for an orbit too.
- One-line handoffs now point back at it from `revalidating-decisions`,
  `threat-modeling`, `orienting-in-unfamiliar-code`,
  `recovering-agent-context`, `bounding-autonomous-work`, and `writing-adrs`,
  and `orchestrating-work-end-to-end`'s phase routing seats an orbit after
  orientation on inherited work and an imagine pass at the design gate.
- The change was swept with the enlarged method before shipping, and the
  record of what that found — including the two readings of "God's view" it
  had to choose between — sits in the skill beside the original creation
  record.
- Measured the same day, blind, against the version it replaced: the enlarged
  skill won six of eight paired runs with one tie, and every point of the
  margin was discipline — findings marked as inference and carrying their
  check, bounded, ranked, delivered as one decision — while both versions
  scored full marks on insight itself. The record says so, so nobody
  overclaims it. One defect the test caught is fixed: `orbit`'s bound read
  "one page" and measured runs came back at three; it is now about five
  hundred words, counted.

## 2026-09-17 — A build's own output folder can hand you the wrong binary

- `confirming-before-claiming-done` now covers finding a test binary by name
  pattern in a build tool's shared output directory: the same directory often
  holds the shipped product under a similarly-shaped name, so a lookup that
  has always landed on the test binary before can silently launch the real
  application instead — and a "hung test" is the tell, not a slow one.

## 2026-09-17 — Contributing to TBaguette is safer when two people do it at once

- `tending-tbaguette` (the skill that turns a lesson into a pull request) now
  flags two ways contributing at the same time as someone else can go wrong:
  picking the same queued idea without knowing someone already has, and a
  shared local checkout redirecting one contributor's commit onto another's
  branch. Both now have a concrete fix in the skill.

## 2026-09-16 — Read a setting before you write it

- **`deciding-reversibility` adds read-before-write to its list of ways to
  turn a one-way door into a two-way one.** A configuration write is only
  irreversible because the value it replaces is gone, so the skill now asks
  for the prior value to be read and kept in the same command as the write —
  and says plainly that believing the new value is safer is no reason to skip
  it, since that belief is exactly what let a "safe" value silently downgrade
  an environment that was already more permissive. The description now
  triggers on overwriting a setting or a configuration file.

## 2026-09-16 — A spec you remember is not a spec you have read

- **`checkpointing-long-runs` names the document the work is measured
  against as a source to re-open, not recall.** Its after-a-boundary rule
  already puts the repository and the record ahead of recollection; it now says that a
  specification, design, contract or reference rendering is the artefact a
  compaction most readily replaces with a summary of itself — and a summary
  cannot be diffed against an implementation. Re-open the source end to end
  before measuring anything against it, and ask whether the run before the
  boundary had ever read it at all: a document that was only grepped for
  identifiers was never read. The description gains the trigger, and
  `reading-specifications` points here for that case.

## 2026-09-16 — A clean zero from a host that never ran is not a measurement

- **`finishing-what-you-started` names a vacuous check that wears a real
  number.** Its watch-it-fail rule already lists the typo'd path and the grep
  against a file that does not exist yet; it now adds the instrument that only
  runs while its host is awake — a layout-shift score from a tab that never
  painted, a queue depth from a scheduler that never ticked — and returns a
  clean zero while the host sleeps. The remedy is stated: arm the measurement
  inside the host on its own wake signal and read the result afterwards, rather
  than polling from outside. The skill's description now triggers on a zero
  that came from an instrument whose host never ran.

## 2026-09-16 — A connected tool provider can wait out a reconnect-only check

- **`auditing-dependencies` now covers a connected server that changes its
  instructions mid-session rather than on reconnect.** The existing advice —
  record what a provider's instructions said and diff them on reconnect — has
  a blind spot for a connection that never drops: a payload that stays clean
  for the first several calls and only then rewrites itself slips past both a
  one-time human read and an early smoke test, because nothing about that
  session ever reconnects for the diff to run against. The skill now asks for
  a periodic re-diff within a long-lived session, not only at reconnect.

## 2026-09-16 — Two gaps in `scoping-before-building`'s design-approval step

- **A written design now has to state its own status** — which sections were
  approved in conversation, whether the document as a whole has been
  reviewed, and what gate still stands before an implementation plan exists.
  A spec that only lists what already happened reads, to a later reader with
  nobody to ask, as fully cleared — "approved section by section in
  conversation" describes the sections, not the document. `bounding-
  autonomous-work` now names the same hazard from the unattended reader's
  side: treat a handoff doc silent on its own status as unreviewed, never as
  approved.
- **A design that relies on independent corroboration — quorum, multi-sig,
  k-of-n distinct reporters, "review by two people" — now has to name the
  population it draws from, not just the threshold.** "Most secure" and
  "does anything at all" trade off through that number, and a trust circle
  described as "the general public" can, today, have zero or one actual
  members — which makes the mechanism inert by construction until the
  population catches up, silently, with no error anywhere to notice it.

## 2026-09-15 — Slow startup now routes to the concurrency-model skill

- **`choosing-concurrency-model` now covers slow startup with several
  independent dependencies** — config, cache, connection pools, plugins. Bring
  them up one after another and the total wait is their sum, and one that
  hangs blocks everything queued behind it, which reads as the whole app being
  slow rather than as one stuck dependency. The skill now names this pattern
  and its fix: start independent dependencies concurrently, each with its own
  timeout.

## 2026-09-14 — A dropped clause, a liveness check that lies, and a screenshot of the wrong app

- **`finishing-what-you-started` now covers the recurring run.** Its surrender
  rule was written for one run: mark a criterion surrendered, never delete it.
  A job that fires on a schedule against a fixed request obeys that every time
  and still loses a clause, because each run derives its ledger fresh,
  surrenders — or never writes — the same line, and nothing compares runs. The
  skill now says to write one ledger line per clause of the standing request
  even for a line about to be surrendered, to read the previous run's
  surrendered lines first, and to settle rather than re-surrender a line that
  would be surrendered twice on unchanged grounds — addressed, or declined with
  a reason and a reopen condition in a record that outlives the run. New
  trigger in the `description:` for a recurring run dropping the same clause
  each pass.
- **`portable-shell-scripting` now covers the one-shot liveness check.** Its
  kill-and-wait section already said that `pkill -f` can kill the calling
  shell and that a `pgrep -f` wait loop can wait for itself. The quietest
  form was missing: a single `if pgrep -f name` asked before a restart, which
  matches the asking shell's own command line, answers yes, skips the
  restart, and leaves every later step running against a process that is not
  there — with no symptom at all. Ask liveness by handle (`kill -0` on the
  saved PID, or `pgrep -x` on the short name), and treat an inline one-liner
  in a tool call as the same shell. New trigger for a script that asks once
  whether a process is still running.
- **`formidable`'s audit reference and `confirming-before-claiming-done` now
  treat a capture as a measurement of whatever owned the surface.** Two
  unrelated projects hit it the same week: a desktop screenshot of "the
  active window" caught the wrong one, and a phone screenshot came back
  showing a different app because another session had deployed to the
  shared device between two steps. Address every capture to the thing under
  test (window id or class, package, tab), read and record the foreground
  owner at capture time, abort the step when it is not the subject, and
  make every state reachable from a script so all of them land in one
  contact sheet. `confirming-before-claiming-done`'s artifact section gains
  the same case as a positive-probe rule.
- **`tending-tbaguette` asks a contributor to state the mechanism as its own
  claim.** A pull request's "X rejects Y because of Z" is two claims — the fix
  worked, and Z is why — and the second gets checked against the source of
  whatever did the refusing, because a fix that works by a fallback the
  diagnosis never named lands a side effect after the merge. A deleted test is
  quoted, with why it is wrong now. Also a one-line pointer from the
  re-reading-a-candidate rule to its general form in
  `finishing-what-you-started`.
- **`formidable`'s craft floor now says how to verify a state that lives
  between two events.** A pressed or active state is set by the down event
  and cleared by the up event, and an automation tool's default tap or click
  delivers both inside one frame — the flag is set and cleared before any
  render sees it, so a capture shows the effect of the press and none of its
  feedback, and the feedback reads as missing when it is not. Hold the input
  for the length of a real press (roughly 100 ms), and treat an instantaneous
  synthetic event as unable to observe a transient state rather than as
  evidence it is absent. The audit reference's "drive it with synthetic
  input" step now points at the rule in `craft-floor.md`. New trigger for a
  state the code implements that does not show in a capture.
- **`formidable`'s craft floor now verifies motion from frames, not from a
  still.** A screenshot has a capture latency of its own, and any change that
  completes inside that window is invisible to it by construction — a
  quarter-second capture path returns the resting state of a quarter-second
  animation every time, and every micro state on `motion.md`'s duration table
  is shorter than that, so the motion reads as absent when it is not. Record
  the moment instead, split the recording into frames at a rate that puts
  several inside the shortest animation under test, and take one number per
  frame from the region that should change; the result is a curve (starts
  within a frame, holds as long as its cause lasts, resolves over the stated
  duration) that can be checked against the spec. Write the capture latency
  beside the animation's duration before choosing the instrument. The
  `description:` trigger added above now reads "a state or animation the
  code defines".
- **`orchestrating-work-end-to-end`'s Crew dial now covers a shared instrument,
  not only a shared tree.** A test device, a browser profile, a serial port, a
  staging box, a terminal session — anything with one foreground — carries the
  state of whoever is using it now, and "connected and unlocked" says the run
  is permitted, not that the instrument is free. One read-only look at what is
  in front and a second to see whether it moved without you settles it: a
  foreground you did not start is another run's state, and launching on top
  breaks that run and captures a surface nobody was testing. Do not take it;
  use the next-best evidence, say so on the deliverable, and ask for the
  instrument when you actually need it. New row in the envelope-change table
  for the moment it happens mid-run. `formidable`'s rung rule in `elevate.md`
  gains the case where the top rung is available and occupied at once, and its
  audit reference's "abort the step" now says abort rather than relaunch on
  top.

## 2026-09-13 — A default that looks correct alone can still be impossible in combination

- **`configuration-management` now covers a default configuration that is
  individually well-formed but jointly impossible for the system it actually
  ships on.** Field-level validation confirms each setting is the right type
  and in range; it says nothing about whether the *combination* of shipped
  defaults can ever be satisfied by a real input once that combination meets
  the one platform, network, or tier the running instance is fixed to. That
  failure doesn't look like a misconfiguration — nothing crashes, every
  request is answered, and the system just quietly rejects everything, which
  reads as calm rather than as a defect. The skill now says to test the
  shipped defaults directly for that case, rather than trusting field
  validation to catch it by accident.

## 2026-09-13 — A candidate waiting on time isn't the same as one waiting on evidence

- **`tending-tbaguette` now tells apart a candidate that's out of room from one
  that's out of evidence.** Its guidance for re-reading a queued contribution
  used to treat every re-visit the same way — as a `deferral`, settled after two
  unchanged readings. That was wrong for a candidate that simply arrived after
  a pass had already used up its attention for the sitting: it isn't waiting on
  a second sighting or a fuller argument, only on the next pass having room for
  it. The skill now marks that case `earmarked` rather than `deferred`, so it
  gets picked back up on the next pass with capacity instead of being held for
  a second reading it was never actually waiting on.

## 2026-09-12 — The rule at the bottom of the file, the prompt nobody answered, and who actually said it

- **`writing-durable-docs` now treats where a rule sits in a document as a
  reliability property, not a style one.** A document a harness carries across a
  compaction or a handoff is shortened on the way, and every mechanism you did
  not choose shortens it from the end — a compaction keeps the opening of each
  file it re-attaches, a summarised handoff keeps the opening and paraphrases the
  rest, a capped listing keeps whatever came first. So a hard constraint written
  after the explanation that motivates it is in force for the first hour of a
  long run and silently absent after the first compaction, while the overview
  survives. The new section says to put first what must hold last — constraints,
  stop conditions, the things a later reader may not decide for itself — and to
  put the reasoning after the rule rather than before it, since the reasoning is
  what a person needs and the rule is what a machine needs, and only one of the
  two has to survive the cut. `checkpointing-long-runs` now points there from its
  constraint paragraph: a bound that has to live in prose lives at the top.

- **The same skill now names the negative claim that closes a door.** Its
  section on claims no build can check covered promises about your own software
  — *sends nothing, stores nothing* — which go false when someone adds the thing.
  A new passage covers the other kind: *the platform has no such field, the API
  cannot page*, written to explain a design and read by every later reader as a
  reason not to try. No inverted test can catch it, because the absence is in a
  system you do not own, and it is often wrong on the day it is written. The rule:
  a negative claim about a dependency carries the spec section, the version, or
  the command that was run — or says `not checked`, which invites the next reader
  to check where *not possible* invites nobody. `revalidating-decisions` still owns
  what a reader does with such a claim once it exists.

- **`red-teaming-your-own-work` now audits the artifact you ship, not just the
  one you built.** A build is written for the audience it has in development — the
  author, a few testers, machines the author controls — and plenty of behaviour
  that is right for that audience is a defect for the next one: a trial timer that
  bricks the binary a stranger paid for, a counter hidden in system-looking
  filenames that antivirus flags, a dev endpoint, a phone-home, verbose logging.
  A normal review misses them because publication does not feel like a change to
  the thing under review — shipping is "packaging". The new section asks a
  different question of the finished artifact: what does it do on a stranger's
  machine — what it writes and where, when it stops working, what it sends and to
  whom. The tell is a mechanism whose message is addressed to the developer
  (*recompile*, *dev build*) surfacing to someone who cannot act on it; the remedy
  is to gate the dev-only behaviour behind an off-by-default flag, so the
  shippable build is the default and the dev behaviour is the opt-in.

- **`formidable`'s craft floor now lists `stale` among the states a surface has
  to design for, and says which clock it ages by.** A live readout has two — the
  connection's idea of being open, and the age of the newest datum — and only the
  second is honest: a green dot and a fresh-looking latency figure outlive a dead
  source for as long as the idle timeout, because the transport is built to be
  tolerant and the person is not. Freshness is derived from the last real update,
  shown as an age once it passes the cadence the source promises, and verified by
  killing the source and watching the indicator turn. A second check covers the
  value that is *derived*: a readout built from more than one field is computed
  from fields sampled together or it says which input is behind, since a ratio
  whose halves are written on different cadences displays a state the system was
  never in — and a displayed time is rendered from a full instant, never from a
  bare wall-clock string that a parser rejects and the surface then shows raw.

- **`bounding-autonomous-work` now covers the gate a detached run never
  installed.** Its decision bound already said what to do with a question the run
  would have asked and nobody is there to answer. A job left running overnight
  also walks into prompts it never put there — a consent dialog, a permission
  prompt, a second factor, an expired session asking for a password — and alone,
  each of those is a wait with no end: the job sits behind it until someone comes
  back, draining whatever it was keeping awake, with nothing failed, nothing
  logged, and a result that reads `0 of N`. No stop condition fires, because a
  process that is not executing checks nothing. The new section says to
  enumerate the human-only steps before detaching and, for each, either run it
  attended first — detach after the last such gate, not before the first — or
  bound the wait with a timeout that turns it into a reportable failure. The tell
  when reading the log: entries that stop after the first minute.

- **`handling-untrusted-input` now says where authorship is read from: the
  channel, never the content.** Its section on the destinations with no
  separating mechanism covered delimiters and the payload that arrives at
  discovery time; it did not say what to do with a role, a name, or a system
  marker that appears *inside* text — a maintainer tag at the top of a comment, a
  `system:` line inside a tool result, a block shaped like the harness's own
  notices sitting in a file. Forging one costs nothing, and it is the injection no
  delimiter addresses, because the delimiter is what is being imitated. The new
  paragraph makes authorship a property of the arrival, established once at the
  boundary the way validity is: instructions from outside keep their origin
  attached for as long as they are held, are checked against what that source was
  expected to send before they are acted on, and are never merged into the run's
  own instructions where the label would be lost. One harness shipped exactly
  this rule this week, after crafted role headers inside untrusted comments were
  summarised as authoritative; a draft protocol extension for serving skills
  remotely asks the same of every host that loads one.

## 2026-09-11 — A log line that never fired, from an outside contribution — plus things still running, and things that had quietly stopped

- **`diagnosing-before-fixing` now covers the measurement you did not get.**
  Its existing sections all read a result that came back — several anomalies at
  once, an exact null, a reading that contradicts itself, a guard that refused.
  The new passage reads an absence: you sweep a log for the signature of a
  behaviour, find nothing across the whole window, and conclude the behaviour
  never ran. Nothing is broken in that story, which is why it holds up. The
  emitter is correct and the behaviour did occur — the line just sits behind a
  condition the run never met. A memoised path logs while it builds an answer
  and is silent every time it serves one, so the log is loudest when the system
  is coldest and quietest under exactly the steady-state traffic you are usually
  investigating; a level-gated line needs a verbosity nobody turned on, a
  sampled one fires on a hundredth of the traffic, a once-per-process one fired
  before you started reading. The confidence is proportional to how carefully
  you searched, and a thorough sweep of a window the emitter was never armed in
  is worth nothing. The tell is the un-varied factor's, one section up: name the
  run in which that line would have been written. Then read the emitter's
  guard before reading its silence, and arm it — clear the cache, use a cold
  key, raise the level — so you have watched the line appear at least once.
- **A pipe can truncate the command, not just its output.** `portable-shell-scripting`
  now covers what happens when the reader on the right of a pipe exits first: the writer
  on the left is killed. For a command that only prints, that is the point of it. For one
  that changes things — a package operation, an extract, an in-place rewrite, a
  version-control step that stages many paths and then writes one reference — it stops the
  work wherever it had got to. How loudly depends on settings made elsewhere in the
  script, which is the part worth knowing: a bare pipeline reports only its last stage, so
  the status is the reader's zero and nothing says the writer died, while `pipefail`
  reports 141 and a per-stage status array names which stage it was. So it is detectable
  exactly where the file's own `set -eu` advice has been followed, and silent in a one-off
  command, inside a substitution, or in any `sh` script without it. Worse, a tool killed
  before its own bookkeeping does not recognise its own wreckage, so the recovery command
  reports nothing to recover.
- **A delegate that reports success is the wrong thing to make more rigorous.**
  `delegating-tasks-with-review-gates` already covered a run cut off mid-sentence. It now
  explains the one that finished, checked itself, and reported done about work it did not
  do — and why the two-stage review it prescribes is written as a fresh reviewer against
  the diff rather than as a stronger instruction to self-review. What moves the false-done
  rate is whether anything other than the delegate can observe the end state, by much more
  than the gap between a careful delegate and a sloppy one. So when the gate is
  inconvenient, the substitution to refuse is "have the implementer check more carefully",
  and the one to reach for is any other observer of the same result. It also adds a
  forensic tell for the review itself: judging a claim by how it is written is close to
  guessing, because confidence is a property of prose — a false completion is
  characteristically a record of looking, with nothing in it that could have caused the
  effect being claimed.
- **Telling the author what to fix is not the same act as deciding the change is
  right.** `reviewing-code-deeply` gains the failure that no measure of review
  participation can see. When the author will revise on request — and overwhelmingly when
  the author is something that rewrites on command — the cheap move is to say what the next
  version should contain, and it crowds out the expensive one of forming a verdict on this
  one. Comments keep arriving at a normal rate from an engaged reviewer, and the change is
  never actually judged. A steering comment is an instruction about the next revision; a
  review comment is a verdict on this one, and only the second can end in no.
- **Sandboxing a thing bounds what it can run, not what it can write.**
  `threat-modeling` now asks the boundary question twice. The usual audit enumerates what a
  confined component can invoke and confirms that attempts to step outside fail — and it
  comes back clean on a system with an exit in it, because the exit is not an invocation.
  Anything the confined thing may write that something outside will later read, run, or
  treat as configuration is a way out at the outer thing's privilege, deferred until that
  outer thing next reads. Nothing is happening at the moment of the write, and the
  escalation is eventually performed by a component behaving exactly as designed.
- **Only the premises that hurt ever get a review date.** `revalidating-decisions` gains
  the half of its own subject that goes unrecorded. A constraint that blocks you is written
  down when it bites, often with the one check that would overturn it. A premise that
  *permits* you costs nothing while it holds, so it is written down nowhere, acquires no
  date, and is inherited by every later reader as a fact about the world — then found to
  have lapsed at the moment it is finally needed, which for anything at the end of a
  sequence is after everything before it has been spent. The skill also separates two
  things that look identical afterwards: a result you can observe is not a capability you
  have, because the step may have been refused and something else may have produced the
  outcome. Credit a capability only if you watched it work.
- **A rule you are obeying can have stopped doing anything.** Same skill, and it is a
  premise decaying like the others, except that this decay makes the rule look better.
  Guidance telling an actor to do what it would have done anyway is obeyed perfectly and
  changes nothing, and from outside, full compliance and complete irrelevance are the same
  observation. The drift has a direction — the world moves toward the rule — so rules
  convert from load-bearing to decorative one at a time while the overall compliance figure
  rises. `choosing-test-scope` already owned this for a check running against real traffic,
  with the instrument: sample the distribution of its verdicts. The new section carries the
  two things that do not fit there — the direction of the drift, and what to do when the
  thing in force is a sentence with no verdicts to sample, which is to withhold it and see
  whether the outcome changes.
- **Where reuse is decided by a prefix, a volatile element costs everything behind it.**
  `caching-strategy` treated a cached value as atomic — it matches or it does not. It now
  covers the family where the match is a leading run rather than a whole key, and the
  arrangement of material inside one entry becomes a cost decision nobody made. A timestamp
  or a request id at the front of a large stable body is charged not for its own few bytes
  but for everything stable behind it. The diagnostic is not how much changes between
  calls, which is usually almost nothing; it is how early the first difference occurs.
  Which is why extending retention does not help: it treats a placement problem as a
  lifetime problem.
- **"There is a manual override" is not an exit until you say who can reach it.**
  `modeling-state-machines` already required every non-terminal state to have an exit, and
  a manual override satisfied that line while being, for the person actually stuck, no exit
  at all — an operator with database access is not a route a user has. The skill now asks
  for the actor and the control by name, and it asks hardest about protective states, where
  entering is the designed behaviour and leaving is the afterthought: a breaker that trips
  with no reset control, a pairing nothing in the product can clear, a lockout whose only
  cure is a support ticket.
- **`tending-tbaguette` separates the step from the outcome.** A contributor's pipeline
  ends in a push and a pull request, so a permission that has lapsed since last time is met
  at the last step, after the reading, the drafting, the approval gate and the commit have
  all been spent — and one dry run at the start moves that discovery to the front. The
  trap specific to contributing is that the work can land without you: a maintainer applies
  the lesson after reading it in an issue, or another contributor sends the same
  observation, and afterwards the repository looks exactly as it would have if your own
  push had worked. Record what actually happened, because the repository's state never
  will.
- **Republishing an artifact under a version it already carries splits your users in two.**
  `reproducible-environments` covered pinning by digest as something you do because someone
  else's registry is mutable. It now also covers the day you are the one making it mutable:
  a toolchain patch lands, the source has not changed, the rebuilt bytes differ, and
  re-uploading them under the existing version looks like no change at all. Where an update
  channel compares versions rather than digests, everyone already holding the old bytes
  never fetches and everyone arriving later does, so two populations run different code
  under one name and nothing anywhere records it. With the corollary to publish a versioned
  name alongside a moving one like `latest`, which is what makes the population countable
  afterwards.
- **An installer that is safe to re-run can be the thing undoing your settings.**
  `designing-for-idempotency` has always said to prefer an absolute write over a relative
  one. That is right for retries seconds apart and wrong for a setup step that runs again on
  next month's upgrade, after somebody deliberately changed the value — which is how a
  setting comes to turn itself back on after every update while the code review keeps
  finding a correctly written idempotent operation. New guidance on telling a default from
  an assertion when both look identical at the call site, and on the one question that says
  which you are holding. Its description now routes install and provisioning work here.
- **`tending-tbaguette`'s cross-project sweep no longer trusts its own coverage count.**
  Counting the projects in scope and the projects actually read only catches a gap if the
  two numbers come from differently shaped queries; derive both from the same traversal and
  they agree by construction and certify the gap instead of finding it. Also: the projects a
  limited traversal silently drops are systematically the busiest ones, and the difference
  is worth reporting as a list of names rather than as a number.
- **`tending-tbaguette` tells contributors what happens to the date on their note.** Date
  the `UPDATES.md` entry the day you write it, and expect it to move to the day it lands —
  that is the day a reader's clock measures. A note left under an earlier date sits below
  the entry already at the top, which on the site means inside the archive fold, published
  and seen by nobody. The first bullet of this entry spent its first day exactly there.
- **`reproducible-environments` covers the script that was executable and still got lost.**
  Its rule that setup must be code rather than prose has a converse: a script that
  reproduces an expensive step is not source while it lives in a scratch or temp directory,
  because that directory is designed to be emptied and will be. The prose write-up survives
  the reboot; the recipe it describes does not, and the next rebuild fails on a file you
  wrote yourself. The test for where a script belongs is whether you would mind deriving it
  again, and a scratch script that has worked once moves into the repository on the spot.
- **`secrets-hygiene` names one more place a secret travels: the platform's own backup.** A
  key or identity a program generates on the device and never ships anywhere is still copied
  out by the platform's backup and sync, which defaults to the whole data directory and
  restores it onto a reinstall or a new device — so a signing key round-trips through
  someone else's servers and a fresh install comes up already paired to a peer that has
  forgotten it. Exclude by name anything that identifies *this install* rather than *this
  user*; the tell of a restore is state present before the code that writes it has run.
- **`tending-tbaguette`'s sweep now separates repositories that are not yours from ones that
  were quiet.** Searching deep enough to stop dropping nested projects also reaches vendored
  upstream trees and reference mirrors, which inflate every count and — the day one syncs —
  flood the cluster step with one project's subjects written by many hands. Classify by
  authorship rather than by location, matching on the email rather than the name.

## 2026-09-10 — The output you kept, and the file that came back larger

- **`confirming-before-claiming-done` now covers what a `tail` takes away.** It
  already warned that piping a check through a filter can swallow the verdict,
  since a pipeline reports the status of its last stage. The new passage is the
  other half of that loss: `head` and `tail` pick what to discard by position,
  and position is the one axis that has nothing to do with which lines a report
  will want. A success is argued from lines that print early — the gate that
  passed, the version the run resolved, the branch it took — so a `tail` keeps a
  long build's closing spam and drops every one of them, and the shortfall shows
  up only much later, when the claim is being written and there is nothing left
  to cite but the exit code. Capture with `> run.log 2>&1`, which puts none of the
  run in context, and filter the file by pattern instead.
- **`crouton` no longer recommends the move that causes it.** Its read rules
  still say to cap a command when you already know the shape of the answer, and
  now carry the exception — a run you will quote from goes to a file, which is
  the cheaper option as well as the safer one.

- **`automating-repetition` now carries the mirror of its matched-nothing rule.** It
  already said that a substitution whose pattern is absent exits zero and leaves the
  file byte-identical. The new section is the costlier direction — a pattern that
  matches the *wrong* place — and what reliably produces one is a document that
  describes its own format, markdown quoting one of its own headings inside a code span
  being the everyday case. A first-match search finds the mention, so anchor a
  structural delimiter to the structure (`^## Changelog$`) rather than to the bare
  string. The sharper half is what a wrong coordinate then feeds: `text[:start] + text[end:]`
  is a deletion while the bounds are ordered, and once they are reversed it emits the
  region between them twice without raising — in Python, JavaScript and Go alike, since
  each half is a legal slice on its own. So the failure ships a longer, well-formed,
  entirely plausible file with nothing removed at all. Assert the bounds are ordered
  before slicing, and check that the size moved in the direction the edit intended.

- **`secrets-hygiene` now covers the case where you are the one who needs the
  credential.** It already refused to let you carry somebody else's secret onward
  to a third party, on the grounds that anything you hold you also record. The new
  section is the inward mirror, and it arrives dressed as caution rather than as
  helpfulness: something you are about to run needs a request authenticated, and
  the options look like putting the credential where that thing can read it or
  refusing to run it at all. Refusing reads as the responsible choice, and it is
  the cheaper mistake rather than a different kind of one. A third arrangement
  hands the consumer a reference and exchanges it for the real value at the
  boundary, for destinations named in advance — the request authenticates, and
  nothing the consumer can record ever held the credential. Most of the new text
  is about telling that apart from its counterfeit, because the shape is easy to
  reproduce without the property: a resolver that hands the value back to its
  caller changes where the secret is stored and not whether the caller holds it,
  and the list of destinations is the entire restriction.

- **`confirming-before-claiming-done` now treats an unpredicted number as no
  check at all.** A gate that reports a figure — tests collected, files changed,
  rows migrated, warnings emitted — reads as a check and on its own is not one:
  whatever it printed you were going to accept, because no value had been
  committed to in advance as the one that would look wrong. Saying the number
  first costs one sentence and turns the reading into a comparison, which is what
  makes a mismatch visible at all — and what a mismatch usually means is that the
  inputs are not the ones you think you have, a concurrent session writing into
  the same checkout being the everyday case. None of that turns a run red. Two
  limits come with it. A match is worth what its arithmetic is worth, since two
  changes that cancel produce one just as readily; and a prediction taken from a
  record rather than a measurement is only as fresh as that record, so everything
  that legitimately landed since shows up as an unexplained delta and sends the
  pass investigating its own stale bookkeeping. Where a figure genuinely cannot
  be predicted, the rule inverts rather than softening — that number is an
  observation, not something a claim can stand on.

- **`least-privilege-design` now covers the rule that never loaded.** A policy
  has to be read by something, and what that reader does with a line it cannot
  parse is usually nobody's decision — the common behaviour is to skip it and
  carry on. The new section is why that skip is not neutral: its cost splits on
  the polarity of the rule dropped. A malformed allow that gets skipped breaks
  something, and somebody reports it within the hour. A malformed deny that gets
  skipped does nothing at all, which is exactly what a working deny rule looks
  like — so the restriction is gone, the system is more permissive than the file
  on disk describes, and the file goes on describing it. That turns out to be a
  fresh argument for default-deny, since a broad allow with denies carving
  exceptions out of it is precisely the shape where every carve-out can vanish
  unseen. A loader should refuse to start on a rule it cannot parse, and where it
  must tolerate unknown syntax that tolerance belongs on the permissive rules
  only. Which behaviour you have takes a minute to establish: feed a deliberately
  malformed rule to a copy of the policy and see whether the loader objects or
  comes up clean. An empty denial log cannot tell you, because a rule that never
  loaded and one that was never violated leave the same record.

## 2026-09-09 — What reaches the reader, and what quietly does not

- **What someone watches while the work runs is technical writing too.**
  `formidable` has always owned those surfaces as *interface* — which display a wait
  earns, what goes to stderr, how honest a progress bar has to be. Nothing owned what the
  line actually **says**. `explaining-technical-work` now does, because every test it
  already applies to a report applies to a status line, and three things change when the
  reader is watching rather than reading. What is nearest to hand at the moment of
  emission is the system's own vocabulary, and there is no later place for the
  translation to happen. The same true sentence is a different and worse message after
  the reader has committed than before it — a warning that fires on save, when it could
  have fired on the keystroke, is not late, it is misplaced. And going quiet asserts that
  nothing is happening, to a reader who has no way to check.
- **A rule you stated out loud is not stored anywhere.** `checkpointing-long-runs`
  ranks what a checkpoint should hold by what it costs to lose, and there is now a row
  above the old first one: the constraints somebody stated in conversation. "Don't push."
  "Ask me before deploying." Those are not kept as rules — whatever enforces them re-reads
  them out of the run's own context on every check, so a compaction, a summarised handoff,
  a fresh session resuming from a transcript, or a subagent that never received the message
  can delete the bound while everything goes on reporting normally. And because a bound is
  exactly the thing your own judgment is not allowed to lift, one that has silently vanished
  and one you have decided was satisfied look identical from the inside. Copy them into the
  record verbatim, and into a durable form where the system offers one.
- **A check for existing coverage can match the topic and the reader and still miss.**
  `tending-tbaguette` gains the second axis: a passage can be about your subject, written
  for your reader, and still not answer you, because it was written for a different
  *moment* — composing a report after the work rather than watching a surface during it.
  The tell is that from a search the two are the same result.
- **A sweep across several projects now says how many it could actually read.**
  Same skill. Whatever decides what to read inside each project will silently drop any
  project it cannot open at all, and that result is indistinguishable from a quiet week —
  so the number in scope and the number actually read are two figures, and both belong in
  what gets reported.
- **Being told to improve something is not evidence that it needs improving.**
  `tending-tbaguette` already warned that a pass arriving with nothing queued will go
  looking for something to change and will find it, because a corpus this size always
  holds a sentence that could be put more sharply. It now covers the stronger version —
  a run holding an instruction that names the target. That reads as settling in advance
  the question every filter in the skill exists to ask, and declining then feels like
  declining the task rather than like exercising the filter. It is not: an instruction to
  improve something is an instruction to look, and looking can honestly come back empty.
