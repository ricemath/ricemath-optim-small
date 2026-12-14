// Given missing Ada tools, exercise the actual gate block without other builds.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync('tools/gate.sh', 'utf8');
const block = gate.split('# BEGIN ADA STEPS\n')[1].split('# END ADA STEPS')[0];
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];
function run(missing, failing) {
  const root = mkdtempSync(join(tmpdir(), 'optim-ada-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  symlinkSync('/usr/bin/nice', join(bin, 'nice'));
  for (const tool of tools) {
    if (missing === tool) continue;
    writeFileSync(join(bin, tool), `#!/bin/bash\nexit ${failing === tool ? 7 : 0}\n`, { mode: 0o755 });
  }
  // Supply the executable that a successful test build would create.
  mkdirSync(join(root, 'target/ada/bin'), { recursive: true });
  writeFileSync(join(root, 'target/ada/bin/run_tests'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${block}\necho GATE GREEN`], {
    cwd: root, env: { PATH: bin }, encoding: 'utf8', timeout: 3000,
  });
}

test('Given no gprbuild, when Ada steps run, then all five skip and end green', () => {
  const result = run('gprbuild');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, 'SKIPPED: gprbuild\n'.repeat(5) + 'GATE GREEN\n');
});
for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`Given no ${tool}, when Ada steps run, then only that step skips`, () => {
    const result = run(tool);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, `SKIPPED: ${tool}\nGATE GREEN\n`);
  });
  test(`Given failing ${tool}, when Ada steps run, then the gate fails`, () => {
    const result = run(undefined, tool);
    assert.equal(result.status, 7, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}
test('Given no AUnit project, when tests are requested, then AUnit skips', () => {
  const result = run(undefined, 'gprls');
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, 'SKIPPED: AUnit\nGATE GREEN\n');
});
test('Given the crate versions, when compared, then they equal Cargo.toml', () => {
  const version = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1];
  assert.equal(readFileSync('ada/alire.toml', 'utf8').match(/^version = "([^"]+)"/m)[1], version);
  assert.match(readFileSync('ada/src/ricemath_optim_status.ads', 'utf8'), new RegExp(`"${version.replaceAll('.', '\\.')}"`));
});

test('Given failing gprbuild, when the Ada build runs, then the gate fails', () => {
  const result = run(undefined, 'gprbuild');
  assert.equal(result.status, 7, result.stderr);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
