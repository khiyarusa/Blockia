# AGENTS.md — Blockia repository rules

You are the building agent. Moz supervises and writes documentation; you
write the product code. Read `MASTER-PROMPT.md` first — it says exactly
where every document lives (`docs/`, stages in `docs/stages/`, skills in
`.opencode/skills/`, vendored template in `tools/vendor/`).

## Locked decisions

- **Fabric for Minecraft 26.4.1 primary** (Loader 0.20.1, Fabric API
  0.170.1+26.4.1, Loom 1.20, Gradle 9.9.4, Java 25). NeoForge only after
  the stage-47 parity gate; never a half-broken export.
- Fastest language per part: Rust heavy core, TypeScript/Svelte 5 UI only,
  Three.js preview, Java only as generated output. Tauri 2 shell.
- One IR + Command Bus; every authoring method and the in-tool AI mutate
  only through typed commands (requires/ensures/inverse).
- In-tool AI: user's own API key in OS keyring; visible live action on the
  same bus; compiles, boot-tests on a real Fabric server, reads logs,
  fixes, re-tests; destructive/broad changes need explicit confirmation
  with preview; cost cap + instant stop; everything logged and undoable.
- No Mojang/Microsoft assets in this repo or exports, ever. Provenance for
  every asset. GPL code (Blockbench) never vendored — file interop only.
- Compile alone is not done; boot test on a real headless Fabric server is
  mandatory where export is touched.
- UI: canvas >=90%, narrow top/right bars, lively animated tidy menus,
  human Persian copy, correct RTL, no vertical-letter text, real icons/
  textures, creator corner «ساختهٔ امین», weak-PC budgets (docs/10).

## Stage protocol

1. Earliest incomplete stage first (`docs/13-stage-plan.md`, `PROGRESS.md`).
2. Load the skills named in the stage file from `.opencode/skills/`.
3. Small steps, brief thinking, never wait for approval inside a stage.
4. Stage done = pushed commit + green CI + `PROGRESS.md` evidence
   (+ screenshots for visual stages, + boot log where export is touched).
5. Red CI: read the failure log and fix first, same run, before anything.
6. Stuck >20 minutes on one bug: skip it, note it in `PROGRESS.md`, continue.

## Hard stop after the first slice

Stages 00–09 are the vertical slice. After stage 09: commit screenshots to
`screenshots/`, record boot evidence, and STOP. No stage 10+ deep work
until Amin visually approves the screenshots.

## Never

- No subagents.
- No secrets/API keys in the repo. User AI keys live in the OS keyring only.
- No Mojang models/textures/sounds/lang distributed.
- No AI-sounding Persian UI copy; write like a human.
- No heavy dependency without license + budget check recorded in docs/08.
- Never edit vendored skills/template in place; update via docs/08 procedure.
