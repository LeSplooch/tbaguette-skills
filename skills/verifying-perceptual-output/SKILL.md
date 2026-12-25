---
name: verifying-perceptual-output
description: Use when checking rendered UI, 3D scenes, animations, video, synthesized or mixed audio, voice/TTS output, generated images, or print/PDF layouts; when tests pass with zero errors yet output looks rough, aliased, misframed, or anatomically wrong, or sounds harsh, clipped, doubled, or silent on first click; or when matching a live build to a mockup or concept target. Covers multimodal capture selection, side-by-side target comparison, generated-asset constraint audits, and matching the viewer's real environment.
---

# Verifying perceptual output

## Overview

Zero console errors, a clean shader compile, a non-empty file, and a passing numeric RMS check all prove the pipeline ran. None of them proves the scene reads cleanly, the button fits, the voice pronounces terms naturally, or the generated illustration kept every constraint in the brief.

Perceptual defects are invisible to text-only checks. When your model or harness accepts images, audio, or video directly, inspect the real rendered output with those senses. When it does not, route inspection to a capability that does (`routing-around-capability-gaps`) or state plainly that the output was never seen or heard — never infer visual or audible quality from code or metadata alone.

## When to use

- After building or changing a UI surface, 3D world, game scene, animation, camera path, shader, or PDF/print layout.
- After synthesizing, mixing, filtering, or triggering music, SFX, or voice/TTS audio.
- After generating images, icons, sprites, textures, video loops, or concept mockups with a media model.
- When a user reports that something looks cheap, rough, blurry, aliased, clipped, overlapping, stuck, or off-model — or sounds harsh, distorted, doubled, cut off, or silent at first interaction.
- When optimizing or porting a visual/audio implementation that must remain perceptually identical to a reference.
- Not for: UI layout, hierarchy, typography, and motion *design* craft (`formidable`). Not for: proving non-perceptual build, test, or deploy claims (`confirming-before-claiming-done`). Not for: end-to-end interactive UI state-transition and form/navigation flow testing (`auditing-ui-interaction-flows`). Not for: setting up automated numeric optimization loops (`designing-verifiable-goals`).

## Choose the capture that matches the sense

A still frame cannot hear audio or measure a quarter-second transition; an RMS meter cannot hear sibilance, clicking boundaries, or doubled playback. Capture in the medium where the defect actually lives:

| Output class | Required capture | What to inspect |
|---|---|---|
| Static UI, 3D scene, chart, PDF | Real target-viewport captures (desktop + narrow mobile) plus 3–4× zoomed crops of edges, seams, text, icons, and hands/faces | Hierarchy, contrast, aliasing, clipping, overlapping controls, empty space, font fidelity, corner/border polish, lighting mood |
| Motion, animation, camera, transitions | Short video recording or multi-frame filmstrip spanning the full beat (including entry, peak, settle, and reduced-motion) | Smoothness, pose/silhouette accuracy, frame-rate drops, snapping, duration against spec, unintended flicker or trailing artifacts |
| Audio, SFX, music, voice/TTS | Rendered audio clip (`.wav`/`.mp3`) or live capture, listened to directly | Clipping, harshness/sibilance, clicks/pops at boundaries or loops, doubled/overlapping playback, loudness balance, sync to animation/beats, pronunciation of acronyms and domain terms |
| Generated image, sprite, or video set | Every individual output file opened at full resolution and alongside its references | Hard brief constraints, pose/limb alignment, extra fingers/objects, garbled text, aspect ratio, border/watermark leakage, style consistency across the whole set |

If an artifact is longer than a few seconds or covers many views, sample representative boundaries (start, midpoint, peak action, end, smallest and largest viewport) rather than opening only the title screen.

## Visual target first, then hill-climb side-by-side

For visually ambitious work — a new theme, bespoke hardware-styled control, 3D building/interior, game world, or marketing visual — code alone tends to converge on flat wireframes and generic stock layouts.

