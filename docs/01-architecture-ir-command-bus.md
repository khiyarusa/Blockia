# Architecture: one IR + Command Bus

## Overview

Blockia is built around a single intermediate representation (IR) of the mod
being authored, owned by the Rust core, and a single Command Bus through which
every mutation flows. Forms, the 3D preview, the recipe grid, the sentence
builder, the timeline, direct-Java edits, templates, imports, and the in-tool AI
agent are all *views and command sources* over the same IR. There is no second
data model hiding in the frontend; TypeScript holds view state only.

## Layers

```
+---------------------------------------------------------------+
| Svelte 5 UI (TypeScript)  forms / grids / sentence / timeline |
| Three.js preview (WebGL2) item/block/mob, orbit, lighting     |
+---------------------------^-----------------------------------+
                            | Tauri commands (typed, versioned)
+---------------------------v-----------------------------------+
| Rust core                                                     |
|  IR store | Command Bus | validation | undo/history           |
|  codegen (Java + data + assets) | jar pack | texture engine   |
|  boot-test runner | log/crash parser | AI tool gateway        |
|  project IO (canonical JSON + SQLite index) | keyring         |
+---------------------------^-----------------------------------+
                            | subprocess (bounded, logged)
| Gradle 9.9.4 + Loom 1.20 + JDK 25 -> Fabric jar               |
| Headless Fabric server (boot test) / optional client launch   |
+---------------------------------------------------------------+
```
Frontend never writes project files directly. Rust never trusts frontend input:
every command is re-validated in Rust (requires/ensures, docs/09).

## The IR

- `ModProject`: metadata (mod id, name, version, authors, license, icon),
  target (loader, Minecraft version pin), and collections of nodes.
- Node kinds (docs/14 catalogue): Item, Block, FoodProfile, ToolProfile,
  ArmorSet, Recipe, LootTable, Mob, BehaviorGraph, Biome, Structure, Feature,
  Enchantment, Effect, GuiScreen, Sound, Particle, Command, Advancement,
  Dimension, Fluid, Crop, Machine (block entity), TagSet, LangEntry, Texture,
  Model, Animation, DirectJavaFile, ConfigKey.
- Every node has a stable UUID, a registry name (`namespace:path`, validated),
  and typed fields with units and ranges — never free-form JSON blobs, except
  the explicitly-marked `DirectJavaFile` and `RawJson` escape hatches which are
  validated as far as possible and clearly labelled advanced.
- References between nodes are by UUID internally and resolve to registry ids
  at codegen; renaming a registry id updates every reference or fails loudly.
- IR serialization is canonical JSON (sorted keys, stable float formatting) so
  diffs, golden tests, and git storage of projects are clean.
- Schema versioning: `ir_version` integer; migrations are Rust functions with
  property tests (old -> new -> validate), never silent best-effort parsing.

## The Command Bus

Every mutation is a typed command, e.g. `CreateItem`, `SetBlockHardness`,
`PaintTexturePixels`, `AddRecipeIngredient`, `AttachBehavior`, `RenameRegistryId`.
Each command declares:
- **requires**: preconditions checked in Rust before applying (node exists,
  value in range, id unique, reference resolvable).
- **ensures**: postconditions asserted after applying (referential integrity,
  no orphan references, derived data recomputed).
- **inverse**: how to undo exactly (stored patch, not a full snapshot, except
  for bulk commands where a bounded snapshot is documented).
- **label**: human Persian label for history («سختی بلوک عوض شد») and an English
  technical label for logs.
- **actor**: `user`, `agent`, `template`, `import`, `migration` — history and
  the agent audit log show who did what.
- **transaction id**: multi-command operations (agent plans, template apply,
  paste, import) group into one undoable transaction with all-or-nothing apply.

Commands are the *only* write path. A frontend bug or a rogue agent tool call
cannot corrupt the IR because Rust re-checks every requires clause. Command
application is synchronous and fast (<5 ms budget); heavy derived work
(validation sweep, codegen preview) is scheduled as bounded background jobs
with progress and cancellation.

## Undo, redo, history

- Undo/redo stacks live in Rust; the UI renders the history panel from command
  labels with actor icons (real SVG, not emoji).
- Agent transactions appear as one history entry with an expandable checklist
  of sub-commands; undoing it reverts the whole agent action atomically.
- History is persisted with the project (bounded: last 500 transactions) so a
  crash does not lose the ability to step back.
- Redo is cleared on any new command after undo — standard, but the cleared
  branch is kept in the audit log for agent accountability.

## Derived data and invalidation

Derived artifacts — validation report, 3D preview meshes, generated Java/data
preview, jar contents list — are pure functions of the IR with explicit
dependency tracking per node kind. Editing a texture invalidates its preview
and jar entry, not the whole project. Stale derived data is marked stale in
the UI («در حال به‌روزرسانی…») rather than shown as current. Codegen is
deterministic: same IR + same pins = byte-identical generated sources
(timestamps excluded), enforced by golden tests.

## Tauri command surface

- Typed request/response structs shared via generated TypeScript types from Rust
  (`ts-rs` or equivalent, pinned in docs/08); no hand-duplicated interfaces.
- Long operations return a job id; progress/cancel/result arrive as events.
- File dialogs, keyring, process spawning, and network (agent API, update
  check) exist only in Rust behind allow-listed commands (docs/11).
- The webview has no direct filesystem or shell access; CSP is locked down.

## Failure modes designed for

- Crash mid-save: write to temp file + fsync + atomic rename; previous version
  kept as `.bak`; on open, integrity check with a human Persian recovery dialog.
- Corrupt/hand-edited project JSON: schema validation reports the exact node
  and field; tool opens in read-only repair mode instead of crashing.
- Gradle/server subprocess hangs: hard timeouts, process-tree kill, log tail
  preserved for the crash analyzer (stage 55).
- Agent proposes an invalid command: rejected by requires, error returned to
  the agent in structured form so it can self-correct; user sees a calm note,
  not a stack trace.
