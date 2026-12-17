#!/usr/bin/env node
/**
 * Verifies the shipped image assets against `assets/manifest.json` and checks
 * that every reference to an asset resolves.
 *
 * The point is not to re-encode anything. `scripts/build_assets.py` owns the
 * encoding; this script only proves that what is committed is what the manifest
 * describes, that no referenced asset is missing, and that no shipped asset
 * sits unused in the frontend bundle. Node parses the image headers itself
 * (PNG IHDR, WebP chunk, ICO directory) so the check has no dependency beyond
 * the standard library.
 *
 * Exit code 0 means every assertion held; 1 prints each failure and exits 1.
 */

import { createHash } from 'node:crypto';
import { readFileSync, existsSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const MANIFEST = join(ROOT, 'assets', 'manifest.json');

const failures = [];
const checks = [];

function fail(message) {
  failures.push(message);
}

function pass(message) {
  checks.push(message);
}

function rel(path) {
  return relative(ROOT, path).split('\\').join('/');
}

function readIfExists(path) {
  try {
    return readFileSync(path);
  } catch {
    return null;
  }
}

/** Width and height straight out of the file header, or null if unknown. */
function imageSize(buffer, path) {
  if (buffer.length < 24) {
    return null;
  }
  const isPng =
    buffer[0] === 0x89 &&
    buffer[1] === 0x50 &&
    buffer[2] === 0x4e &&
    buffer[3] === 0x47;
  if (isPng) {
    return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
  }
  const isWebp =
    buffer.toString('ascii', 0, 4) === 'RIFF' &&
    buffer.toString('ascii', 8, 12) === 'WEBP';
  if (isWebp) {
    const format = buffer.toString('ascii', 12, 16);
    if (format === 'VP8X') {
      const width = buffer.readUIntLE(24, 3) + 1;
      const height = buffer.readUIntLE(27, 3) + 1;
      return { width, height };
    }
    if (format === 'VP8 ') {
      const width = buffer.readUInt16LE(26) & 0x3fff;
      const height = buffer.readUInt16LE(28) & 0x3fff;
      return { width, height };
    }
    if (format === 'VP8L') {
      const bits = buffer.readUInt32LE(21);
      return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 };
    }
    return null;
  }
  if (buffer[0] === 0x00 && buffer[1] === 0x00 && buffer[2] === 0x01 && buffer[3] === 0x00) {
    // ICO: the directory lists every embedded size. A zero byte in the
    // width/height slot means 256. Report the largest, which is what Pillow
    // records in the manifest.
    const count = buffer.readUInt16LE(4);
    let width = 0;
    let height = 0;
    for (let index = 0; index < count; index += 1) {
      const entry = 6 + index * 16;
      if (entry + 1 >= buffer.length) {
        break;
      }
      width = Math.max(width, buffer[entry] || 256);
      height = Math.max(height, buffer[entry + 1] || 256);
    }
    return width > 0 ? { width, height } : null;
  }
  fail(`${rel(path)}: unrecognised image header, cannot verify dimensions`);
  return null;
}

function checkManifest() {
  const raw = readIfExists(MANIFEST);
  if (raw === null) {
    fail('assets/manifest.json is missing; run scripts/build_assets.py --report');
    return;
  }
  let manifest;
  try {
    manifest = JSON.parse(raw.toString('utf8'));
  } catch (error) {
    fail(`assets/manifest.json is not valid JSON: ${error.message}`);
    return;
  }
  const entries = Array.isArray(manifest.assets) ? manifest.assets : [];
  if (entries.length === 0) {
    fail('assets/manifest.json lists no assets');
    return;
  }

  for (const entry of entries) {
    const path = join(ROOT, entry.path);
    const buffer = readIfExists(path);
    if (buffer === null) {
      fail(`${entry.path}: listed in the manifest but not on disk`);
      continue;
    }
    if (buffer.length !== entry.bytes) {
      fail(`${entry.path}: ${buffer.length} bytes on disk, manifest says ${entry.bytes}`);
      continue;
    }
    const digest = createHash('sha256').update(buffer).digest('hex');
    if (digest !== entry.sha256) {
      fail(`${entry.path}: sha256 ${digest} does not match the manifest`);
      continue;
    }
    const size = imageSize(buffer, path);
    if (
      size === null ||
      size.width !== entry.width ||
      size.height !== entry.height
    ) {
      fail(
        `${entry.path}: ${size ? `${size.width}x${size.height}` : 'unknown size'} on disk, ` +
          `manifest says ${entry.width}x${entry.height}`,
      );
      continue;
    }
  }
  pass(`${entries.length} manifest assets match their size, sha256 and dimensions`);
}

function checkLocalImageReferences() {
  const i18nDir = join(ROOT, 'docs', 'i18n');
  if (!existsSync(i18nDir)) {
    fail('docs/i18n is missing');
    return;
  }
  const files = readdirSync(i18nDir).filter((name) => name.endsWith('.md'));
  if (files.length === 0) {
    fail('docs/i18n holds no translated README files');
    return;
  }
  let references = 0;
  for (const name of files) {
    const file = join(i18nDir, name);
    const text = readFileSync(file, 'utf8');
    for (const match of text.matchAll(/<img[^>]+src="([^"]+)"/g)) {
      const target = match[1];
      if (/^https?:/i.test(target)) {
        continue;
      }
      references += 1;
      const resolved = resolve(dirname(file), target);
      if (!existsSync(resolved)) {
        fail(`${rel(file)}: <img src="${target}"> does not resolve`);
      }
    }
  }
  pass(`${references} local image references in docs/i18n resolve`);
}

