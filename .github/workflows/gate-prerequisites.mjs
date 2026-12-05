// Exercise the real gate with an isolated PATH before any build can run.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const gate = readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), '../../tools/gate.sh'), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic',
  'perltidy', 'podchecker', 'prove', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function runGate({ missingTool, missingTarget, rustupFails, failedProbe, workflow } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    mkdirSync(join(root, 'tools'));
    writeFileSync(join(root, 'tools/gate.sh'), gate);
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = `if [[ "$*" == 'fmt --version' || "$*" == 'clippy --version' ]]; then
  [[ "$*" != '${failedProbe ?? ''}' ]]
  exit $?
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      } else if (tool === 'rustup') {
        body = rustupFails ? 'exit 9' : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      } else if (tool === 'perl' || tool === 'python3') {
        body = `[[ "$*" != '${failedProbe ?? ''}' ]]`;
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    if (workflow !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/ci.yml'), workflow);
    }
    const result = spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: 'utf8',
      timeout: 5000,
    });
    assert.ifError(result.error);
    return { status: result.status, output: result.stdout + result.stderr };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertFailure(options, message) {
  const result = runGate(options);
  assert.equal(result.status, 1, result.output);
  assert.ok(result.output.includes(`gate: ERROR: ${message}`), result.output);
  assert.doesNotMatch(result.output, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    assertFailure({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before cargo`, () => {
    assertFailure({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when the gate runs, then target discovery fails', () => {
  assertFailure({ rustupFails: true }, 'cannot list installed Rust targets');
});
for (const [probe, message] of [
  ['-MFFI::Platypus -e1', 'required Perl module FFI::Platypus is missing'],
  ['-MTest2::V0 -e1', 'required Perl module Test2::V0 is missing'],
  ['-c import pytest', 'required Python module pytest is missing'],
  ['fmt --version', 'required Rust component rustfmt is missing'],
  ['clippy --version', 'required Rust component clippy is missing'],
]) {
  test(`Given failing ${probe}, when the gate runs, then the prerequisite fails`, () => {
    assertFailure({ failedProbe: probe }, message);
  });
}
for (const line of [
  '      - uses: actions/checkout@v4',
  `      - uses: actions/checkout@${'a'.repeat(39)} # v4`,
  `      - uses: actions/checkout@${'a'.repeat(40)}`,
]) {
  test(`Given ${line.trim()}, when checked, then the gate rejects it`, () => {
    assertFailure({ workflow: `${line}\n` }, 'workflow action must use a full commit hash and tag:');
  });
}
for (const workflow of [undefined, '', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`,
  `jobs:\n  reusable:\n    uses: owner/repo/.github/workflows/build.yml@${'B'.repeat(40)} # v1\n`]) {
  test(`Given ${workflow || 'no workflows'}, when checked, then the gate reaches the build checks`, () => {
    const result = runGate({ workflow });
    assert.equal(result.status, 73, result.output);
    assert.match(result.output, /workflow actions are pinned by full commit hash/);
    assert.match(result.output, /unexpected cargo invocation/);
    assert.doesNotMatch(result.output, /SKIPPED|GATE GREEN|gate: ERROR:/);
  });
}
test('Given gate steps, when inspected, then only repository file guards may skip', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(skips.length, 3);
  for (const line of skips) assert.match(line, /no C files|no JavaScript files|WebAssembly module file/);
  assert.doesNotMatch(gate, /\b(?:if|elif) have(?:_go)?\b|\bhave(?:_go)?\(\)|CGO_ENABLED=0 go test/);
});
test('Given the complete gate, when bash parses it, then every step has valid syntax', () => {
  const result = spawnSync('/bin/bash', ['-n'], { input: gate, encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
