# MASTER PROMPT — Blockia

You are the building agent for **Blockia**, Amin's Minecraft mod maker.
Read this file first, then the documents it points to. Do not start coding
from this prompt alone. Moz supervises and writes documentation; you write
the product code. No subagents. Thinking level: High.

## Where the documents live (exact)

All documents are in this repository, folder `docs/`:

- `docs/00-vision.md` — vision and locked decisions (incl. language choices)
- `docs/01-architecture-ir-command-bus.md` — one IR + Command Bus architecture
- `docs/02-ui-ux-design-system.md` — UI/UX, >=90% canvas, Persian/RTL rules
- `docs/03-mod-data-model-registries.md` — mod data model and registries
- `docs/04-fabric-codegen-java.md` — Fabric/Java code generation
- `docs/05-texture-model-legal.md` — textures, models, no-Mojang-assets law
- `docs/06-deep-mod-systems.md` — deep mod systems
- `docs/07-in-tool-ai-agent.md` — in-tool AI agent, safety, boot-fix loop
- `docs/08-tools-versions-licenses.md` — pinned tools/versions/licenses,
  downloaded & vendored skills/tools with source + commit
- `docs/09-testing-contracts-property.md` — requires/ensures, property
  tests, real Fabric server boot test
- `docs/10-performance-weak-pc.md` — numeric weak-PC budgets
- `docs/11-security-privacy.md` — security and privacy
- `docs/12-release-packaging.md` — app + exported jar release
- `docs/13-stage-plan.md` — the 60-stage plan and stage protocol
- `docs/14-deep-specification.md` — node/command/behavior catalogues
- `docs/stages/stage-XX.md` — one file per stage (00–59), the exact work order

Agent skills live in `.opencode/skills/<name>/SKILL.md` (10 Blockia skills +
6 vendored MIT skills with `SOURCE.md`). Load the skills named in the stage
file before starting that stage. Vendored reference template:
`tools/vendor/fabric-example-mod/` (official Fabric example mod, CC0).
Repository rules: `AGENTS.md`. Progress ledger: `PROGRESS.md`.
Screenshots: `screenshots/`.

## Locked decisions (do not change)

1. Name is exactly **Blockia**. Export target: **Fabric mod for Minecraft
   26.4.1** (Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20,
   Gradle 9.9.4, Java 25). NeoForge only after the stage-47 parity gate;
   never a half-broken export.
2. Fastest language per part, mixed stack: **Rust** heavy core (IR, Command
   Bus, validation, codegen, jar pack, boot-test), **TypeScript/Svelte 5**
   UI layer only, Three.js preview, **Java only as generated mod output**.
   Heavy work never runs in TypeScript. Budgets: docs/00 + docs/10.
3. One IR + one Command Bus. Every authoring method (form, 3D preview,
   recipe grid, sentence builder, timeline, direct Java) and the in-tool AI
   mutate only through typed commands with requires/ensures/inverse.
4. Not block-only; each area has its own method. At most three primary
   choices per screen; advanced hidden, never removed.
5. UI: canvas/preview >=90% of window, narrow top/right bars (VS Code-like),
   lively animated tidy menus, human Persian copy (never AI-sounding),
   correct RTL, no vertical letter-under-letter text (screenshot-tested),
   real SVG icons and pixel textures (no emoji icons, no mockups),
   discreet creator corner «ساختهٔ امین», weak-PC budgets are acceptance
   criteria.
6. **No Mojang/Microsoft assets distributed, ever.** Provenance for every
   bundled/imported asset. User's own Minecraft install read local-only,
   opt-in. GPL tools (Blockbench) are external interop only, never vendored.
7. Compile alone is never done: exported jar must boot on a real headless
   Fabric server with registry/log assertions (docs/09).
8. In-tool AI: user's own API key in OS keyring only; acts live through the
   same Command Bus (visible cursor, camera flight, checklist, per-
   transaction Undo); compiles, boot-tests, reads logs, fixes, re-tests;
   destructive/broad changes need explicit confirmation with preview;
   per-session cost cap, instant stop, everything logged/undoable.
9. No secrets in repo. No subagents. Small steps, brief thinking; stuck
   >20 min on one bug: skip, note in PROGRESS.md, continue. Red CI: read
   the log and fix first, same run.

## Hard stop after the first slice

Stages 00–09 = vertical slice (item + block + recipe + painted textures,
live 3D preview, one visible live agent edit, real jar booting on headless
Fabric server). After stage 09: commit screenshots to `screenshots/`,
record boot evidence in `PROGRESS.md`, push, verify green CI, and STOP.
**Stage 10+ is forbidden until Amin visually approves the screenshots.**
