import { existsSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const EXPECTED_VERSION = '2.0.0-beta.1';
const README_FILES = [
  'README.md',
  'README.de.md',
  'README.tr.md',
  'README.es.md',
  'README.fr.md',
  'README.it.md',
  'README.ja.md',
  'README.pt.md',
  'README.ru.md',
  'README.zh.md',
  'README.hi.md',
];

const BANNED_HYPE = /\b(seamless|robust|comprehensive|leverage|supercharge|revolutionary|blazing-fast|bulletproof)\b/i;

let failures = 0;

function fail(msg) {
  console.error(`FAIL: ${msg}`);
  failures += 1;
}

function ok(msg) {
  console.log(`ok   ${msg}`);
}

for (const name of README_FILES) {
  const fullPath = resolve(ROOT, name);
  if (!existsSync(fullPath)) {
    fail(`${name} is missing`);
    continue;
  }
  const content = readFileSync(fullPath, 'utf8');

  const bannerMatches = content.match(/assets\/brand\/readme-banner\.png/g) ?? [];
  if (bannerMatches.length !== 1) {
    fail(`${name} expected exactly 1 banner reference, found ${bannerMatches.length}`);
  }

  if (content.includes('Project Aurora: Project Aurora') || content.includes('Project Aurora — Project Aurora')) {
    fail(`${name} contains duplicated Project Aurora prefix`);
  }

  if (!content.includes(EXPECTED_VERSION)) {
    fail(`${name} missing synchronized version ${EXPECTED_VERSION}`);
  }

  for (const targetLang of README_FILES) {
    if (!content.includes(`href="${targetLang}"`) && !content.includes(`(${targetLang})`)) {
      fail(`${name} missing language link to ${targetLang}`);
    }
  }

  if (content.includes('—')) {
    fail(`${name} contains em-dash punctuation`);
  }

  const hypeMatch = content.match(BANNED_HYPE);
  if (hypeMatch) {
    fail(`${name} contains banned hype term: ${hypeMatch[0]}`);
  }

  const imgRegex = /(?:!\[[^\]]*\]\(([^)]+)\)|<img[^>]+src=["']([^"']+)["'])/g;
  let match;
  while ((match = imgRegex.exec(content)) !== null) {
    const src = (match[1] ?? match[2] ?? '').trim();
    if (!src || src.startsWith('http://') || src.startsWith('https://')) {
      continue;
    }
    const resolved = resolve(ROOT, src);
    if (!existsSync(resolved)) {
      fail(`${name} references missing local image: ${src}`);
    }
  }

  if (content.includes('workflows/rust.yml') || content.includes('workflows/desktop.yml')) {
    fail(`${name} points to non-existent workflow badge (use workflows/ci.yml)`);
  }
}

// Verify updater idempotency on a second run.
try {
  const out = execFileSync('python', ['scripts/update_readmes.py'], { cwd: ROOT, encoding: 'utf8' });
  if (out.includes('Updated ')) {
    fail(`scripts/update_readmes.py was not idempotent:\n${out}`);
  } else {
    ok('scripts/update_readmes.py is idempotent across all 11 READMEs');
  }
} catch (err) {
  fail(`Failed running scripts/update_readmes.py: ${String(err)}`);
}

if (failures === 0) {
  ok(`All ${README_FILES.length} localized READMEs passed version, banner, link, image, and prose checks`);
  process.exit(0);
} else {
  console.error(`${failures} README check failure(s)`);
  process.exit(1);
}
