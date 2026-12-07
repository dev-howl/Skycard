import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { Script } from 'node:vm';

const web = new URL('../web/', import.meta.url);
const html = await readFile(new URL('index.html', web), 'utf8');
const rotateStyles = html.match(/\/\* Landscape guidance shares the selected city's scene\. \*\/([\s\S]*?)html:not\(\.tauri\)/)?.[1];
assert.ok(rotateStyles, 'Mobile rotate screen styles are present');
assert.equal(
  [...rotateStyles].filter(char => char === '{').length,
  [...rotateStyles].filter(char => char === '}').length,
  'Landscape styles must close before the shared portrait layout'
);
for (const [index, script] of [...html.matchAll(/<script[^>]*>([\s\S]*?)<\/script>/g)].entries()) {
  new Script(script[1], { filename: 'Skycard inline script ' + (index + 1) });
}
new Script(await readFile(new URL('service-worker.js', web), 'utf8'), { filename: 'service-worker.js' });
const manifest = JSON.parse((await readFile(new URL('skycard.webmanifest', web), 'utf8')).replace(/^\uFEFF/, ''));
assert.equal(manifest.start_url, './');
assert.equal(manifest.scope, './');
for (const {src} of manifest.icons) assert.ok((await readFile(new URL(src, web))).length);
for (const asset of ['favicon.ico', 'favicon-32.png', 'apple-touch-icon.png']) {
  assert.ok((await readFile(new URL('icons/web/' + asset, web))).length);
}
console.log('Web scripts, relative manifest scope, and app icons verified.');
