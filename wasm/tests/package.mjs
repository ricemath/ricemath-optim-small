// Test of the npm package @ricemath/optim-small: node --test wasm/tests/package.mjs
// Builds the package files with wasm/build-npm.sh, packs wasm/js with npm pack, installs the tarball
// offline into a temporary folder, imports the package from there and replays recorded results of the
// native library (the fixture_results example of the wasm crate) through load() and load(bytes).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const COPIED = ['optim-small.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

/** @param {string} field comma-separated hex bit patterns, or "-" */
const numbers = (field) => (field === '-' ? [] : field.split(',').map((hex) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}));
/** @param {number} value */
const bits = (value) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};

let tmp = '';
let packed = /** @type {string[]} */ ([]);
let installed = '';

before(async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  tmp = await mkdtemp(join(tmpdir(), 'optim-small-npm-'));
  const [info] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
  packed = info.files.map((/** @type {{ path: string }} */ f) => f.path).sort();
  await writeFile(join(tmp, 'package.json'), '{"name":"package-check","private":true}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, info.filename)], tmp);
  installed = join(tmp, 'node_modules', '@ricemath', 'optim-small');
  // A module inside the folder, so that the bare name resolves through the installed "exports" map.
  await writeFile(join(tmp, 'entry.mjs'), "export * from '@ricemath/optim-small';\n");
});

after(async () => {
  if (tmp) await rm(tmp, { recursive: true, force: true });
});

test('Given build-npm.sh ran, then the copied files are in wasm/js and git-ignored', () => {
  for (const file of COPIED) {
    const path = join('wasm', 'js', file);
    assert.equal(run('git', ['check-ignore', path], root).trim(), path);
  }
});

test('Given package.json, then it is public, has the crate version and lists the package files', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  assert.equal(pkg.name, '@ricemath/optim-small');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  assert.deepEqual([...pkg.files].sort(), ['optim-small.js', 'optim-small.d.ts', 'optim-small-forms.js', 'optim-small-forms.d.ts', 'README.md', ...COPIED].sort());
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('Given package.json and the root Cargo.toml, then the repository fields name the same repository', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repository, 'field "repository" is missing in the root Cargo.toml');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'field "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repository), 'field "homepage" must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repository), 'field "bugs.url" must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field "keywords" must be a non-empty list');
});

test('Given package.json and the root Cargo.toml, then "version" equals the Cargo.toml version', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, /^version = "([^"]+)"/m.exec(cargo)?.[1], 'field "version" must equal the Cargo.toml version');
});

test('Given npm pack, then the tarball holds the .wasm file and no file outside "files"', async () => {
  const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
  assert.ok(packed.includes('optim-small.wasm'), `packed: ${packed.join(', ')}`);
  assert.deepEqual(packed, [...pkg.files, 'package.json'].sort());
});

test('Given the packed tarball, then no packed file names ricemath-optim-small-rust', async () => {
  for (const file of packed) {
    const text = await readFile(join(installed, file), 'latin1');
    assert.ok(!text.includes('ricemath-optim-small-rust'), `packed file "${file}" names ricemath-optim-small-rust`);
  }
});

test('Given the installed tarball, when load() and load(bytes) run, then recorded results replay bit for bit', async () => {
  const pkg = await import(pathToFileURL(join(tmp, 'entry.mjs')).href);
  const fromFile = await pkg.load();
  const fromBytes = await pkg.load(await readFile(join(installed, 'optim-small.wasm')));
  const path = process.env.RICEMATH_OPTIM_SMALL_RESULTS;
  const text = path
    ? await readFile(path, 'utf8')
    : run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-optim-small-wasm', '--example', 'fixture_results'], root);
  // Recorded rows of choleskySolve (wrapper table index 4): n, then the length and values of l, then b.
  const rows = text.split(/\r?\n/).map((line) => line.split('\t'))
    .filter((r) => r[0] === 'R' && r[1] === 'f64' && r[2] === '4' && r[6] === '0');
  assert.ok(rows.length > 0, 'no recorded choleskySolve rows');
  for (const m of [fromFile, fromBytes]) {
    assert.equal(typeof m.version, 'string');
    for (const row of rows) {
      const args = numbers(row[4] ?? '-');
      const [n = 0, len = 0] = args;
      const got = m.f64.choleskySolve(n, args.slice(2, 2 + len), args.slice(2 + len));
      assert.deepEqual(got.map(bits), (row[5] ?? '-').split(','), row[3]);
    }
  }
});
