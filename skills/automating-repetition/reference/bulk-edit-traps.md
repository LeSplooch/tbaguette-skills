# One-shot bulk edits and silent-zero-exit traps

Moved verbatim from `SKILL.md` so the automation ladder, total cost, watcher silence, interval claims, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap).

## A bulk edit runs once, so the ladder does not apply

The ladder assumes a tool with a future — run it beside the manual process, compare, promote it a rung. A one-shot mechanical edit has no future to earn trust in. Thousands of generated values across dozens of files get exactly one run, and the review that would normally catch a mistake is precisely the review that a diff of that size defeats: nobody reads the four-thousandth line with the attention they gave the first.

So the trust has to be built into the applier instead, and it takes two checks that fail in unrelated ways.

**Structural — write the tool to refuse, not to report.** For each file, assert every property that must hold before a single byte is written: every key present in the reference set and absent from the target, every format placeholder surviving unchanged, no value using an escaping form the target renders literally. Then refuse the file outright when any assertion fails. Apply-and-report is the weaker shape by a wide margin, because it produces exactly the artifact nobody can review — a mostly-correct bulk diff with the failures narrated somewhere above it.

Such a validator commonly catches nothing on the day it runs, and that is not evidence it was unnecessary. Its value is that it made a whole class of error impossible to commit, which is a property of the tool rather than an event in the log.

**Semantic — then ask what that tool cannot see.** The structural check is blind by construction to anything shaped correctly and meaning the wrong thing: a value in the wrong language entirely, a description attached to the wrong key, a number in the right format and the wrong unit. Every assertion above passes on all of them. Catching that needs a second check aimed at content rather than shape, and it usually looks nothing like the first — scanning each file for characters, units, or vocabulary that have no business being in that file at all.

The transferable move is the question, not either check: **what class of error would pass every assertion I just wrote?** Ask it while the assertions are fresh, because that is the only moment their blind spot is obvious. A tool that validates and refuses, with nothing aimed at what it cannot see, feels like a safety net and is half of one.

## A replacement that matched nothing exits zero

Pattern-driven edits share a blind spot, and it is not in the part that writes. `sed -i`, a regex codemod, a scripted find-and-replace, an `UPDATE ... WHERE` — each is handed a pattern and a substitution, and each *succeeds* when the pattern is absent. Nothing matched, nothing was written, the file comes back byte-identical, and the exit status is zero because no error occurred. None did. The command did exactly what it was told, to nothing.

Whether that gets caught depends entirely on what is being treated as the signal. An empty diff is conspicuous to anyone who looks at it; the failure survives because exit zero already answered the question, so nobody does. And it arrives at the least suspicious moment — one edit inside a batch of twenty, or a pattern written against the file as it was remembered rather than as it is, after a rename, a reformat, or an earlier edit in the same session moved the anchor out from under it.

So an edit that is *supposed* to change something has to assert that it did. Count the matches and fail on zero rather than trusting the substitution's own status; capture the target before and after and refuse to continue on an empty diff; read a database's affected-row count back and compare it against what the predicate was meant to select. All of them are cheap, and each separates two claims that every mechanical editor reports with the same number: **ran without error**, and **did the thing**.

That is the asymmetry `writing-the-failing-test-first` is built on, met through a different instrument. A test never watched failing and a substitution never watched matching share one failure — nobody has confirmed the thing is pointed at anything, so the agreeable result it returns is worth nothing.

## A pattern that matched the wrong thing exits zero too

A pattern that matches nothing at least leaves the file alone. The costlier half of the same blind spot is a pattern that matches somewhere you did not mean, handing the edit coordinates that are structurally valid and semantically wrong.

The reliable source of a wrong coordinate is **a document that describes its own format.** Markdown quoting one of its own headings inside a code span, a config whose comments name its own keys, a log line whose payload contains the character the log is split on, a fixture holding the separator it is parsed with, a script containing the string it greps for. Each holds a *mention* of the structural marker as well as the marker itself, the mention is usually the earlier of the two, and a first-match search finds mentions.

So anchor a structural delimiter to the structure rather than to the bare string — `^## Changelog$` under multiline matching, `\n## Changelog\n`, or the parser that already knows what a heading is. A bare substring is the only form that cannot tell a heading from a sentence about one. In a file of that kind, assume the mention exists rather than checking whether it does today: one added next week breaks an edit that was correct when it was written.

A wrong coordinate is still only a wrong number. What turns it into a wrong file is that the operation it feeds never checks that its bounds are ordered. `text[:start] + text[end:]` is a deletion while `start < end`; reverse the two and it emits the region between them **twice**, raising nothing as it does — in Python, in JavaScript, and in Go, each half is independently a legal slice, so the language never sees the pair. The script runs to completion and exits zero. `sed` does not complain either: `sed '8,3d'`, meant to cut lines 3 through 8, deletes line 8 alone. The degenerate case returns data rather than an error.

That is what carries it past review. A deletion that goes wrong deletes something, and a missing section is the kind of damage a glance finds. A deletion that ran backwards produces a longer, well-formed, entirely plausible file with nothing removed and a region of it duplicated, and nothing in the command's own output says so.

Two checks close it, and neither of them is reading the diff:

- **Assert that computed bounds are ordered before slicing**, and that each was found rather than defaulted. A bound that came out of a search is a computed value sitting where a constant appears to be, and nothing downstream will reject it for being the wrong one.
- **Where the edit has an intended direction, compare the size before and after against it.** A removal that made the file bigger is the whole diagnosis in one number, and it fires on every version of this failure regardless of which delimiter went wrong.

`calibrating-confidence`'s *A search result is the input to a check, not the check* owns the case where such a result is read as an answer. This is the case where it is used as a coordinate, and the two differ in what being wrong costs: a wrong answer leaves a wrong belief, and a wrong coordinate leaves a wrong file.
