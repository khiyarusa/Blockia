# Release Notes — Blockia 1.0.0

**Released**: 2026-12-30

## What's new
- Build Fabric mods for Minecraft 26.4.1 with a visual, Persian-first studio and an in-tool assistant that uses the same undoable Command Bus.
- Export a real jar, build it with Gradle and verify it on a real headless Fabric server without leaving the app.
- Publish prep for Modrinth/CurseForge with keyring-only tokens and explicit confirmation, share/template bundles, migration wizard, crash analyzer and client playtest preflight.

## Signing
- The Blockia desktop release package is **unsigned (`signed:false`)**. Verify SHA-256 and follow INSTALL.txt guidance; auto-update only notifies until signing exists.

## Hardening completed
- Weak-PC budgets verified (validation <100ms, codegen <2s, command <5ms, generated files <20MB, startup bundle <1.5MB gzip).
- Asset provenance audit clean; no Mojang assets distributed; secrets scan clean; no code signing claimed (`signed:false`).
- 1,000+ automated checks across 160+ visual scenarios, golden boot suite, onboarding timing test and beta feedback triage cycle.
