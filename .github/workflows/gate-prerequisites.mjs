// Exercise the real gate with an isolated PATH before any build can run.
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const repository = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(repository, 'tools/gate.sh'), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'dotnet', 'fpm', 'g++', 'gcc', 'gfortran',
  'gnat', 'gnatcheck', 'gnatformat', 'gnatprove', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'gprbuild', 'java', 'javac', 'javadoc', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic',
  'perltidy', 'podchecker', 'prove', 'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc',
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
test('Given gate steps, when inspected, then only repository file guards and Excel and XLL prerequisites may skip', () => {
  const [existing, addins] = gate.split('\nJS_TOOLS=');
  const [excel, xll] = (addins ?? '').split('\nXLL_CC=');
  assert.ok(excel, 'Excel gate steps must exist');
  assert.ok(xll, 'XLL gate steps must exist');
  const skips = existing.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(skips.length, 4);
  for (const line of skips) assert.match(line, /no C files|no JavaScript files|WebAssembly module file|maturin is not installed/);
  const excelSkips = excel.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(excelSkips.length, 8);
  for (const line of excelSkips) assert.match(line, /^ +echo "SKIPPED: (?:node or excel\/tools\/addin\.mjs is missing|@types\/node is missing; Excel test types|tsc is missing|eslint or typescript-eslint is missing|prettier is missing|node or excel\/manifest\.xml is missing|node or WebAssembly module file is missing; Excel tests|node, tsc or excel\/tools\/addin\.mjs is missing)"$/);
  const xllSkips = xll.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.equal(xllSkips.length, 5);
  for (const line of xllSkips) assert.match(line, /echo "SKIPPED: (?:XLL compiler \$XLL_CC is missing|XLL Rust target \$XLL_TARGET is missing|clang-tidy is missing; XLL|cppcheck is missing; XLL|wine is missing; XLL harness)"; (?:return 1; )?fi$/);
  assert.doesNotMatch(gate, /\b(?:if|elif) have(?:_go)?\b|\bhave(?:_go)?\(\)|CGO_ENABLED=0 go test/);
});
test('Given the complete gate, when bash parses it, then every step has valid syntax', () => {
  const result = spawnSync('/bin/bash', ['-n'], { input: gate, encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

// Run the release step itself so negative cases cannot pass through a mocked Python.
function checkReleaseFiles({ citation, zenodo } = {}) {
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'release metadata gate step must exist');
  const end = gate.indexOf('\nstep ', start + marker.length);
  const script = gate.slice(start, end === -1 ? undefined : end);
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(root, 'CITATION.cff'), citation ?? readFileSync(join(repository, 'CITATION.cff'), 'utf8'));
    writeFileSync(join(root, '.zenodo.json'), zenodo ?? readFileSync(join(repository, '.zenodo.json'), 'utf8'));
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { :; }; ${script}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.ifError(result.error);
    return result;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given real release files, when the release gate runs, then blank owner fields pass', () => {
  const result = checkReleaseFiles();
  assert.equal(result.status, 0, result.stderr);
});
for (const field of ['doi', 'orcid', 'date-released']) {
  test(`Given a filled CITATION.cff ${field}, when the release gate runs, then it fails`, () => {
    const citation = readFileSync(join(repository, 'CITATION.cff'), 'utf8') + `  ${field}: "filled"\n`;
    const result = checkReleaseFiles({ citation });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`Given an invalid Zenodo ${field}, when the release gate runs, then it fails`, () => {
    const data = JSON.parse(readFileSync(join(repository, '.zenodo.json'), 'utf8'));
    if (field === 'orcid') data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
    else data[field] = 'filled';
    const result = checkReleaseFiles({ zenodo: JSON.stringify(data) });
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(field));
  });
}
test('Given malformed Zenodo JSON, when the release gate runs, then it fails', () => {
  const result = checkReleaseFiles({ zenodo: '{' });
  assert.equal(result.status, 1, result.stderr);
});
test('Given explicitly empty citation owner fields, when the release gate runs, then it passes', () => {
  const citation = readFileSync(join(repository, 'CITATION.cff'), 'utf8') + 'orcid: ""\ndoi: ""\ndate-released: ""\n';
  const result = checkReleaseFiles({ citation });
  assert.equal(result.status, 0, result.stderr);
});
test('Given CI configuration, when inspected, then push and pull requests run setup, tests and gate with pinned actions', () => {
  const workflow = readFileSync(join(repository, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  const actions = workflow.split('\n').filter((line) => /uses:/.test(line));
  assert.equal(actions.length, 3);
  for (const line of actions) assert.match(line, /uses: actions\/[a-z-]+@[a-f0-9]{40} # v[0-9.]+$/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(workflow, /rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay/);
  assert.match(workflow, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'/);
  assert.match(workflow, /cache: false/);
  const commands = ['bash .github/workflows/gate-setup.sh', 'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
  let previous = -1;
  for (const command of commands) {
    const position = workflow.indexOf(command);
    assert.ok(position > previous, `${command} must run in order`);
    previous = position;
  }
});

test('Given CI setup, when bash parses it, then prerequisite installation has valid syntax', () => {
  const result = spawnSync('/bin/bash', ['-n', join(repository, '.github/workflows/gate-setup.sh')], {
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

// Run the crates.io package step with a stub cargo that prints a file list.
const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: repository, encoding: 'utf8', timeout: 30000,
});
function checkPackage({ list, exit = 0 } = {}) {
  const marker = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(marker);
  assert.notEqual(start, -1, 'crates.io package gate step must exist');
  const end = gate.indexOf('\nstep ', start + marker.length);
  const script = gate.slice(start, end === -1 ? undefined : end);
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list ?? packageList.stdout);
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat "${join(root, 'list.txt')}"\nexit ${exit}\n`, { mode: 0o755 });
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail; step() { :; }; ${script}`], {
      cwd: root, encoding: 'utf8', timeout: 5000, env: { PATH: `${bin}:${process.env.PATH}` },
    });
    assert.ifError(result.error);
    return result;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given the package list of this repository, when the package step runs, then it passes', () => {
  assert.equal(packageList.status, 0, packageList.stderr);
  const result = checkPackage();
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('Given an extra path tools/gate.sh, when the package step runs, then it fails and names it', () => {
  const result = checkPackage({ list: `${packageList.stdout}tools/gate.sh\n` });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /not allowed in the package: tools\/gate\.sh/);
});
test('Given a list without LICENSE-MIT, when the package step runs, then it fails', () => {
  const list = packageList.stdout.split('\n').filter((line) => line !== 'LICENSE-MIT').join('\n');
  const result = checkPackage({ list });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /missing from the package: LICENSE-MIT/);
});
test('Given a cargo that exits 1, when the package step runs, then it fails', () => {
  const result = checkPackage({ exit: 1 });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\njobs:\n/m);
  const [, jobs] = workflow.split('\njobs:\n');
  const [check, publish] = jobs.split('\n  publish-crate:\n');
  assert.ok(check.startsWith('  check:\n'), 'job check must come first');
  assert.ok(publish, 'job publish-crate must exist');
  assert.doesNotMatch(workflow, /id-token|crates-io-auth-action/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read$/m);
  const uses = workflow.split('\n').filter((line) => /uses:/.test(line));
  assert.equal(uses.length, 4);
  for (const line of uses) assert.match(line, /uses: [\w.-]+\/[\w.-]+@[a-f0-9]{40} # v[0-9.]+$/);
  assert.equal(workflow.match(/secrets\./g)?.length, 1);
  for (const command of ['bash .github/workflows/gate-setup.sh', 'nice -n 10 tools/gate.sh',
    'test "${GITHUB_REF_NAME}" = "v${v}"', 'cargo publish --dry-run --locked']) {
    assert.ok(check.includes(command), `check must run ${command}`);
  }
  assert.match(publish, /id: exists/);
  assert.ok(publish.includes('curl -sf https://index.crates.io/ri/ce/ricemath-optim-small'));
  const publishSteps = publish.split(/\n(?= {6}- )/);
  const cargoSteps = publishSteps.filter((step) => step.startsWith('      - run: cargo publish --locked\n'));
  assert.equal(cargoSteps.length, 1);
  assert.match(cargoSteps[0], /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n?$/);
}

const releaseWorkflow = readFileSync(join(repository, '.github/workflows/release.yml'), 'utf8');
test('Given the release workflow, when inspected, then only the v tag publish step uses the organisation secret', () => {
  checkReleaseWorkflow(releaseWorkflow);
});
for (const location of ['job', 'second step']) {
  test(`Given a token at ${location} scope, when the release workflow is checked, then it fails`, () => {
    const tokenEnv = '        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}';
    assert.ok(releaseWorkflow.includes(tokenEnv), 'publish step token must exist before mutation');
    const withoutToken = releaseWorkflow.replace(tokenEnv, '');
    const misplaced = location === 'job'
      ? withoutToken.replace(/(  publish-crate:[\s\S]*?    env:\n)/, '$1      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')
      : withoutToken + `      - run: true\n${tokenEnv}\n`;
    assert.equal(misplaced.match(/secrets\./g)?.length, 1);
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });
}

// Every program that the gate requires must be installed by the setup or be part of the runner image.
const setup = readFileSync(join(repository, '.github/workflows/gate-setup.sh'), 'utf8');
const installed = {
  gnat: 'gnat', gprbuild: 'gprbuild', gnatcheck: 'alr install gnatcheck',
  gnatformat: 'alr install gnatformat', gnatprove: 'alr install gnatprove',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', gofumpt: 'mvdan.cc/gofumpt@v',
  goimports: 'golang.org/x/tools/cmd/goimports@v', 'golangci-lint': 'golangci-lint/v2/cmd/golangci-lint@v',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v', mh_lint: 'miss_hit==', mh_metric: 'miss_hit==',
  mh_style: 'miss_hit==', mkoctfile: 'liboctave-dev', octave: 'octave', perlcritic: 'libperl-critic-perl',
  java: 'openjdk-22-jdk-headless', javac: 'openjdk-22-jdk-headless', javadoc: 'openjdk-22-jdk-headless',
  perltidy: 'perltidy', R: 'r-base', gfortran: 'gfortran', fpm: 'fpm==', Rscript: 'r-cran-testthat', ruff: 'ruff==', tsc: 'typescript@',
};
for (const [tool, marker] of Object.entries(installed)) {
  test(`Given the tool ${tool}, when the setup is read, then it installs ${marker}`, () => {
    assert.ok(tools.includes(tool), `${tool} must be a tool of the gate`);
    assert.ok(setup.includes(marker), `the setup does not install the tool ${tool} (${marker})`);
  });
}
const image = new Set(['c++', 'cargo', 'cc', 'dotnet', 'g++', 'gcc', 'go', 'node', 'perl', 'podchecker', 'prove', 'python3', 'rustup']);
test('Given every tool of the gate, when the setup is read, then each is installed or in the runner image', () => {
  const missing = tools.filter((tool) => !(tool in installed) && !image.has(tool));
  assert.deepEqual(missing, [], `the setup does not install: ${missing.join(', ')}`);
});

// Exercise Maven publication offline with mocked network and signing.
const mavenWorkflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const mavenCheck = mavenWorkflow.split("python3 - <<'PY_CHECK'\n")[1].split('          PY_CHECK')[0]
  .split('\n').map(line => line.startsWith('          ') ? line.slice(10) : line).join('\n');


const publishCode = mavenWorkflow.split("python3 - <<'PY_PUBLISH'\n")[1].split('          PY_PUBLISH')[0]
  .split('\n').map(line => line.startsWith('          ') ? line.slice(10) : line).join('\n');

function python(source, args = []) {
  const result = spawnSync('python3', ['-I', '-c', source, ...args], {
    encoding: 'utf8', timeout: 5000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

for (const [status, expected] of [[200, 'true'], [404, 'false'], [500, 'error']]) {
  test(`Given Central HTTP ${status}, when checked, then publication state is ${expected}`, () => {
    python(`
import os, tempfile, urllib.request, urllib.error
from pathlib import Path
from unittest.mock import patch
from io import BytesIO
source = ${JSON.stringify(mavenCheck)}
status = ${status}
def response(*args, **kwargs):
    if status != 200:
        raise urllib.error.HTTPError('https://example.invalid', status, 'test', {}, None)
    return BytesIO(b'existing pom')
with tempfile.TemporaryDirectory() as temp:
    output = Path(temp) / 'output'
    import xml.etree.ElementTree as ET
    version = ET.parse('java/pom.xml').getroot().findtext('{http://maven.apache.org/POM/4.0.0}version')
    with patch.dict(os.environ, {'TAG': 'v' + version, 'GITHUB_OUTPUT': str(output)}), patch.object(urllib.request, 'urlopen', response):
        try:
            exec(source, {})
        except urllib.error.HTTPError:
            assert status == 500
        else:
            assert output.read_text() == 'exists=${expected}\\n'
`);
  });
}

test('Given a mismatched tag, when checked, then no network call or publication occurs', () => {
  python(`
import os, urllib.request
from unittest.mock import patch
with patch.dict(os.environ, {'TAG': 'v-wrong'}), patch.object(urllib.request, 'urlopen') as request:
    try:
        exec(${JSON.stringify(mavenCheck)})
    except SystemExit as error:
        assert 'Tag does not match' in str(error)
    else:
        raise AssertionError('mismatched tag accepted')
    request.assert_not_called()
`);
});

test('Given missing publishing secrets, when publishing, then each name has a clear error', () => {
  python(`
import os, runpy
from unittest.mock import patch
module = {"__name__": "publish_test"}
exec(${JSON.stringify(publishCode)}, module)
names = ('CENTRAL_USERNAME', 'CENTRAL_PASSWORD', 'GPG_PRIVATE_KEY', 'GPG_PASSPHRASE')
for missing in names:
    with patch.dict(os.environ, {name: '' if name == missing else 'test-only' for name in names}):
        try:
            module['publish']()
        except SystemExit as error:
            assert missing in str(error)
        else:
            raise AssertionError('accepted missing secret ' + missing)
`);
});

test('Given tested jars, when publishing, then the signed bundle has correct Maven paths and checksums', () => {
  python(`
import os, runpy, tempfile, urllib.request, subprocess, zipfile, io, hashlib
from pathlib import Path
from unittest.mock import patch
module = {"__name__": "publish_test"}
exec(${JSON.stringify(publishCode)}, module)
repository = Path.cwd()
pom = (repository / 'java/pom.xml').read_bytes()
import xml.etree.ElementTree as ET
version = ET.fromstring(pom).findtext('{http://maven.apache.org/POM/4.0.0}version')
stem = 'ricemath-optim-small-' + version
calls = []
def gpg(args, **kwargs):
    assert args[0] == 'gpg'
    if '--detach-sign' in args:
        Path(args[-1] + '.asc').write_bytes(b'test signature')
    return subprocess.CompletedProcess(args, 0)
def upload(request, **kwargs):
    calls.append(request)
    assert request.full_url == 'https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC'
    assert request.get_method() == 'POST'
    assert request.get_header('Authorization').startswith('Bearer ')
    content = request.data.split(b'\\r\\n\\r\\n', 1)[1].rsplit(b'\\r\\n--', 1)[0]
    with zipfile.ZipFile(io.BytesIO(content)) as archive:
        prefix = 'com/ricemath/ricemath-optim-small/' + version + '/'
        assert len(archive.namelist()) == 40
        for suffix in ('.pom', '.jar', '-sources.jar', '-javadoc.jar'):
            name = prefix + stem + suffix
            assert archive.read(name + '.asc') == b'test signature'
            for algorithm in ('md5', 'sha1', 'sha256', 'sha512'):
                assert archive.read(name + '.' + algorithm).decode() == hashlib.new(algorithm, archive.read(name), usedforsecurity=False).hexdigest()
    return io.BytesIO(b'test-deployment')
with tempfile.TemporaryDirectory() as temporary:
    os.chdir(temporary)
    Path('java/target').mkdir(parents=True)
    Path('java/pom.xml').write_bytes(pom)
    for suffix in ('.jar', '-sources.jar', '-javadoc.jar'):
        Path('java/target', stem + suffix).write_bytes(b'test artifact')
    with patch.dict(os.environ, {name: 'test-only' for name in ('CENTRAL_USERNAME', 'CENTRAL_PASSWORD', 'GPG_PRIVATE_KEY', 'GPG_PASSPHRASE')}), patch.object(subprocess, 'run', gpg), patch.object(urllib.request, 'urlopen', upload):
        module['publish']()
    assert len(calls) == 1
`);
});