1. **Establish the target before coding.** Generate or select concrete reference mockups (same aspect ratio and mood) and lock the visual direction once before implementing.
2. **Render the live build and compare side-by-side.** Open the target image and the real capture together. Judge concrete gaps across material depth, lighting and ambient falloff, color temperature, typography, edge sharpness, framing/empty space, and stylistic unity across sibling views.
3. **Iterate until the gap closes.** Treat each mismatch as a specific defect to fix, rebuild, re-capture, and re-compare. Do not declare a redesign finished on the first render that merely compiles or resembles the wireframe.
4. **Match sibling assets to their thumbnail or reference.** When a menu, card, or map preview promises a palette and mood, verify the playable or opened view actually delivers that palette and personality.

## Audit every generated asset against its hard constraints

Image, video, and voice generators frequently report success while quietly dropping a key constraint from the prompt. Never forward or ship a generated asset unread.

Before showing or embedding each asset, check it against an explicit per-asset checklist drawn from the brief:

- **Subjects and identity:** everyone requested is present and recognizable against the references; no stray unrequested characters or duplicates.
- **Pose and anatomy:** limb orientation, hand count, finger joins, gaze direction, and body overlap actually match the reference (not merely "similar vibe").
- **Text and graphics:** every letter, number, logo, and symbol is spelled accurately, unwarped, and readable at the target display size; prefer compositing real text or real product screenshots over asking a generator to draw your UI or copy.
- **Set consistency:** palette, line weight, framing, lighting direction, and aspect ratio match every other asset in the batch.
- **Clean edges:** no unexpected monitor bezels, desks, watermarks, perspective tilt, or cropped edges when flat/full-bleed output was requested.

When two attempts repeat the exact same defect, stop burning retries on identical phrasing: change the prompt structure, simplify competing constraints, swap or annotate the base reference image, or switch to deterministic compositing.

## Match the viewer's real environment

A capture that looks crisp in a default headless browser or local test runner can still break on the user's real device:

- **Fonts and rendering engine:** headless environments often lack system/brand fonts, GPU acceleration, or the real WebView engine (WebKit vs Chromium), silently substituting metrics and changing wrapping, weight, or anti-aliasing. Verify font loading explicitly and capture at the real device pixel ratio.
- **Audio autoplay and unlock:** automated harnesses bypass user-gesture autoplay gates. Test real first-tap/first-click playback on a fresh page load so audio is not silent the first time a user triggers a dialogue or cue, and verify preload prevents falling back to harsh stand-in synthesis.
- **Safe areas and cutouts:** mobile full-screen views must account for camera cutouts, rounded corners, and system gesture bars — verify on a real viewport mask or device screenshot, not only a plain rectangle.
- **Concurrency and restart effects:** verify that live background music, looping effects, or animations cannot stack twice after modal toggles, route changes, or reconnects.

## Common mistakes

| Symptom | Real cause |
|---|---|
| "Zero console errors, looks great" — user sends a screenshot of a broken or ugly screen | Pipeline passed without anyone opening the rendered capture |
| Real UI looks noticeably rougher than the approved concept mockup | Stopped at the first working layout instead of comparing side-by-side and closing the gap |
| Voice or SFX ships harsh, clipped, doubled, or silent on first click | Audio was checked by file size, exit code, or headless run instead of listening to real playback from first interaction |
| Generated image drops a subject, mixes up legs/hands, or garbles text | Generator output was trusted as complete without auditing against an explicit constraint checklist |
| Same flaw repeats across four regenerations | Re-ran the same prompt instead of restructuring the reference or switching to deterministic compositing |
| Font, spacing, or antialiasing differs between agent screenshot and user device | Capture environment substituted fallback fonts, wrong DPR, or a different rendering engine |
| Mobile screen clips behind a camera hole or notch | Only tested on a plain rectangular desktop or unmasked emulator viewport |
| BGM plays twice simultaneously or clips at loop seam | Only tested a single isolated cue rather than live mount/remount/loop transitions |

## Red flags

- "The shader compiled and tests are green, so the visuals are good."
- "The audio file generated cleanly at the right duration, so it sounds fine."
- "I can't hear audio or see video, so I'll assume it matches the spec."
- "I regenerated the image, so the pose/text should be fixed now."
- Delivering a mockup-driven redesign without placing the real capture next to the mockup.
- Letting an image generator draw real UI text or screenshots instead of compositing them.
- Testing audio only after a second interaction, or only in a muted/unlocked headless harness.
- Checking mobile layout only at a rectangle without safe-area insets.
