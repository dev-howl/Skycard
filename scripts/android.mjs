import { existsSync } from 'node:fs';
import { cp } from 'node:fs/promises';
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
await cp(join(root, 'android-icons/res'), join(root, 'android/app/src/main/res'), { recursive: true });
run('sync', 'android');
