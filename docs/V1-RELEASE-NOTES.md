# Blockia v1.0.0 — release notes

**Date**: 2026-12-30
**Tag**: `v1.0.0` (tag points to the green-CI commit)
**License**: MIT
**Signing**: unsigned release (`signed:false`) — verify SHA-256 in `SHA256SUMS`/`release-manifest.json`; see INSTALL.txt.

## Highlights
- Complete Fabric mod studio for Minecraft 26.4.1 (Loader 0.20.1, Fabric API 0.170.1+26.4.1, Loom 1.20.2, Gradle 9.9.4, Java 25) with one typed Command Bus, undo/redo, shared agent, validation in human Persian.
- Every exported mod family covered by real headless Fabric boot tests in CI; NeoForge parity gate for 5 proven kinds.
- Publish/share/templates/migration/perf-lint/a11y/English UI/onboarding/tutorial/help/GameTest/crash analyzer/client playtest preflight.
- Release artifact `blockia-1.0.0-linux-x64.tar.gz` built in CI with checksums + `release-manifest.json` `signed:false`, fresh-install test and weak-profile beta timing gate.

## Known issues
See `docs/KNOWN-ISSUES.md` (graphics client local-only, unsigned build warnings, NeoForge partial parity).

## Verification
`PROGRESS.md` rows 00–59 record commit, green CI run, tests, boot logs, screenshots; `CHANGELOG.md` and `RELEASES.md` follow Keep a Changelog + SemVer.
