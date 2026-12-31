import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import Ajv2020 from 'ajv/dist/2020.js';
import { decodePluginJson } from '../contracts/sdk/generated/json.ts';

const root = new URL('../examples/managed-native/', import.meta.url);
const manifest = decodePluginJson(readFileSync(new URL('landrive.plugin.json', root), 'utf8'));
const schema = readFileSync('contracts/managed-native-process-v1.schema.json');
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
assert.equal(sha256(schema), '9796ba5af282b833e318d0e200f6f0147c300c1aaf98a812a51c1b6e2b5b58c4');
const ajv = new Ajv2020({ strictTypes: false });
const validate = ajv.compile(JSON.parse(schema));

function checkExample(example) {
  assert.ok(validate(example), ajv.errorsText(validate.errors));
  const platforms = new Set();
  const entries = new Set();
  for (const target of example.runtime.targets) {
    const platform = target.os + '/' + target.arch;
    assert.ok(!platforms.has(platform), 'duplicate platform');
    assert.ok(!entries.has(target.entry), 'duplicate entry');
    platforms.add(platform);
    entries.add(target.entry);
    // Synthetic payloads only. No executable is read or run.
    const bytes = Buffer.from('fixture:' + target.entry);
    assert.equal(target.byte_length, bytes.length);
    assert.equal(target.sha256, sha256(bytes));
  }
  assert.deepEqual(platforms, new Set(['linux/x86_64', 'windows/x86_64']));
  for (const capability of example.provides) {
    assert.ok(example.features.some(feature => feature.id === capability.feature_id));
    for (const file of [capability.input_schema, capability.output_schema, example.config_schema]) {
      ajv.compile(decodePluginJson(readFileSync(new URL(file, root), 'utf8')));
    }
  }
}

test('native manifest, schemas and synthetic target bytes', () => checkExample(manifest));

for (const [name, change] of [
  ['unsupported architecture', target => { target.arch = 'amd64'; }],
  ['unsafe path', target => { target.entry = '../escape'; }],
  ['wrong length', target => { target.byte_length++; }],
  ['wrong digest', target => { target.sha256 = 'a'.repeat(64); }],
  ['duplicate platform', target => { target.os = 'linux'; }],
  ['duplicate entry', target => { target.entry = manifest.runtime.targets[0].entry; }],
]) {
  test('reject ' + name, () => {
    const example = structuredClone(manifest);
    change(example.runtime.targets[1]);
    assert.throws(() => checkExample(example), assert.AssertionError);
  });
}

// Exercise field agreement only. These inputs carry no signature or admission authority.
function compareRelease({ source, release, github, locks, targets, archive, selected }) {
  const { publisher_id, plugin_id, version } = manifest;
  const lock = locks[plugin_id + '@' + version];
  assert.equal(source.repositoryId, lock.repoId);
  assert.equal(github.repositoryId, source.repositoryId);
  assert.equal(github.ref, release.ref);
  assert.equal(github.commit, release.commit);
  assert.equal(release.publisher_id, publisher_id);
  assert.equal(release.version, version);
  assert.match(release.commit, /^[0-9a-f]{40}$/);
  assert.equal(release.commit, lock.commit);
  assert.match(release.content_hash, /^[0-9a-f]{64}$/);
  assert.equal(release.content_hash, lock.contentHash);

  const target = targets['plugins/' + publisher_id + '/' + plugin_id + '/' + version + '.ldplugin'];
  assert.equal(target.version, version);
  assert.equal(target.platform, selected.os);
  assert.equal(target.architecture, selected.arch);
  assert.equal(target.length, archive.length);
  assert.equal(target.sha256, sha256(archive));
  assert.equal(github.assetDigest, 'sha256:' + target.sha256);
}

for (const selected of manifest.runtime.targets) {
  test('source lock and whole archive agreement for ' + selected.os, () => {
    const archive = Buffer.from('synthetic archive');
    const commit = 'b'.repeat(40);
    const contentHash = sha256('synthetic source tree');
    const ref = 'refs/tags/v1.0.0';
    const release = { publisher_id: 'org.example', version: '1.0.0', ref, commit, content_hash: contentHash };
    const github = { repositoryId: 42, ref, commit, assetDigest: 'sha256:' + sha256(archive) };
    const target = {
      version: '1.0.0', platform: selected.os, architecture: 'x86_64',
      length: archive.length, sha256: sha256(archive),
    };
    const data = {
      source: { repositoryId: 42 }, release, selected, archive,
      locks: { 'org.example.text-size@1.0.0': { repoId: 42, commit, contentHash } },
      targets: { 'plugins/org.example/org.example.text-size/1.0.0.ldplugin': target },
      github,
    };
    compareRelease(data);
    for (const mismatch of [
      { source: { repositoryId: 43 } },
      { release: { ...release, commit: 'c'.repeat(40) } },
      { release: { ...release, content_hash: target.sha256 } },
      { release: { ...release, version: '1.0.1' } },
      { selected: manifest.runtime.targets.find(other => other.os !== selected.os) },
      { archive: Buffer.from('synthetic archivE') },
      { github: { ...github, commit: 'd'.repeat(40) } },
      { github: { ...github, assetDigest: 'sha256:' + selected.sha256 } },
    ]) {
      assert.throws(() => compareRelease({ ...data, ...mismatch }), assert.AssertionError);
    }
  });
}
