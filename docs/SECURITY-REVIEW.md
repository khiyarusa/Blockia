# v1.0.0 security review checklist

- [x] Secrets: no API keys/tokens/passwords in repo, docs, logs or release artifacts; in-tool agent key and publish tokens only in OS keyring (`keyring`/`secret-tool` backend; memory backend only in tests). Release/beta/playtest logs grep-checked.
- [x] Command Bus: every IR mutation is a typed `Command` with requires/ensures/inverse; agent and human share the same bus; destructive/broad agent actions require explicit confirmation preview; audit log recorded.
- [x] Agent safety: user API key never echoed; cost cap + instant stop; compile-boot-fix loop bounded iterations/spend; provider errors Persian; no subagents spawned at runtime.
- [x] Archive/import safety: zip analyzer caps size/entries/zipslip/absolute paths/NUL, never executes Java, blocks `assets/minecraft`/`data/minecraft`; standalone export provenance gate rejects Mojang/unknown license.
- [x] Crash/problem report redaction: `crash.rs` replaces `sk-…`/`ghp_…` tokens with `<REDACTED>` and absolute paths with `<PATH>`; no automatic upload without user action.
- [x] Publishing: upload requires explicit confirm checkbox, valid payload, ready jar and stored token; CurseForge direct upload refused honestly when project id missing; tokens never in serialized views.
- [x] Filesystem isolation: client playtest world lives under `/tmp` with mods copy and options; never touches user's real Minecraft saves; project backups/autosave separate.
- [x] Network: only user-triggered Fabric/NeoForge/Gradle artifact downloads in boot tests/temp cache, optional publish call with user token, optional AI provider URL with user key; offline help has zero network requests.
- [x] Electron/Tauri shell CSP in `src-tauri/tauri.conf.json` restricts script/style/img/font/connect to self/ipc/data-cmd.
- [x] Release honesty: `signed:false` in manifest/INSTALL/RELEASES; updater check-only until signed artifacts; SHA-256 sums alongside artifact.
- [x] Dependency licenses recorded in docs/08 (MIT/Apache/BSD/CC0/OFL only; GPL tools external-only; no vendored Blockbench).
- [x] No leftover TODO/hardcoded demo credentials in shipped Rust/TS release paths; CI docs job fails on secret regex and `assets/minecraft` directory.

Residual risks (documented in KNOWN-ISSUES): full graphics client launch is local-only; code signing certificates not available yet; NeoForge parity limited to 5 proven kinds behind gate.
