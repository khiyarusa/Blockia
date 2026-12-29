# Rollback plan

1. Identify the failing beta version and stop promoting its artifact link.
2. Keep the previous tarball + SHA-256 + `release-manifest.json`; re-publish those as current beta.
3. For a user's project: restore `migration-backup.json` or the project `.bak`/autosave via project IO recovery; never delete user source files automatically.
4. For app updates: updater is check-only-notify until signed artifacts exist; there is no silent rollback/self-update.
5. Re-run `scripts/release-test.mjs`, golden boot tests and `scripts/beta-test.mjs` before promoting a replacement.
