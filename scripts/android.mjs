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
const [major = 0, minor = 0, patch = 0] = version.split('.').map(Number);
const androidVersionCode = major * 10000 + minor * 100 + patch;
const gradle = join(root, 'android/app/build.gradle');
const original = await readFile(gradle, 'utf8');
if (!/\bversionCode\s+\d+/.test(original) || !/\bversionName\s+"[^"]+"/.test(original)) {
  throw new Error('Unable to locate Android version fields');
}
const versioned = original.replace(/\bversionCode\s+\d+/, `versionCode ${androidVersionCode}`)
  .replace(/\bversionName\s+"[^"]+"/, `versionName "${version}"`);
if (versioned !== original) await writeFile(gradle, versioned);
await cp(join(root, 'android-icons/res'), join(root, 'android/app/src/main/res'), { recursive: true });
run('sync', 'android');
const manifest = join(root, 'android/app/src/main/AndroidManifest.xml');
const xml = await readFile(manifest, 'utf8');
const activity = /<activity\b[^>]*android:name="\.MainActivity"[^>]*>/s;
if (!activity.test(xml)) throw new Error('Unable to locate Android MainActivity manifest entry');
const portraitXml = xml.replace(activity, tag => tag.includes('android:screenOrientation=')
  ? tag.replace(/android:screenOrientation="[^"]*"/, 'android:screenOrientation="portrait"')
  : tag.replace(/>$/, ' android:screenOrientation="portrait">'));
const permissions = ['android.permission.ACCESS_COARSE_LOCATION', 'android.permission.ACCESS_FINE_LOCATION'];
const withLocation = permissions.reduce((text, permission) =>
  text.includes(`android:name="${permission}"`) ? text : text.replace('</manifest>', `    <uses-permission android:name="${permission}" />\n</manifest>`), portraitXml);
if (withLocation !== xml) await writeFile(manifest, withLocation);
