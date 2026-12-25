---
name: fabric-mod-codegen
description: Fabric codegen for Minecraft 26.4.1: Java 25 registration, split client/common source sets, fabric.mod.json pins, Loom 1.20 (non-remap plugin), Gradle 9.9.4, deterministic sources, golden tests, vendored CC0 template as reference.
---

# fabric-mod-codegen

Fabric codegen for Minecraft 26.4.1: Java 25 registration, split client/common source sets, fabric.mod.json pins, Loom 1.20 (non-remap plugin), Gradle 9.9.4, deterministic sources, golden tests, vendored CC0 template as reference.

## Rules

- Read the relevant docs in `docs/` before acting (MASTER-PROMPT.md maps them).
- Fabric for Minecraft 26.4.1 primary; NeoForge only behind the parity gate.
- Fastest language per part: Rust core, TypeScript/Svelte UI only,
  Java only as generated mod output.
- Mutate project state only through typed commands on the Command Bus.
- Evidence over claims: tests, boot log, screenshots in PROGRESS.md.
- Small steps, brief thinking; stuck >20 min on one bug: skip, note, continue.
- No subagents, no secrets in repo, no Mojang assets, human Persian copy.

## Checklist

- [ ] Stage file + named docs re-read; pins in docs/08 verified current
- [ ] Commands declare requires/ensures/inverse with Persian labels
- [ ] Validation errors point at exact fields in human Persian
- [ ] Property/golden tests added or extended in the same commit
- [ ] Boot test run when export/data/worldgen touched; log evidence saved
- [ ] Screenshots committed for visual work; docs/02 checklist passed
- [ ] PROGRESS.md updated with commit + CI + evidence; CI green

## Traps

- Treating compile success as done without boot-test assertions.
- Guessing pinned-version APIs from memory of older Minecraft versions;
  verify against the vendored template and current Fabric docs.
- Letting advanced options crowd the beginner screen (three-choice rule).
- Any asset without provenance, any secret outside the OS keyring.
