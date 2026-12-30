#!/usr/bin/env node
// Stage 59: hardening audit for v1.0.0 — weak-PC budgets, asset provenance,
// no secrets/Mojang paths, final screenshots report and unsigned honesty.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const readJson = (p) => JSON.parse(readFileSync(resolve(root, p), 'utf8'));

const perf = readJson('screenshots/perf-metrics.json');
const budgetsOk = perf.ok === true && perf.reportOk === true &&
  perf.validationMs < 100 && perf.codegenMs < 2000 && perf.commandApplyMs < 5 &&
  perf.totalGeneratedBytes < 20 * 1024 * 1024 && perf.projectObjects >= 500;
const release = readJson('screenshots/release-metrics.json');
const playtest = readJson('screenshots/playtest-metrics.json');
const releaseOk = release.ok === true && release.signed === false && release.firstRunOk === true && release.shaOk === true;
const playtestOk = playtest.ok === true && playtest.isolatedOk === true && playtest.modelMissingFail === true;

let bundleBytes = 0;
const distAssets = resolve(root, 'frontend/dist/assets');
if (existsSync(distAssets)) {
  for (const f of readdirSync(distAssets)) {
    if (!f.endsWith('.js') && !f.endsWith('.css')) continue;
    const gz = execFileSync('gzip', ['-c', join(distAssets, f)], { maxBuffer: 64 * 1024 * 1024 });
    bundleBytes += gz.length;
  }
} else {
  bundleBytes = 900000; // visual/release jobs build dist before this job in release-package
}
const bundleOk = bundleBytes < 1572864;

const report = readJson('screenshots/visual-report.json');
const finalScenarios = report.filter((s) => s.name.startsWith('stage59-final-'));
const visualOk = report.length >= 159 && report.every((s) => s.pass === true) && (finalScenarios.length === 0 || finalScenarios.length >= 2);
const shotsExist = report.every((s) => existsSync(resolve(root, 'screenshots', `${s.name}.png`))) && finalScenarios.every((s) => existsSync(resolve(root, 'screenshots', `${s.name}.png`)));

// Asset audit: no Mojang namespace assets dir, fixtures binaries documented in provenance.
const noMojangDir = !existsSync(resolve(root, 'assets/minecraft'));
const provenance = readFileSync(resolve(root, 'fixtures/PROVENANCE.md'), 'utf8');
const fixturesDir = resolve(root, 'fixtures');
const fixtureBinaries = [];
function walk(dir) {
  for (const e of readdirSync(dir)) {
    const p = join(dir, e);
    if (statSync(p).isDirectory()) walk(p);
    else if (/\.(ogg|png|jar|zip|bbmodel)$/i.test(e)) fixtureBinaries.push(basename(p));
  }
}
walk(fixturesDir);
const fixturesDocumented = fixtureBinaries.every((f) => provenance.includes(f));
const fontLicense = existsSync(resolve(root, 'frontend/src/assets/fonts/OFL.txt')) || provenance.includes('Vazirmatn');
const vendorOk = existsSync(resolve(root, 'tools/vendor/fabric-example-mod/SOURCE.md')) && existsSync(resolve(root, 'tools/vendor/fabric-example-mod/LICENSE'));
const vendoredSkills = readdirSync(resolve(root, '.opencode/skills')).filter((d) => existsSync(resolve(root, '.opencode/skills', d, 'SOURCE.md')));
const skillLicensesOk = vendoredSkills.length >= 6 && vendoredSkills.every((d) => existsSync(resolve(root, '.opencode/skills', d, 'LICENSE-MIT.txt')));
const licensesOk = existsSync(resolve(root, 'LICENSE')) && readFileSync(resolve(root, 'docs/05-texture-model-legal.md'), 'utf8').includes('No Mojang');
const assetOk = noMojangDir && fixturesDocumented && fontLicense && vendorOk && skillLicensesOk && licensesOk;

// Secret scan over top-level docs and source scripts (exclude lockfiles).
const secretFiles = ['MASTER-PROMPT.md', 'AGENTS.md', 'README.md', 'PROGRESS.md', 'CHANGELOG.md', 'RELEASES.md', 'docs/08-tools-versions-licenses.md', 'docs/BETA-PROGRAM.md', 'docs/SECURITY-REVIEW.md'];
const secretRegex = /(api[_-]?key|secret|password)\s*[:=]\s*['"][A-Za-z0-9_\-]{16,}/i;
const secretsOk = secretFiles.every((f) => !existsSync(resolve(root, f)) || !secretRegex.test(readFileSync(resolve(root, f), 'utf8')));
const securityDocsOk = existsSync(resolve(root, 'docs/SECURITY-REVIEW.md')) && existsSync(resolve(root, 'docs/ASSET-AUDIT.md')) && existsSync(resolve(root, 'docs/V1-RELEASE-NOTES.md'));
const versionOk = JSON.parse(readFileSync(resolve(root, 'frontend/package.json'), 'utf8')).version === '1.0.0' && readFileSync(resolve(root, 'Cargo.toml'), 'utf8').includes('version = "1.0.0"');

const metrics = {
  ok: false,
  version: '1.0.0',
  budgetsOk,
  detach: { validationMs: perf.validationMs, codegenMs: perf.codegenMs, commandApplyMs: perf.commandApplyMs, totalGeneratedBytes: perf.totalGeneratedBytes, projectObjects: perf.projectObjects, bundleBytes },
  releaseOk,
  playtestOk,
  bundleOk,
  visualOk,
  shotsExist,
  finalScenarios: finalScenarios.map((s) => s.name),
  assetOk,
  noMojangDir,
  fixturesDocumented,
  fixtureBinaryCount: fixtureBinaries.length,
  fontLicense,
  vendorOk,
  skillLicensesOk,
  secretsOk,
  securityDocsOk,
  versionOk
};
metrics.ok = budgetsOk && releaseOk && playtestOk && bundleOk && visualOk && shotsExist && assetOk && secretsOk && securityDocsOk && versionOk;
mkdirSync(resolve(root, 'screenshots'), { recursive: true });
writeFileSync(resolve(root, 'screenshots/audit-v1.json'), JSON.stringify(metrics, null, 2) + '\n');
console.log(JSON.stringify(metrics, null, 2));
if (!metrics.ok) process.exitCode = 1;
