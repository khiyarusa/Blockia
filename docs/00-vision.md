# Vision and locked decisions

## Overview

Blockia is a desktop tool that lets a person with no programming knowledge build a
real, installable Minecraft Java mod — items, blocks, food, tools, armor, recipes,
loot, mobs with behavior, biomes, structures, enchantments, effects, GUIs, sounds —
and export a genuine Fabric `.jar` that loads in the game and on a server. It is
not a toy, not a datapack-only wrapper, and not a block-only builder. Each area
uses the authoring method that fits it best: forms with live 3D preview for
items/blocks/mobs, a visual crafting grid for recipes, a sentence builder for
behavior, a timeline for animation, and direct Java for people who want code.

The product test is the same as BotForge: a hard specialist craft (Fabric modding:
registries, data generation, models, blockstates, loot tables, worldgen, mixins,
Gradle/Loom) made childishly simple without losing power. A beginner's brain must
not hang. At most three primary choices on any screen; everything advanced is
hidden behind one clearly labelled door, never deleted.

## Locked decisions (change only with Amin's explicit word)

| # | Decision | Why |
|---|---|---|
| 1 | Name is exactly **Blockia**, no suffix | Owner directive |
| 2 | Primary export target: **Fabric mod for Minecraft Java 26.4.1** (pinned), plus the datapack/resourcepack content embedded in the jar | Fabric is ready for 26.4.1 first (Loader 0.20.1, Fabric API 0.170.1+26.4.1); fastest, lightest loader; huge mod ecosystem |
| 3 | NeoForge export is a later stage behind an abstraction layer; never a half-broken export | Two half targets are worse than one perfect target; parity gate in stage 47 |
| 4 | Fastest suitable language per part, mixed stack allowed: **Rust** heavy core, **TypeScript/Svelte 5** UI layer only, **Java 25** only as generated mod output | Owner directive: fastest language like Rust; combination is fine; each part in its best/fastest language (see language table below) |
| 5 | Desktop app: **Tauri 2** shell, Rust core, Svelte 5 + TypeScript, Three.js WebGL2 preview | Small installer, low RAM, Rust speed, web UI liveliness without Electron weight |
| 6 | One **IR + Command Bus** from day one; every authoring method and the in-tool AI mutate only through typed commands | Undo/redo/history, AI visible action, validation, and codegen all share one truth (docs/01) |
| 7 | 3D preview / canvas is **>=90% of the window**, narrow top and right bars, VS Code-like | Owner UI taste; never a small canvas in a sea of panels |
| 8 | Persian-first human copy, correct RTL, no vertical letter-under-letter text, screenshot-tested | Owner taste; AI-sounding copy is a defect |
| 9 | Discreet creator corner: «ساختهٔ امین» | Owner taste, in every app |
| 10 | **No Mojang/Microsoft assets distributed, ever.** Textures/models are made by the tool, drawn by the user, or free-licensed with recorded source+license. Reading the user's own Minecraft install/jar happens only on the user's machine | Legal safety (docs/05) |
| 11 | Compile alone is never "done": exported jar must **boot on a real headless Fabric server** and pass registry/log checks | Owner verification rule (docs/09) |
| 12 | In-tool AI agent: user's own API key in OS keyring, acts live through the same Command Bus with visible cursor, compiles, boot-tests, reads logs, fixes, re-tests; destructive/broad changes need explicit confirmation with preview; per-session cost cap; instant stop; everything logged and undoable | Owner directive (docs/07) |
| 13 | Weak-PC first: numeric performance budgets (docs/10) are acceptance criteria, not aspirations | Owner taste |
| 14 | Real graphics: real SVG icons, real pixel textures, lit 3D preview. No emoji as icons, no raw-shape mockups | Owner taste; a mockup-looking build is a failed build |
| 15 | First slice = stages 00-09, then a **hard stop** for Amin's visual approval of screenshots before stage 10 | Owner process |

## Language choices, locked with reasons and budgets

Owner directive (2026-12-25): use the fastest suitable language, like Rust;
a mixed stack is fine; each part in its own best/fastest language.

