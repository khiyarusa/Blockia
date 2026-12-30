# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-12-30

### Added
- Stable v1.0.0 milestone after full hardening audit: weak-PC budgets measured, asset provenance audit clean, security review complete, final screenshots at 1280x800 and 1024x640, unsigned release package with SHA-256 checksums and manifest `signed:false`.
- Public release notes `docs/V1-RELEASE-NOTES.md`, audit reports `docs/SECURITY-REVIEW.md` and `docs/ASSET-AUDIT.md`, beta program/rollback docs.

### Changed
- Workspace/frontend/Tauri version bumped to 1.0.0; release artifact renamed `blockia-1.0.0-linux-x64.tar.gz`.

## [0.1.0] - 2026-12-29

### Added
- Fabric mod builder for Minecraft 26.4.1 (Loader 0.20.1, Fabric API 0.170.1+26.4.1) with typed IR and one undoable Command Bus.
- Visual editors for items, blocks, recipes, models, textures, loot, tags, language, mobs, biomes, worldgen, enchantments, effects, particles, sounds, GUIs, machines, crops, fluids, commands, advancements, dimensions, config, redstone, professions, direct Java, import, standalone export and NeoForge parity gate.
- In-tool AI assistant with OS-keyring key storage, cost cap, instant stop, confirmation gates and compile-boot-fix loop.
- Version migration wizard, publish flow, sharing/templates, performance profiler/lint, accessibility and English UI, onboarding/tutorial/help, GameTest harness, crash analyzer, client playtest preflight.
- Real headless Fabric boot tests for every exported mod family in CI.
- Release packaging script producing unsigned Linux x64 artifact, SHA-256 checksums and manifest with signed:false.

### Security
- API keys and publish tokens live only in the OS keyring; logs, exports and problem reports redact secrets and personal paths.

[Unreleased]: https://github.com/khiyarusa/Blockia/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/khiyarusa/Blockia/releases/tag/v1.0.0
[0.1.0]: https://github.com/khiyarusa/Blockia/releases/tag/v0.1.0
