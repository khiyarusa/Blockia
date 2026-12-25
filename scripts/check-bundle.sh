#!/usr/bin/env bash
set -euo pipefail
# Docs/10 budget: startup JS+CSS bundle < 1.5 MB gzipped.
DIST="${1:-frontend/dist}"
total=$(find "$DIST/assets" -maxdepth 1 -type f \( -name '*.js' -o -name '*.css' \) -print0 \
  | xargs -0 -r gzip -c | wc -c)
echo "bundle gzip bytes: $total (budget 1572864)"
test "$total" -lt 1572864
