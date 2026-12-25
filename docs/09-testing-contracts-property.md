# Testing: contracts, property tests, real boot test

## Overview

Verification is layered and evidence-based. A stage is done with a pushed
commit, green CI, and PROGRESS.md evidence — never the agent's claim.
Compiling is the weakest layer; booting a real Fabric server with the
exported jar and asserting registries is the layer that counts.

## Contracts (requires/ensures)

Every Command Bus command and every codegen function declares requires/
ensures (Rattle-style). Examples: `CreateItem` requires unique id + valid
namespace, ensures registry entry + lang keys + model reference exist;
`ExportJar` requires validation report clean (or explicit user override with
warnings listed), ensures jar contains metadata + every referenced asset;
`BootTest` requires jar + pinned server artifacts, ensures log assertions
evaluated and reported. Contract violations are bugs with Persian user
messages and structured developer detail, never panics in release builds.

## Property-based tests (proptest, Rust)

Mandatory properties: command apply+inverse = identity on IR; transaction
rollback restores exact prior canonical JSON; IR serialize->parse->serialize
is stable; rename-id rewrites all references or refuses; codegen determinism
(same IR -> identical bytes); texture paint/undo round-trip; recipe grid ->
JSON -> grid round-trip; validation never panics on arbitrary IR (fuzz-ish
generators for node fields); migration old->new preserves node count and ids.
Generators live beside the IR crate and grow with every node kind.

## Golden tests

Golden mods: (1) slice mod (item+block+recipe), (2) kitchen-sink mod touching
every node kind, (3) Persian-names mod (RTL/transliteration/lang). Golden
generated sources are committed; any diff must be reviewed in the PR/commit
message. Golden screenshots for visual stages (docs/02 checklist).

## Real boot test (the gate)

Headless Fabric server for the pinned version, fresh temp world, exported jar
+ Fabric API in `mods/`, EULA accepted in the temp dir only. Assertions from
log + a tiny generated test harness mod/command where needed: server reaches
"Done", mod id present in loaded-mod list, every registry id from the IR
resolves, recipes/loot/worldgen data loaded without errors, no mixin apply
failures, clean shutdown. Client boot test (stage 56) additionally launches
the client headless/xvfb on CI where feasible and asserts asset loading
(models/textures/lang) without missing-model errors. Timeouts are hard;
logs are archived as CI artifacts and shown in-tool translated.
CI reality: downloading Minecraft server artifacts in CI follows Mojang/
Fabric distribution terms (official endpoints, no redistribution in repo);
if a CI environment cannot, the boot test runs on the dev server and its log
is committed as evidence — the gate never silently skips.

## Frontend and visual tests

TypeScript typecheck, Svelte check, unit tests for sentence-builder parsing
and form logic, Playwright-style screenshot tests for layout law (canvas
share, RTL, no vertical text at 3 widths) once the shell exists (stage 03+).
Vendored skills `frontend-engineering` and `java-junit` guide test design.

## CI shape

Now (docs stage): structure/docs/link checks, stage-file completeness,
vendored-asset provenance check, secret scan. From stage 00: Rust fmt/clippy/
test, frontend check/build + bundle budget. From stage 08: Gradle build of
golden mods. From stage 09: boot test job. Red CI = read log, fix first,
same run. CI must stay green on `main`; a red main blocks new stage work.
