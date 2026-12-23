// Exercise the publishing guards and bundle builder offline; no credentials or network are used.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
const check = workflow.split("python3 - <<'PY_CHECK'\n")[1].split('          PY_CHECK')[0]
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
source = ${JSON.stringify(check)}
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
        exec(${JSON.stringify(check)})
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
module = runpy.run_path('java/publish-central.py')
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
module = runpy.run_path('java/publish-central.py')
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
