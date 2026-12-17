#!/usr/bin/env node
// Verifies WCAG contrast for every Aurora theme palette in
// apps/desktop/src/styles/tokens.css. Run with: node tools/palette-check.mjs
import { readFileSync } from 'node:fs';

const css = readFileSync(
  new URL('../apps/desktop/src/styles/tokens.css', import.meta.url),
  'utf8'
);

const REQUIRED = [
  'bg-canvas',
  'bg-surface',
  'text-primary',
  'text-secondary',
  'text-muted',
  'accent',
  'accent-hover',
  'accent-ink',
  'status-success',
  'status-warning',
  'status-danger',
];

const toRgb = (hex) => {
  const clean = hex.trim();
  const match = /^#([0-9a-f]{6})$/i.exec(clean);
  if (!match) throw new Error(`Not a 6-digit hex colour: ${hex}`);
  const value = Number.parseInt(match[1], 16);
  return [(value >> 16) & 0xff, (value >> 8) & 0xff, value & 0xff];
};

const channel = (c) => {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
};

const luminance = (rgb) =>
  0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2]);

const contrast = (a, b) => {
  const la = luminance(toRgb(a));
  const lb = luminance(toRgb(b));
  const lighter = Math.max(la, lb);
  const darker = Math.min(la, lb);
  return (lighter + 0.05) / (darker + 0.05);
};

const blocks = new Map();
const blockPattern = /:root(\[data-theme='([a-z]+)'\])?\s*\{([\s\S]*?)\}/g;
for (const match of css.matchAll(blockPattern)) {
  const name = match[2] ?? 'dark';
  const vars = new Map();
  for (const decl of match[3].matchAll(/--([a-z0-9-]+):\s*([^;]+);/g)) {
    vars.set(decl[1], decl[2].trim());
  }
  blocks.set(name, vars);
}

const pairs = (vars) => {
  const v = (key) => {
    const value = vars.get(key);
    if (!value) throw new Error(`missing token --${key}`);
    return value;
  };
  return [
    ['text-primary on bg-canvas', v('text-primary'), v('bg-canvas'), 4.5],
    ['text-primary on bg-surface', v('text-primary'), v('bg-surface'), 4.5],
    ['text-secondary on bg-canvas', v('text-secondary'), v('bg-canvas'), 4.5],
    ['text-secondary on bg-surface', v('text-secondary'), v('bg-surface'), 4.5],
    ['text-muted on bg-canvas', v('text-muted'), v('bg-canvas'), 4.5],
    ['text-muted on bg-surface', v('text-muted'), v('bg-surface'), 4.5],
    ['accent-ink on accent', v('accent-ink'), v('accent'), 4.5],
    ['accent-ink on accent-hover', v('accent-ink'), v('accent-hover'), 4.5],
    ['status-success on bg-surface', v('status-success'), v('bg-surface'), 4.5],
    ['status-warning on bg-surface', v('status-warning'), v('bg-surface'), 4.5],
    ['status-danger on bg-surface', v('status-danger'), v('bg-surface'), 4.5],
    ['accent on bg-canvas', v('accent'), v('bg-canvas'), 4.5],
  ];
};

let failures = 0;
let checks = 0;
for (const [name, vars] of blocks) {
  for (const key of REQUIRED) {
    if (!vars.has(key)) {
      console.error(`${name}: missing required token --${key}`);
      failures += 1;
    }
  }
  for (const [label, fg, bg, min] of pairs(vars)) {
    if (!/^#[0-9a-f]{6}$/i.test(fg) || !/^#[0-9a-f]{6}$/i.test(bg)) continue;
    const ratio = contrast(fg, bg);
    checks += 1;
    if (ratio < min) {
      failures += 1;
      console.error(
        `${name}: ${label} = ${ratio.toFixed(2)}:1 (needs ${min}:1) [${fg} / ${bg}]`
      );
    }
  }
}

console.log(
  `${blocks.size} themes, ${checks} contrast checks, ${failures} failure(s)`
);
process.exit(failures === 0 ? 0 : 1);
