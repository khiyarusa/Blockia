# Performance budgets for weak PCs

## Overview

Blockia's users often have 4 GB RAM and integrated graphics. Budgets are
numeric acceptance criteria measured on a defined weak profile, not vibes.
Language choices (docs/00) exist to meet these numbers: Rust core, thin
TypeScript UI, GPU preview.

## Weak profile and budgets

Reference weak PC: 4 GB RAM, 2-core CPU, integrated GPU, HDD or slow SSD,
Windows 10/11 or Linux. Budgets:
| Metric | Budget |
|---|---|
| Installer size | < 40 MB |
| Installed size (without JDK/Gradle caches) | < 120 MB |
| Cold start to interactive | < 2.5 s |
| Idle RAM | < 250 MB |
| RAM with 500-object project + preview | < 600 MB |
| Single command apply | < 5 ms |
| Full validation, 500 objects | < 100 ms |
| Codegen, 500 objects | < 2 s |
| Jar pack, 20 MB | < 1 s |
| Preview frame rate, single model | 60 fps; 30 fps floor with adaptive quality |
| Texture stroke to preview update | < 16 ms |
| UI bundle | < 1.5 MB gzipped; CodeMirror lazy chunk excluded from startup |
Gradle/JDK/server boot test are subprocesses with their own memory caps and
clear Persian messaging («تست سرور کمی رم می‌خواد») — they must never freeze
the UI; all heavy work is off the UI thread with progress + cancel.

## Techniques locked in

Rust core with no GC; canonical JSON + SQLite index instead of loading
everything into JS; virtualized object lists; texture atlas/mipmaps in
preview with nearest filtering; preview quality scaler (pixel ratio, shadows,
idle rotation) driven by measured frame time; lazy-loaded heavy UI (Java
editor, timeline curves); image decode/encode in Rust; bounded job queue
(max 2 heavy jobs) so a weak CPU is not thrashed; animation budget with
reduced-motion and weak-PC toggles. No Electron, no bundled Chromium —
Tauri uses the OS webview.

## Exported mod performance

Generated code avoids per-tick allocations in hot paths, registers tick
handlers only when behavior needs them, and the validation engine warns on
known perf traps (huge loot tables, every-tick scans, oversized textures,
excessive random-tick blocks) in Persian with a fix suggestion. Stage 51
adds a mod perf lint + simple profiler report from boot-test timings.

## Measurement discipline

Stage 00 adds a `perf` script measuring startup/bundle/RAM on CI-class
hardware; visual stages record preview fps in PROGRESS.md; budget regressions
block the stage. Numbers in this doc change only with Amin's approval and a
recorded reason.


## Stage 51 measurement enforcement

`scripts/perf-test.mjs` runs the kitchen-sink fixture (`perf_project`, 502
objects) through the real Rust validation/codegen/Command Bus and fails CI
when any docs/10 budget is exceeded: validation < 100 ms, codegen < 2 s,
single command apply < 5 ms, generated data+assets < 20 MB, boot < 120 s.
Textures/audio/food/model/loot/feature perf traps emit Persian lint warnings
with fix instructions and safe undoable auto-fixes.