| Part | Language | Why this is the fastest right choice | Budget it must meet |
|---|---|---|---|
| IR, Command Bus, validation, undo/history | Rust | Zero-cost abstractions, no GC pauses while dragging sliders; one static core binary | Any single command < 5 ms on a 10k-node project; validation of full project < 100 ms |
| Java/datapack/resourcepack code generation | Rust | String building over large IRs is CPU-bound; Rust keeps export snappy | Full codegen of a 500-object mod < 2 s |
| Jar packing, hashing, zip, image encode (PNG), texture atlas work | Rust (`zip`, `image`, `png` crates) | Native speed, no JVM warmup in the tool itself | Pack a 20 MB jar < 1 s |
| Project storage, canonical JSON, SQLite index | Rust (`serde_json`, `rusqlite`) | Deterministic serialization = stable diffs and golden tests | Save/load 10k-node project < 300 ms |
| Boot-test orchestration, log parsing, crash analysis | Rust | Process control + fast log scanning | Parse 5 MB server log < 200 ms |
| UI shell, forms, sentence builder, timeline | TypeScript + Svelte 5 | Fastest to build a lively UI; compiled, small, no virtual-DOM tax; UI is not the hot path | UI bundle < 1.5 MB gz; input-to-paint < 16 ms for form edits |
| 3D preview | TypeScript + Three.js WebGL2 | GPU does the work; TS only feeds buffers | 60 fps preview on integrated graphics for a single model; adaptive quality (docs/10) |
| Generated mod code | Java 25 (Fabric target) | The game and Fabric are Java; output must be indistinguishable from hand-written professional mod code | Generated code compiles warning-clean with `-Xlint:all` except documented suppressions |
| Optional generated Kotlin | Not in v1 | Extra toolchain weight for zero user benefit in v1; revisit only if users ask | — |
| Build of exported mod | Gradle 9.9.4 + Fabric Loom 1.20 (Java 25) | Official Fabric toolchain; vendored reference template in `tools/vendor/fabric-example-mod` | Cold build of slice mod < 5 min on CI; warm < 60 s |

Rules that follow: heavy work never runs in TypeScript (it calls Rust through
Tauri commands); Rust never renders UI; generated Java never contains Blockia
runtime dependencies beyond Fabric API. If a future feature needs a new
language, it must beat the incumbent on measured speed or capability and be
recorded here first.

## Who it is for, and the three-choice rule

Primary user: a Persian-speaking Minecraft player (often young, often on a weak
PC) who has an idea — "a sword that shoots fire", "my own ore", "a boss mob" —
and zero Java. Secondary user: a datapack/resourcepack maker who wants real mod
power without Gradle pain. Tertiary: a Java modder who wants speed (forms for
the boring 80%, direct Java escape hatch for the rest).

Every screen obeys: at most **three primary choices** visible; sensible defaults
pre-filled so "next, next, done" produces something good; advanced options
behind one expander labelled in plain Persian («تنظیمات بیشتر»); every technical
term either avoided or explained in one human sentence at the point of use.
Power is never removed, only layered: form -> sentence builder -> timeline ->
direct Java is one continuous ladder on the same IR.

## What the first slice proves (stages 00-09)

One small, complete, beautiful mod made end-to-end inside Blockia: a custom item,
a custom block, a crafting recipe for it, hand-painted pixel textures, live 3D
preview of both, the in-tool AI performing one visible live edit through the
Command Bus, and a real exported `.jar` that boots on a headless Fabric server
with the item/block/recipe present in registries and logs. Screenshots of every
screen are committed and Amin approves visually before any deep stage starts.
If the slice looks like a mockup, it has failed regardless of test results.

## Non-goals (locked)

- No Bedrock/add-on export in v1 (different universe; would dilute quality).
- No distributing, bundling, or downloading Mojang textures/models/sounds/lang.
- No "AI-only" creation: the tool must be fully usable with no API key.
- No cloud account requirement; projects are local files the user owns.
- No plugin marketplace for Blockia itself before v1 hardening (stage 50 is
  templates, not arbitrary code plugins).
- No half-broken NeoForge/Forge export: unsupported means clearly unsupported.

## Success criteria for v1

1. A beginner creates and installs a working mod with item+block+recipe+mob in
   under 15 minutes without reading documentation.
2. Exported jars boot clean on the pinned Fabric server and client; zero
   registry errors in the boot-test log.
3. The app runs acceptably on 4 GB RAM / integrated graphics (docs/10 budgets).
4. Every screen passes the visual checklist (docs/02): canvas >=90%, lively,
   tidy, human Persian, correct RTL, real icons/textures, creator corner.
5. The in-tool agent can take a plain-Persian request, build it live, compile,
   boot-test, fix its own errors, and leave an undoable transaction log.
