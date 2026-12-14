// Test of the npm page wasm/js/README.md: node --test wasm/tests/readme.mjs
// Checks the section order and the links. Then it builds the package files with wasm/build-npm.sh,
// installs the packed tarball offline into a temporary folder and runs the first Node example there.
// A comment line "// prints: TEXT" in the example gives one line of the expected output.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
const readme = await readFile(join(pkgDir, 'README.md'), 'utf8');
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });

const HEADINGS = [
  '# @ricemath/optim-small, for JavaScript and TypeScript',
  '## Install',
  '## Quick start',
  '## Functions',
  '## Errors',
  '## Number types',
  '## Accuracy',
  '## Release notes',
  '## Help',
  '## Technical notes',
];

/** Heading lines of levels 1 and 2, outside code blocks. @param {string} text */
const headings = (text) => {
  let fenced = false;
  return text.split('\n').filter((line) => {
    if (line.startsWith('```')) fenced = !fenced;
    return !fenced && /^##? /.test(line);
  });
};

/** One message for each line with a bad link or the old repository name. @param {string} text */
const badLines = (text) => text.split('\n').flatMap((line, i) => {
  const targets = [...line.matchAll(/\]\(\s*([^)]*)\)|^\s*\[[^\]]+\]:\s*(\S+)|(?:href|src)="([^"]*)"|(http:\/\/\S+)/g)]
    .map((match) => match[1] ?? match[2] ?? match[3] ?? match[4] ?? '');
  const found = targets.filter((target) => !target.startsWith('https://') && !target.startsWith('#')).map((target) => `bad link "${target}"`);
  if (line.includes('ricemath-optim-small-rust')) found.push('old repository name');
  return found.map((what) => `line ${String(i + 1)}: ${what}: ${line}`);
});

test('Given the npm page, then its sections are in the order of the list', () => {
  assert.deepEqual(headings(readme), HEADINGS);
});

test('Given the npm page, then every link starts with https:// and no line names the old repository', () => {
  assert.deepEqual(badLines(readme), []);
});

test('Given a line with a relative link or the old repository name, then the check names the line', () => {
  const text = 'good [a](https://example.org)\n[b](docs/wasm.md)\nsee ricemath-optim-small-rust';
  assert.deepEqual(badLines(text), [
    'line 2: bad link "docs/wasm.md": [b](docs/wasm.md)',
    'line 3: old repository name: see ricemath-optim-small-rust',
  ]);
});

/** Builds the package, installs the tarball offline in a temporary folder and calls body(folder). @param {(tmp: string) => Promise<void>} body */
const withInstalled = async (body) => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  const tmp = await mkdtemp(join(tmpdir(), 'optim-small-readme-'));
  try {
    const [info] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], pkgDir));
    await writeFile(join(tmp, 'package.json'), '{"name":"readme-check","private":true}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, info.filename)], tmp);
    await body(tmp);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
};

test('Given the installed package, when the Node example and every function example run, then each prints the text of the page', async () => {
  const section = readme.split('\n### Node\n')[1]?.split('\n### ')[0] ?? '';
  const code = /^```js\n([\s\S]*?)^```$/m.exec(section)?.[1];
  assert.ok(code, 'no js code block under "### Node"');
  const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map((match) => match[1]);
  assert.ok(expected.length > 0, 'the example has no "// prints:" comment');
  // Each function section has a js block followed by a text block: its real printed result.
  const prelude = "import { load, OptimSmallError } from '@ricemath/optim-small';\nconst m = await load();\n";
  const cases = [...readme.matchAll(/^### `(\w+)`\n[\s\S]*?^```js\n([\s\S]*?)^```\n\n^```text\n([\s\S]*?)^```$/gm)]
    .map((match) => ({ name: match[1], source: match[2], shown: match[3].trimEnd() }));
  assert.ok(cases.length >= 15, `only ${String(cases.length)} function examples`);
  await withInstalled(async (tmp) => {
    await writeFile(join(tmp, 'example.mjs'), code);
    assert.deepEqual(run(process.execPath, ['example.mjs'], tmp).trimEnd().split('\n'), expected);
    for (const { name, source, shown } of cases) {
      await writeFile(join(tmp, `case-${name}.mjs`), prelude + source);
      assert.equal(run(process.execPath, [`case-${name}.mjs`], tmp).trimEnd(), shown, name);
    }
  });
});

test('Given the public functions of the Rust crate, then each has a section in the page', () => {
  const names = ['bracketMin', 'golden', 'brentMin', 'nelderMead', 'nelderMeadWorkLen', 'powell', 'powellWorkLen',
    'levenbergMarquardt', 'levenbergMarquardtFd', 'lmWorkLen', 'covariance', 'gradientFd', 'jacobianFd', 'choleskyFactor', 'choleskySolve'];
  for (const name of names) {
    const body = readme.split(`\n### \`${name}\`\n`)[1]?.split('\n### ')[0] ?? '';
    for (const label of ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**']) {
      assert.ok(body.includes(label), `${name} has no ${label}`);
    }
  }
});
