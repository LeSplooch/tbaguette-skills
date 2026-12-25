# canvas

A Claude Code mod that opens TBaguette's hardened offline Plan Canvas and Shadow-DOM UI Canvas
directly from the session and delivers your review verdicts, anchored annotations, and exported
UI edits back into the conversation cleanly. It pairs with `verifying-perceptual-output` and the
single-binary `atelier canvas` loopback server.

## Install

At the prompt of a terminal session:

    /plugin install canvas --marketplace LeSplooch/tbaguette-skills

From a shell:

    claude plugin install canvas --marketplace LeSplooch/tbaguette-skills

In the desktop app: click + next to the prompt box, then Plugins, Add marketplace with
`LeSplooch/tbaguette-skills`, then Add plugin.

## Use

    /canvas plan <file>    open an offline Plan Canvas to annotate and approve or request changes
    /canvas ui <file>      open an offline Shadow-DOM UI Canvas to inspect, resize, edit, and export HTML
    /canvas status         show the active canvas session, URL, and state file
    /canvas close          shut down the active loopback canvas server cleanly

Only a person typing `/canvas` directly can open or close a canvas server. Every server binds
strictly to `127.0.0.1` on an ephemeral port with a random 256-bit per-server bearer token,
strict `realpath` workspace containment, strict CSP headers, and zero external CDN requests.

## How it behaves

- **Two-phase pending-feedback backstop.** When a turn attempts to stop while a canvas session is
  active, the mod claims pending review feedback (`take`), delivers it once into the session, and
  confirms delivery (`confirm`) — aborting the claim back to pending if delivery fails so no
  review is ever silently lost.
- **Single-pass Stop guard.** Honors `stop_hook_active` and delivers at most once per user turn
  so the backstop never traps a session in an infinite Stop loop.
- **Open-session surfacing.** On `session.start`, restores the quiet status badge and toasts if a
  canvas session is still active so pending reviews are never forgotten.
- **Top-chrome verdicts only.** Approvals and edit exports originate strictly from authenticated
  top-window chrome — never from iframe `postMessage` channels.

The mod API is early access, and nothing in the skills depends on this mod.
