const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

/**
 * Packages the tiny JS/HTML/CSS/icon update bundle (~70 KB) into `release/geoshield-update.zip`
 * so installed GeoShield apps can self-update in-place in < 1 second without uninstalling
 * or redownloading the 100 MB Electron runtime!
 */
const rootDir = path.resolve(__dirname, '..');
const releaseDir = path.join(rootDir, 'release');
const stagingDir = path.join(releaseDir, '_patch_stage');
const outZip = path.join(releaseDir, 'geoshield-update.zip');

fs.rmSync(stagingDir, { recursive: true, force: true });
fs.mkdirSync(path.join(stagingDir, 'assets'), { recursive: true });

// Copy compiled dist (excluding sourcemaps)
function copyDirNoMaps(src, dst) {
  fs.mkdirSync(dst, { recursive: true });
  for (const entry of fs.readdirSync(src, { withFileTypes: true })) {
    const s = path.join(src, entry.name);
    const d = path.join(dst, entry.name);
    if (entry.isDirectory()) {
      copyDirNoMaps(s, d);
    } else if (!entry.name.endsWith('.map')) {
      fs.copyFileSync(s, d);
    }
  }
}

copyDirNoMaps(path.join(rootDir, 'dist'), path.join(stagingDir, 'dist'));
fs.copyFileSync(path.join(rootDir, 'package.json'), path.join(stagingDir, 'package.json'));
for (const icon of ['icon.ico', 'icon.png', 'logo-64.png']) {
  const src = path.join(rootDir, 'assets', icon);
  if (fs.existsSync(src)) {
    fs.copyFileSync(src, path.join(stagingDir, 'assets', icon));
  }
}

if (fs.existsSync(outZip)) fs.unlinkSync(outZip);
execFileSync(
  'powershell.exe',
  [
    '-NoProfile',
    '-Command',
    `Compress-Archive -Path '${stagingDir}\\*' -DestinationPath '${outZip}' -CompressionLevel Optimal -Force`
  ],
  { stdio: 'inherit' }
);

fs.rmSync(stagingDir, { recursive: true, force: true });
const kb = (fs.statSync(outZip).size / 1024).toFixed(1);
console.log(`Created instant patch bundle: release/geoshield-update.zip (${kb} KB)`);
