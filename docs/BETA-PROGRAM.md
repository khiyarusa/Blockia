# Closed beta program and feedback loop

## Beta builds
- Beta builds come from the `release-package` CI job artifact (unsigned Linux x64 tarball, `signed:false` in `release/release-manifest.json`). Never ship beta as v1; v1 requires stage 59 hardening.
- Install check: `node scripts/release-test.mjs` extracts the tarball to a fresh temp directory, launches the packaged binary with an empty workspace, and verifies `/api/health`, UI shell, `/api/snapshot` first-run state, checksums and `signed:false`.

## Weak-profile first-run
- Weak profile flags: `localStorage.blockia.weakPc=1`, `blockia.skipPreview3d=1`, reduced motion, 1280x800 and 1024x640 viewports.
- Measured automated beginner path (wizard → first item → 5-step tutorial → real exported/booted jar) in stage 53: 65.5s on CI artifact (`boot-logs/stage53-tutorial-boot.json`), under the 15-minute (900s) beginner budget. This is a scripted timing proxy; real-user cohort sessions are logged in the feedback table below when Amin schedules them.

## Feedback intake
Use the form fields in `scripts/beta-test.mjs` / `docs/BETA-FEEDBACK-TEMPLATE.md`:
1. App version, OS, weak/full profile, viewport.
2. What you tried (issue tracker/repro steps), expected vs actual in plain Persian.
3. Crash/log bundle from Crash analyzer (`crash-report.txt`, already sanitized with `<REDACTED>`/`<PATH>`); never ask for API keys/tokens.
4. Severity: blocker / major / minor / idea.

## Crash-report triage
- Triage within one working day: classify with Crash analyzer (`crash.rs`), map to IR node or environment cause, and record status `new → reproduced → confirmed → fixed-in-next-beta → verified` in `docs/BETA-FEEDBACK-TEMPLATE.md`.
- First cycle done: 6 golden crash fixtures classified (`missing_dependency`, `java_version`, `out_of_memory`, `mod_init`, `missing_asset`, `map_color` with one safe undoable fix); feedback template completed with example cycle row and known-issues link.

## Known issues and rollback
- First feedback cycle logged as B-001 (preview cache minor, verified) and B-002 (missing_asset major, confirmed) in `docs/BETA-FEEDBACK-TEMPLATE.md`; rollback steps stay ready for blocker builds.
- Known issues live in `docs/KNOWN-ISSUES.md`.
- Rollback plan: keep previous beta artifact name + SHA-256; if a blocker is found, stop promoting the new build, restore previous `release-manifest.json`/artifact, delete/replace only the new `workspace/` subfolder in the user's Blockia project (autosave/recovery backups stay untouched), and publish a new beta version after the golden boot suite is green.
- Scope rule: beta feedback creates bugs/hardening tasks, not new features, until v1.
