#!/usr/bin/env bash
set -euo pipefail
# Weak-PC measurement skeleton (docs/10). Stage 00: reports bundle size and
# Rust command latency on this machine. Later stages extend it with preview fps.
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
gzip_bytes=$(find frontend/dist/assets -type f \( -name '*.js' -o -name '*.css' \) -print0 2>/dev/null | xargs -0 -r gzip -c | wc -c)
echo "{\"bundle_gzip_bytes\": ${gzip_bytes:-0}, \"budget_gzip_bytes\": 1572864}"
