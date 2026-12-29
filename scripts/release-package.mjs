#!/usr/bin/env node
// Stage 57: package Blockia app (devserver binary + built frontend) into an
// unsigned Linux x64 release tarball with SHA-256 checksums and manifest
// honestly marked signed:false. No secrets or user data are included.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, copyFileSync, readFileSync, rmSync, writeFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const version = (process.env.BLOCKIA_RELEASE_VERSION || JSON.parse(readFileSync(resolve(root, 'frontend/package.json'), 'utf8')).version).trim();
const target = 'linux-x64';
const releaseDir = resolve(root, 'release');
const stageDir = resolve(root, 'release/.stage');
const name = `blockia-${version}-${target}`;
const tarball = resolve(releaseDir, `${name}.tar.gz`);

function sha256(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}
function walk(dir, base = dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    if (statSync(p).isDirectory()) out.push(...walk(p, base));
    else out.push(relative(base, p));
  }
  return out.sort();
}

const binary = resolve(root, 'target/release/blockia-devserver');
const dist = resolve(root, 'frontend/dist');
if (!existsSync(binary)) throw new Error('missing release binary: run cargo build --release -p blockia-devserver first');
if (!existsSync(resolve(dist, 'index.html'))) throw new Error('missing built frontend/dist');

rmSync(stageDir, { recursive: true, force: true });
rmSync(tarball, { force: true });
mkdirSync(join(stageDir, 'dist'), { recursive: true });
mkdirSync(releaseDir, { recursive: true });
copyFileSync(binary, join(stageDir, 'blockia'));
execFileSync('chmod', ['755', join(stageDir, 'blockia')]);
for (const f of walk(dist)) {
  mkdirSync(join(stageDir, 'dist', f, '..'), { recursive: true });
  copyFileSync(join(dist, f), join(stageDir, 'dist', f));
}
const launch = `#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "\${BASH_SOURCE[0]}")" && pwd)"
PORT="\${BLOCKIA_PORT:-4274}"
WORKSPACE="\${BLOCKIA_PROJECT_DIR:-$HERE/workspace}"
mkdir -p "$WORKSPACE"
exec "$HERE/blockia" --port "$PORT" --dist "$HERE/dist" --project-dir "$WORKSPACE" "$@"
`;
writeFileSync(join(stageDir, 'launch.sh'), launch, { mode: 0o755 });
for (const f of ['README.md', 'CHANGELOG.md', 'RELEASES.md', 'LICENSE']) {
  if (existsSync(resolve(root, f))) copyFileSync(resolve(root, f), join(stageDir, f));
}
writeFileSync(join(stageDir, 'INSTALL.txt'), `Blockia ${version} (${target}) — unsigned build\\.n\\n1. Extract: tar -xzf ${name}.tar.gz\\n2. Run: ./launch.sh\\n3. Open http://127.0.0.1:4274 (or BLOCKIA_PORT)\\n\\nSigned: false. This build is NOT code-signed; your OS may warn. Verify SHA-256 before running.\\n`);
const files = walk(stageDir).map((f) => ({ path: f, bytes: statSync(join(stageDir, f)).size, sha256: sha256(join(stageDir, f)) }));
execFileSync('tar', ['-czf', tarball, '-C', stageDir, '.']);
const tarHash = sha256(tarball);
const tarSize = statSync(tarball).size;
writeFileSync(resolve(releaseDir, `${name}.tar.gz.sha256`), `${tarHash}  ${name}.tar.gz\n`);
writeFileSync(resolve(releaseDir, 'SHA256SUMS'), `${tarHash}  ${name}.tar.gz\n${sha256(resolve(releaseDir, `${name}.tar.gz.sha256`))}  ${name}.tar.gz.sha256\n`);
const manifest = {
  product: 'Blockia',
  version,
  target,
  artifact: `${name}.tar.gz`,
  artifactSha256: tarHash,
  artifactBytes: tarSize,
  signed: false,
  signingNoteFa: 'این بسته امضای کد ندارد (signed:false)؛ سیستم‌عامل ممکن است هنگام اجرا هشدار بدهد. هش SHA-256 را قبل از اجرا چک کن.',
  updater: 'check-only-unsigned',
  builtBy: 'scripts/release-package.mjs',
  files
};
writeFileSync(resolve(releaseDir, 'release-manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
rmSync(stageDir, { recursive: true, force: true });
console.log(JSON.stringify({ version, target, tarball, artifactSha256: tarHash, artifactBytes: tarSize, signed: false, fileCount: files.length }, null, 2));
