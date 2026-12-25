# Release and packaging (app + exported jar)

## Overview

Two releases matter: Blockia itself, and the user's mod jar. Both must be
boring, verifiable, and honest about signing and versions.

## Exported mod jar

`./gradlew build` output jar + optional sources jar; file name
`<modid>-<version>+mc<MC>-fabric.jar`; manifest and `fabric.mod.json` carry
exact pins; SHA-256 shown in-tool and written beside the jar; export folder
also gets README, LICENSE, credits/provenance summary, and the generated
project (so the user owns real source, not a black box). Datapack/resourcepack
standalone export (stage 45) for data-only subsets, clearly labelled with
what will not work without the mod.

## Blockia app packaging

Tauri bundlers: Windows NSIS/MSI, Linux AppImage + deb, macOS dmg (stage 57
decides signing/notarization with Amin; unsigned builds are labelled as such
with install guidance in Persian). Auto-update via Tauri updater with signed
artifacts once signing exists; until then, update check only notifies.
Versioning: SemVer; changelog maintained with the vendored
`changelog-maintenance` skill; every release runs golden-mod boot tests.

## Publishing user mods

Modrinth/CurseForge publish flow (stage 49): metadata from project, version
file upload only after explicit confirmation with preview, tokens in keyring,
never auto-publish from agent without the same confirmation gate. Store
descriptions generated from the bilingual description editor; screenshots
from the preview renderer (user's own mod, legal).

## Supportability

In-tool «گزارش مشکل» bundles: app version, pins, validation report, last boot
log tail, project stats (no keys, no personal paths beyond basenames) with a
preview before saving/sharing. Crash analyzer (stage 55) translates common
Fabric/Minecraft crash causes into Persian with fix buttons where safe.
