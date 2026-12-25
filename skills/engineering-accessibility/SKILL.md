---
name: engineering-accessibility
description: Use when building, reviewing, or auditing user interfaces for accessibility (a11y) across web, desktop, or mobile — semantic HTML and native controls, keyboard navigation and focus management, ARIA invariants, color contrast and non-color state cues, screen-reader announcements, reduced motion, and scalable typography. Covers engineering accessible widgets from first principles and catching defects automated scanners miss.
---

# Engineering accessibility

## Overview

Automated accessibility scanners catch roughly 30–40% of real defects — missing `alt` attributes, low contrast, broken ARIA references — and miss keyboard traps, broken focus restoration, unlabeled custom controls, unreadable reading order, and silent state updates. Build accessibility into semantic controls, focus flow, and state transitions from the start rather than bolting ARIA attributes onto clickable `<div>` elements at the end.

## When to use

- Building interactive components (dialogs, menus, tabs, comboboxes, tables, toasts, drawers, forms, drag-and-drop)
- Auditing a UI before release (`formidable`, `verifying-perceptual-output`)
- Reviewing custom controls, styling changes, animations, or responsive/zoom layouts
- **Not for:** overall visual craft and aesthetic hierarchy (`formidable`) or end-to-end functional flow coverage (`auditing-ui-interaction-flows`).

## The five engineering rules of accessibility

1. **Native semantics before ARIA.** Use `<button>`, `<a href>`, `<input>`, `<select>`, `<dialog>`, and native mobile/desktop accessibility roles first. Never recreate a button with `<div onClick>` unless you also implement role, keyboard activation (`Enter` + `Space`), focusability, disabled semantics, and touch targets. Bad ARIA is worse than no ARIA.
2. **Complete keyboard operability & visible focus.** Every interactive action must work with keyboard alone (`Tab`, `Shift+Tab`, `Enter`, `Space`, `Escape`, arrow keys for composite widgets). Never suppress focus outlines (`outline: none`) without providing a high-contrast `:focus-visible` indicator. When opening a modal/drawer, move focus inside and trap it; when closing, restore focus to the exact trigger element.
3. **Never convey state by color alone.** Pair color cues (errors, required fields, status badges, diffs, chart series) with text, icons, patterns, or programmatic state (`aria-invalid`, `aria-current`, `aria-checked`). Verify contrast ratios (`>= 4.5:1` normal text, `>= 3:1` large text and interactive boundaries/icons).
4. **Announce asynchronous changes cleanly.** Route transient status messages and errors through live regions (`role="status"` / `aria-live="polite"` for updates, `role="alert"` for blocking errors), associate form errors via `aria-describedby` and `aria-invalid="true"`, and ensure every icon-only control has a clear accessible name.
5. **Respect user preferences and scaling.** Honor `prefers-reduced-motion`, test at 200% zoom and narrow viewports without horizontal scroll or clipped text, preserve logical DOM/reading order matching visual layout, and maintain comfortable hit targets (`>= 44x44` CSS px on touch / `>= 24x24` minimum).

## Manual 3-minute check (catches what scanners miss)

1. Put the mouse aside and complete the primary user journey using keyboard alone.
2. Open and close every modal, popover, and menu — confirm focus enters cleanly, `Escape` closes it, and focus returns to the opener.
3. Zoom to 200% and toggle reduced motion — confirm zero overlapped controls, zero clipped errors, and zero forced parallax/autoplay motion.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Automated a11y audit passed 100%, keyboard users cannot submit the dialog | Custom `<div onClick>` controls and broken focus trap invisible to static lint |
| Closing a modal drops focus back to the top of the page | Trigger element ref was not saved and restored on close |
| Screen reader announces "button" ten times in a toolbar | Icon-only buttons lacked `aria-label` or visually hidden text |
| Error message appears visually but screen reader says nothing | Inline error lacked `aria-describedby` linkage or live-region announcement |

## Red flags

- `outline: none` without a replacement `:focus-visible` ring.
- Positive `tabindex` values (`tabindex="2"`) overriding natural DOM focus order.
- Clickable `<div>` or `<span>` elements carrying `onClick` with no keyboard handler or interactive role.
- Calling a UI "accessible" solely because an automated Lighthouse or axe check returned zero warnings.
