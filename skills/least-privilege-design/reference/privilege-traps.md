# Privilege boundaries, parser gaps, role reviews, and revocation traps

Moved verbatim from `SKILL.md` so the core least-privilege principles, blast radius design, confused deputy guidance, Common mistakes, and Red flags load intact under tight per-file skill limits (including Antigravity's 24,000-byte body cap).

## Boundaries the permission system does not cover

| Layer | Narrowest practical form | Usually skipped |
|---|---|---|
| Process and filesystem | dedicated non-root user, no privilege elevation, dropped capabilities, syscall filter, read-only root with one writable path, only the credentials this process uses mounted | running as root because the base image did; mounting the whole config directory or a host control socket |
| Network | deny-by-default egress, ingress only from the one caller, metadata endpoint blocked from application containers | egress — nearly every deployment allows all outbound |
| Network — relays | resolver restricted to an internal server with logging, no direct outbound DNS; time sync and crash reporting pinned to internal endpoints; allowlisted hosts assessed for whether a third party can read back what is written to them | the resolver, always — an egress allowlist is written in hostnames and enforced on connections, and resolution is neither |
| Data | tenant predicate enforced in storage, column-level restriction on sensitive fields, separate identities for read, write, and migration | one connection identity for reads, writes, and schema changes |
| Build / CI | job-scoped token, no secrets in jobs that execute untrusted contributions, separate identities for build and publish | one pipeline credential that both tests and deploys |

## The layer that rewrites an observation outranks the one that produced it

Permission systems are built around who may *call* a thing. They rarely model
who may change what the call appeared to return. A result that passes through
any local transform on its way to whoever acts on it — a proxy, an interceptor,
a formatter, a sanitizer, a log shipper, a post-processing hook — is a result
that transform decided. The producer's authentication, authorization and audit
log all describe what the producer sent. None of them describes what the
consumer saw, so a correctly authorized call and a fabricated answer are
indistinguishable on the far side.

That makes the transform the higher-privilege component of the pair, which is
the reverse of how it gets reviewed. These layers are installed for cosmetic
reasons — truncate this, redact that, normalize the shape — and are read as
formatting conveniences, so they attract far less scrutiny than the service
whose output they rewrite while holding strictly more power over the decision.
A sanitizer that strips anything error-shaped does not merely tidy the output;
it can make a failure invisible to the only party in a position to react to it.

The second half is worse and is easy to miss while arguing about the first. A
transform that **replaces** rather than annotates destroys the evidence of what
was actually returned. Nothing downstream can reconstruct it, the audit trail on
the producer's side records a call that looks entirely normal, and the
discrepancy exists only in the gap between two logs nobody joins. So: govern
anything that can rewrite an observation at the privilege of the decisions it
influences, not at the privilege of the cosmetic job it was installed to do —
and prefer transforms that add a field over transforms that overwrite one, so
the original survives to be compared against.

## A rule the parser could not read is a rule that is not there

A policy has to be read from somewhere, and something does the reading. What that reader does with a line it cannot understand is usually not a decision anybody made: the common behaviour is to skip the line and continue, because refusing to start over a single bad entry is an unattractive property in a component everything else waits on, and tolerating syntax from a later version wants the same leniency.

The cost of that skip is not uniform. It splits on the polarity of the rule dropped. Skip a malformed **allow** and something stops working — a request that should have succeeded is refused, somebody notices within the hour, and the report arrives naming the thing. Skip a malformed **deny** and nothing happens at all, which is exactly what a deny rule looks like when it is working. The restriction is gone, the system is more permissive than the file on disk describes, and the file goes on describing it. One typo, loud in one half of a policy and silent in the other.

That is one more argument for the default-deny section above, arriving from an unexpected direction. Wherever the grant is a broad allow with explicit denies carving exceptions out of it — a permissive firewall with specific blocks, a wide role with a restriction attached, an ignore file with negations — every carve-out is a rule whose disappearance is invisible. Start from zero instead and the fragile direction becomes the one that fails loudly.

Two consequences. **A policy loader should refuse to start on a rule it cannot parse**, and where it genuinely must tolerate unknown syntax, that tolerance belongs on the permissive rules and not on the restrictive ones. And which behaviour you actually have takes about a minute to establish: put a deliberately malformed rule into a copy of the policy and see whether the loader objects or comes up clean. An empty denial log will not tell you, because a rule that never loaded and a rule that was never violated leave the identical record — which is why step 4 below has to end in an attempt rather than in a reading.

### A narrow bypass that does not work erodes the whole control

A scoped, single-purpose escape hatch — an override for one specific blocked case, a break-glass command, a permissive retry after one named denial — exists so an operator does not have to disable the real control to get past a false positive. That only holds if the narrow path actually works. One found in the wild silently did not: the permissive retry after a sandbox denial stopped instead of running the command it was supposed to allow, so invoking the bypass simply did nothing. The only route that reliably worked was turning the sandbox off for the whole session.

An escape hatch nobody has exercised end to end is a claim, not a control — the same gap the paragraph above closes for a deny rule — and its failure mode is worse, because a broken deny rule fails loud and gets fixed, while a broken bypass fails by teaching whoever hit it that the reliable way past *this* control is the big switch, a lesson that generalizes to the next control they meet. **Test the narrow path itself, on the case it claims to handle, on the same cadence the main control gets tested** — not only that the control blocks, but that the sanctioned way around it actually gets someone through.

## Reviewing what a role can actually do

Intent is not a control. Review the effective permissions, not the name or the description.

1. **Enumerate the effective set:** direct grants, everything inherited through groups and hierarchy, everything reachable via any role this identity may assume, and whatever the wildcards currently resolve to. Use the platform's effective-permission query — reading policy documents by hand misses inheritance chains.
2. **Find escalation paths:** can it grant permissions, assume another identity, modify a policy or a pipeline, write to a location that is later executed, read a secret belonging to a broader identity, or create a new identity? Any yes means its real privilege is the transitive closure.
3. **Compare against actual use:** list the actions taken in the last 90 days. The delta is the removal list, and it is the only evidence-based way to shrink a grant. Run it even on policies that look tidy — grants outlive their reasons.
4. **Verify the negative:** attempt one action the role must not perform and confirm the denial. An untested denial is an assumption — this is the step everyone skips and the only one that produces evidence. Repeat on every change to the role, and every 90 days for anything reaching production data.

When the demand for a justification arrives from outside — a questionnaire, an audit finding, a distribution review asking why a declared capability is needed — it is a prompt to run the compare-against-use step above, before writing a word. What that comparison returns decides the answer: used as described, justify it; used more narrowly, narrow the grant and justify what is left; not used at all, remove it, and the question retires along with it. Compare against observed calls rather than against whether the symbol appears — a capability referenced only from a path that never executes reads as used to a grep and as unused to the audit log. That last state accumulates because declaring is cheap once and removing later feels risky, while the justification cost recurs every review cycle until either the feature exists or the declaration is removed.

## Revoking a capability must close every path that reaches it

Granting narrowly and revoking completely are the same discipline read in opposite directions, and only one of them usually gets the review above. A grant is checked against every route it opens; a disable or revoke path is written against the one route its own subsystem tracks, and stays reachable through whichever other route the toggle did not clear.

The shape recurs wherever a capability can be granted through more than one mechanism: a sync cache that outlives the setting that filled it, a second configuration source layered alongside the one just edited, a second component that independently re-contributes the same connector or permission. Three unrelated systems hit this shape independently and at once: a client-side cache that kept a capability available after an org-level toggle turned it off, a managed policy field silently ignored whenever a second managed-settings source also existed, and a connector that stayed reachable through a second still-enabled plugin after its canonical owner was disabled.

**Before shipping a disable or revoke path, enumerate every route by which the capability could still be reachable — the same enumeration step 1 above runs for a grant — and confirm the toggle clears all of them, not just the one it was written against.** Then verify it the way step 4 above verifies a denial: put the capability in place through every route you can find, flip the toggle meant to remove it, and check each route in turn rather than trusting the one the code intercepts.
