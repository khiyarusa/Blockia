# Stage 08 — Recipe grid and Fabric codegen v1

## Skills to load first

- `.opencode/skills/fabric-mod-codegen/SKILL.md`
- `.opencode/skills/gradle-boot-test/SKILL.md`
- `.opencode/skills/java-junit/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named in the
master prompt that this stage touches. Vendored skills keep their
`SOURCE.md`/`LICENSE-MIT.txt`; follow them, do not edit vendored content.

## Focus

Visual 3x3 crafting grid (drag items), shaped/shapeless JSON, full codegen: Java registration, fabric.mod.json with pins, lang fa/en, Gradle project from vendored template shape, jar build subprocess with translated progress.

## Locked context

- Fabric for Minecraft 26.4.1 is the primary (only, until stage 47) export
  target: Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20, Gradle 9.9.4,
  Java 25 for generated mod code.
- Fastest language per part: Rust heavy core (IR, Command Bus, validation,
  codegen, jar pack, boot-test), TypeScript/Svelte 5 UI only, Three.js
  preview, Java only as generated output. Heavy work never in TypeScript.
- One IR + Command Bus: mutate only through typed commands with
  requires/ensures/inverse; undo/history/agent all share the bus.
- Canvas/preview >=90%, narrow top/right bars, lively animated menus,
  human Persian copy, correct RTL, no vertical letter-under-letter text,
  discreet creator corner «ساختهٔ امین», weak-PC budgets (docs/10),
  real SVG icons and pixel textures — never emoji icons, never mockups.
- No Mojang/Microsoft assets distributed, ever; provenance for every
  bundled/imported asset (docs/05). No secrets in repo; agent key in OS
  keyring only. No subagents.

## Deliverables (observable)

- Golden slice mod sources committed + deterministic
- ./gradlew build produces jar on CI
- Re-export diff summary before overwrite

## Work steps

1. Re-read the relevant docs sections; list the exact IR nodes/commands/
   codegen outputs this stage adds or changes (docs/14 catalogue names).
2. Implement in Rust core first (commands + validation + property tests),
   then codegen/data, then UI as a view over commands.
3. Wire validation messages in human Persian at the exact field.
4. Add/extend golden tests and, where export is touched, boot-test
   assertions (docs/09) in the same commit.
5. Visual work: real screenshots to `screenshots/` checked against the
   docs/02 checklist before calling the stage done.
6. Update docs/08 if any tool/version/license changed; update PROGRESS.md
   with evidence (commit, CI, tests, boot log, screenshots).

## Contracts (requires / ensures)

- requires: previous stage done with evidence in `PROGRESS.md` (and, for
  stage 10+, Amin's recorded visual approval after stage 09); skills above
  loaded; pins in docs/08 current.
- ensures: deliverables work end-to-end in the real app/export, not only in
  unit tests; IR referential integrity holds; new commands declare
  requires/ensures and have inverse/undo; budgets in docs/10 respected.
- invariant: validation runs before codegen; compile alone is never "done"
  where a boot test applies; Persian UI copy stays human; no Mojang assets.

## Tests

- Unit tests for new logic; property tests where docs/09 requires them
  (command inverse, serialization, codegen determinism, boundaries).
- Golden mods still codegen byte-identically (or diff reviewed + explained).
- Boot test on headless Fabric server when export/data/worldgen is touched;
  fresh-world seed when worldgen is touched.
- Visual stages: screenshots at 1280x800 and 1024x640, RTL Persian,
  canvas-share and no-vertical-text checks.

## Traps and probable bugs

- Loom -remap plugin id (wrong for 26.x)
- Timestamps in generated sources breaking determinism
- Overwriting user files on re-export
- Claiming done from the agent's own say-so instead of evidence.
- Letting TypeScript grow a second data model or heavy logic.
- English technical terms leaking into beginner UI without explanation.

## Done criteria

Pushed commit + green CI + `PROGRESS.md` entry with evidence (commit hash,
CI result, test/boot/screenshot evidence). Then move to the next stage —
except after stage 09, where the hard stop applies.
