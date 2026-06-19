// Convert src/data/*.js (ES module exports) -> rust-app/public/data/*.json
// Usage: node rust-app/extract_data.mjs
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const srcDir = path.join(root, 'src', 'data');
const outDir = path.join(root, 'rust-app', 'public', 'data');
fs.mkdirSync(outDir, { recursive: true });

const files = ['grammar.js', 'vocab.js', 'basics.js', 'comparisons.js', 'questions.js', 'furi.js'];
for (const f of files) {
  const url = pathToFileURL(path.join(srcDir, f)).href;
  const mod = await import(url);
  const key = f.replace(/\.js$/, '').toUpperCase();
  const data = mod[key === 'FURI' ? 'FURI' : key];
  const outPath = path.join(outDir, key.toLowerCase() + '.json');
  fs.writeFileSync(outPath, JSON.stringify(data));
  console.log(`wrote ${outPath} (${Array.isArray(data) ? data.length : 'object'} entries)`);
}
console.log('done');
