import { existsSync } from 'node:fs';
import { cp, readFile, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const require = createRequire(import.meta.url);
const cap = join(dirname(require.resolve('@capacitor/cli/package.json')), 'bin/capacitor');
function run(...args) {
  const result = spawnSync(process.execPath, [cap, ...args], { cwd: root, stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
if (!existsSync(join(root, 'android/app'))) run('add', 'android');
const { version } = JSON.parse(await readFile(join(root, 'package.json'), 'utf8'));
const gradle = join(root, 'android/app/build.gradle');
const original = await readFile(gradle, 'utf8');
if (!/\bversionCode\s+\d+/.test(original) || !/\bversionName\s+"[^"]+"/.test(original)) {
  throw new Error('Unable to locate Android version fields');
}
const versioned = original.replace(/\bversionCode\s+\d+/, 'versionCode 2')
  .replace(/\bversionName\s+"[^"]+"/, `versionName "${version}"`);
if (versioned !== original) await writeFile(gradle, versioned);
await cp(join(root, 'android-icons/res'), join(root, 'android/app/src/main/res'), { recursive: true });
run('sync', 'android');