function checkMarkdownLinks() {
  const roots = [
    join(ROOT, 'README.md'),
    join(ROOT, 'docs', 'i18n'),
  ];
  const files = [];
  for (const root of roots) {
    if (!existsSync(root)) {
      fail(`${rel(root)} is missing`);
      continue;
    }
    if (statSync(root).isDirectory()) {
      for (const name of readdirSync(root)) {
        if (name.endsWith('.md')) {
          files.push(join(root, name));
        }
      }
    } else {
      files.push(root);
    }
  }

  let links = 0;
  for (const file of files) {
    const text = readFileSync(file, 'utf8');
    // Local Markdown targets only: skip anchors, remote URLs and site-absolute
    // paths, none of which resolve against the working tree.
    for (const match of text.matchAll(/\]\(([^()\s]+)(?:\s+"[^"]*")?\)/g)) {
      const target = match[1].split('#')[0];
      if (target === '' || /^[a-z]+:/i.test(target) || target.startsWith('/')) {
        continue;
      }
      if (!target.endsWith('.md')) {
        continue;
      }
      links += 1;
      if (!existsSync(resolve(dirname(file), target))) {
        fail(`${rel(file)}: link to ${target} does not resolve`);
      }
    }
  }
  pass(`${links} local Markdown links in README and docs/i18n resolve`);
}

function checkFrontendAssetsAreImported() {
  const assetDir = join(ROOT, 'apps', 'desktop', 'src', 'assets');
  const srcDir = join(ROOT, 'apps', 'desktop', 'src');
  if (!existsSync(assetDir)) {
    fail('apps/desktop/src/assets is missing');
    return;
  }
  const sources = [];
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) {
        if (name !== 'assets') {
          walk(path);
        }
        continue;
      }
      if (/\.(tsx?|css)$/.test(name) && !/\.test\.tsx?$/.test(name)) {
        sources.push(readFileSync(path, 'utf8'));
      }
    }
  };
  walk(srcDir);
  const corpus = sources.join('\n');

  let count = 0;
  for (const name of readdirSync(assetDir)) {
    count += 1;
    if (!corpus.includes(name)) {
      fail(`apps/desktop/src/assets/${name}: shipped but imported by no source file`);
    }
  }
  pass(`${count} frontend assets are each imported by a source file`);
}

function checkTauriIcons() {
  const configPath = join(ROOT, 'apps', 'desktop', 'src-tauri', 'tauri.conf.json');
  const raw = readIfExists(configPath);
  if (raw === null) {
    fail('apps/desktop/src-tauri/tauri.conf.json is missing');
    return;
  }
  let config;
  try {
    config = JSON.parse(raw.toString('utf8'));
  } catch (error) {
    fail(`tauri.conf.json is not valid JSON: ${error.message}`);
    return;
  }
  const icons = config?.bundle?.icon;
  if (!Array.isArray(icons) || icons.length === 0) {
    fail('tauri.conf.json declares no bundle icons');
    return;
  }
  const iconDir = join(ROOT, 'apps', 'desktop', 'src-tauri');
  for (const icon of icons) {
    if (!existsSync(join(iconDir, icon))) {
      fail(`tauri.conf.json lists ${icon}, which is not on disk`);
    }
  }
  const installerIcon = config?.bundle?.windows?.nsis?.installerIcon;
  if (typeof installerIcon === 'string' && !existsSync(join(iconDir, installerIcon))) {
    fail(`tauri.conf.json lists installerIcon ${installerIcon}, which is not on disk`);
  }
  pass(`${icons.length} Tauri bundle icons resolve`);
}

function checkSocialPreview() {
  const indexPath = join(ROOT, 'apps', 'desktop', 'index.html');
  const html = readIfExists(indexPath)?.toString('utf8');
  if (html === undefined) {
    fail('apps/desktop/index.html is missing');
    return;
  }
  const match = html.match(/<meta\s+property="og:image"\s+content="([^"]+)"/);
  if (!match) {
    fail('apps/desktop/index.html declares no og:image');
    return;
  }
  const target = match[1];
  if (/^https?:/i.test(target)) {
    pass('og:image points at a remote URL');
    return;
  }
  // A root-relative path has to live in `public/`, because that is the only
  // directory Vite copies verbatim into `dist/`. A `src/` path builds fine and
  // then resolves to nothing at runtime, which is the defect this check exists
  // for.
  if (!target.startsWith('/')) {
    fail(`og:image "${target}" is not root-relative, so it will not resolve in dist/`);
    return;
  }
  const publicPath = join(ROOT, 'apps', 'desktop', 'public', target);
  if (!existsSync(publicPath)) {
    fail(`og:image "${target}" is not present in apps/desktop/public`);
    return;
  }
  pass(`og:image ${target} resolves through apps/desktop/public`);
}

checkManifest();
checkLocalImageReferences();
checkMarkdownLinks();
checkFrontendAssetsAreImported();
checkTauriIcons();
checkSocialPreview();

for (const line of checks) {
  console.log(`ok   ${line}`);
}
for (const line of failures) {
  console.error(`FAIL ${line}`);
}
console.log(
  `${checks.length} check(s) passed, ${failures.length} failure(s), ${ROOT}`,
);
process.exit(failures.length === 0 ? 0 : 1);
