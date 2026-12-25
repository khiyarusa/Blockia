# UI/UX and design system

## Overview

The interface is the product for Amin's taste: spacious, tidy, lively,
animated, near-fullscreen canvas, narrow bars, human Persian, correct RTL,
real graphics. This document is the contract every visual stage is screenshot-
tested against. A screen that violates it is a bug, however functional.

## Layout law

- The 3D preview / canvas occupies **>=90% of the window area** in authoring
  screens. A narrow top bar (project name, save state, export, agent toggle)
  and a narrow right bar (object list / inspector tabs) frame it, VS Code-like.
  In RTL the inspector bar sits on the left if that reads better — decide once
  in stage 03 with screenshots, then lock it; do not flip per screen.
- No screen is a wall of fields. Forms are grouped into at most three visible
  groups; the rest lives behind «تنظیمات بیشتر».
- Minimum window 1024x640 must remain usable; layout adapts by collapsing the
  inspector into an overlay, never by shrinking the canvas below 70% or by
  squeezing text into vertical letter-under-letter columns.
- **Vertical letter-under-letter text is a release-blocking bug.** Any flex/
  grid container that can shrink below content width must wrap, truncate with
  ellipsis + tooltip, or scroll — screenshot tests at three widths prove it.

## Visual language

- Dark, rich, game-adjacent theme with one accent color per project (user can
  pick); surfaces have subtle depth (soft shadow, 1px borders), never flat
  grey mockup boxes.
- Real SVG icon set (drawn/licensed, recorded in docs/08); **emoji are never
  UI icons**. Pixel-art textures in previews are real generated/user textures
  with nearest-neighbor sampling — crisp pixels, no blur.
- Typography: a quality Persian font bundled with license recorded (e.g.
  Vazirmatn, OFL), Latin fallback for ids/code; numbers in UI use Persian
  digits where they are prose, Latin digits where they are technical values
  (versions, coordinates) — decide per component, consistently.
- Motion: 150-250 ms ease-out transitions, panel slide/fade, preview camera
  flights, button press feedback, skeleton shimmer only where loading is real.
  Respect `prefers-reduced-motion` and a weak-PC toggle that cuts animation.
- The preview scene is lit like a product shot: soft key light, rim light,
  ground shadow, gentle idle rotation that stops on interaction. A flat
  unlit cube on a grey void is a mockup and fails visual QA.

## Persian copy rules

- Write like a human friend explaining, not like a manual and not like AI.
  Short sentences. «این بلوک چقدر سخته؟» beats «میزان سختی بلوک را تعیین کنید».
- No AI-sounding filler («به‌صورت کاملاً آفلاین برای ویندوز…» style lines are
  banned). No English technical term without a one-line Persian explanation
  the first time it appears on a screen.
- Error messages say what happened, why, and the one next action — in Persian,
  with technical detail behind «جزئیات فنی».
- Registry ids, Java code, and file paths stay LTR inside RTL layout with
  proper bidi isolation; mixed-direction lines are screenshot-tested.
- English UI is a later stage (52); Persian is the reference language and is
  never a translation of English strings.

## Authoring methods per area (not block-only)

| Area | Primary method | Power ladder |
|---|---|---|
| Item / block / food / tool / armor | Form + live 3D preview + texture painter | Advanced form -> direct Java |
| Recipe | Visual crafting grid (drag items in) | Recipe types -> raw JSON view |
| Loot | Visual pool/entry cards with weights | Conditions -> raw JSON |
| Mob | Form + 3D model editor (boxes/UV) | Behavior sentence builder -> Java |
| Behavior | Sentence builder («وقتی بازیکن نزدیک شد، حمله کن») | Node graph view -> Java |
| Animation | Timeline with keyframes | Curve editor -> Java |
| Biome / structure | Form + map-ish preview | Feature list -> datapack JSON |
| GUI | Drag-and-drop slot canvas | Layout values -> Java |
| Sound | Waveform trim + preview play | OGG import -> Java |
| Anything | — | Direct Java editor (CodeMirror 6, lazy-loaded) |
Blocks (Scratch-like) are allowed only where they genuinely help (behavior
sentence builder is sentence-first, blocks optional), never as the only method.

## Creator corner and branding

A discreet «ساختهٔ امین» corner (bottom of the right/left bar or about panel),
small, elegant, not a banner. App name Blockia, banana-free professional mark:
a pixel-cube SVG logo drawn for the project (source in repo, license recorded).
Exported mods carry a generated `fabric.mod.json` credit line the user can
edit; Blockia never forces branding into the user's mod beyond a removable
default «Made with Blockia» description suffix.

## Accessibility and input

- Full keyboard path for core flows; visible focus rings; shortcuts listed in
  a «میانبرها» panel (Ctrl+Z/Y undo/redo, Ctrl+S save, Ctrl+E export,
  Ctrl+K command palette in Persian).
- Contrast >= 4.5:1 for body text; color is never the only signal (validation
  uses icon + text).
- Mouse-first but trackpad-friendly orbit/zoom; touch is not a v1 target.
- Screen-reader labels on icon buttons (Persian aria-labels); canvas preview
  has a text summary of the selected object.

## Visual QA gate

Every visual stage commits real screenshots (1280x800 and 1024x640, fa RTL)
to `screenshots/` and checks: canvas share >=90%, no vertical text, Persian
shaping correct (joined letters, ZWNJ preserved), real icons/textures, lit
preview, creator corner present, no AI-sounding copy, tidy spacing. The
vendored `frontend-design-anti-slop` and `ui-components` skills (MIT, see
docs/08) are loaded for visual stages. Stage 09 screenshots need Amin's
explicit approval; later visual regressions block the stage that caused them.
