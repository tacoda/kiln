// Runs every e2e spec in order and aggregates exit codes, so the single
// `npm run test:e2e` command executes the whole suite: the core loop at
// desktop width first, then the responsive shell at phone width. Each spec
// is a plain `node` child with inherited stdio and environment, so BASE_URL
// and CHROME_PATH (and anything else) forward unchanged. Exits non-zero when
// any spec fails; a failure screenshot lands in tests/e2e/failure.png from
// the failing spec itself.

import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));

const specs = ['core-loop.mjs', 'conflict-ui.mjs', 'responsive-shell.mjs', 'rebase-conflict.mjs'];

let failures = 0;

for (const spec of specs) {
    console.log(`\n=== e2e spec: ${spec} ===`);
    const result = spawnSync(process.execPath, [path.join(here, spec)], {
        stdio: 'inherit',
        env: process.env,
    });
    const code = result.error ? 1 : (result.status ?? 1);
    if (code !== 0) {
        failures += 1;
        console.error(`\n✗ ${spec} exited ${code}${result.error ? ` (${result.error.message})` : ''}`);
    }
}

if (failures > 0) {
    console.error(`\n✗ ${failures} of ${specs.length} e2e specs failed`);
    process.exit(1);
}

console.log(`\n✓ all ${specs.length} e2e specs passed`);
