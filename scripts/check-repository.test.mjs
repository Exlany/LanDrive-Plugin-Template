import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, cpSync, readFileSync, writeFileSync, rmSync, symlinkSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { checkRepository } from './check-repository.mjs';
const rev = '1'.repeat(40), source = process.cwd();
function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'landrive-source-fixture-')); t.after(() => rmSync(dir, { recursive: true, force: true }));
  cpSync(join(source, 'contracts/sdk'), join(dir, 'contracts/sdk'), { recursive: true });
  mkdirSync(join(dir, 'plugins'));
  for (const name of ['title-normalizer','text-tools']) {
    cpSync(join(source, 'plugins', name), join(dir, 'plugins', name), { recursive: true });
    const path = join(dir, 'plugins', name, 'Cargo.toml');
    let cargo = readFileSync(path, 'utf8');
    for (const part of ['sdk','testkit']) cargo = cargo.replace(new RegExp(`^(landrive-plugin-${part}\\s*=\\s*)\\{[^\\n]*\\}`, 'm'), `$1{ git = "https://github.com/Exlany/LanDrive.git", rev = "${rev}", version = "=0.1.0" }`);
    writeFileSync(path, cargo);
  }
  const index = JSON.parse(readFileSync(join(source,'landrive.repository.json'),'utf8')); index.plugins = index.plugins.slice(0,2); writeFileSync(join(dir,'landrive.repository.json'), JSON.stringify(index));
  const files = ['generated/json.ts','generated/metadata.ts','generated/repository.ts','generated/permissions.ts','generated/icon.ts','manifest-v1.schema.json','descriptor-v1.schema.json','repository-v1.schema.json','requested-permissions-v1.schema.json','svg-icon-profile-v1.json'].map(p => `contracts/sdk/${p}`);
  const contracts = Object.fromEntries(files.map(p => [p, createHash('sha256').update(readFileSync(join(dir,p))).digest('hex')]));
  writeFileSync(join(dir,'sdk-source.json'), JSON.stringify({ repository:'https://github.com/Exlany/LanDrive.git', revision:rev, version:'0.1.0', contracts }));
  return dir;
}
function mutate(dir, path, edit) { const p=join(dir,path), data=JSON.parse(readFileSync(p,'utf8')); edit(data); writeFileSync(p,JSON.stringify(data)); }
test('two synthetic source plugins pass without components', async t => { const dir=fixture(t); assert.deepEqual(await checkRepository(dir), {source_checked:true,sdk_revision:rev,plugins:2,component_checked:false,abi_checked:false,installed:false,executed:false}); });
test('duplicate index and identity mismatch reject', async t => { const dir=fixture(t); mutate(dir,'landrive.repository.json',x => x.plugins.push(x.plugins[0])); await assert.rejects(checkRepository(dir)); });
for (const [name, edit] of [['identity',m => {m.plugin_id='org.example.other';}],['metadata',m => {delete m.metadata;}],['permissions',m => {delete m.permissions;}],['icon path',m => {m.metadata.icon.path='../escape.svg';}]]) test(`${name} rejected`, async t => { const dir=fixture(t); mutate(dir,'plugins/title-normalizer/landrive.plugin.json',edit); await assert.rejects(checkRepository(dir)); });
test('malformed SVG and symlink rejected', async t => { const dir=fixture(t), icon=join(dir,'plugins/title-normalizer/assets/icon.svg'); writeFileSync(icon,'<svg><script/></svg>'); await assert.rejects(checkRepository(dir)); rmSync(icon); symlinkSync('/etc/passwd',icon); await assert.rejects(checkRepository(dir)); });
test('SDK contract mismatch rejected', async t => { const dir=fixture(t); writeFileSync(join(dir,'contracts/sdk/generated/icon.ts'),'changed'); await assert.rejects(checkRepository(dir)); });
test('local schema closure is resolved and external references are refused', async t => {
  const dir=fixture(t), p=join(dir,'plugins/title-normalizer/schemas/input.json');
  writeFileSync(p,JSON.stringify({type:'object',properties:{title:{$ref:'common.json#/$defs/title'}}}));
  writeFileSync(join(dir,'plugins/title-normalizer/schemas/common.json'),JSON.stringify({$defs:{title:{type:'string'}}}));
  assert.equal((await checkRepository(dir)).source_checked,true);
  writeFileSync(p,JSON.stringify({$ref:'https://example.invalid/schema'})); await assert.rejects(checkRepository(dir));
});
test('duplicate JSON and SDK revision mismatch are refused', async t => {
  const dir=fixture(t), p=join(dir,'plugins/title-normalizer/landrive.plugin.json');
  const original=readFileSync(p,'utf8'); writeFileSync(p,original.replace('{','{"manifest_version":1,')); await assert.rejects(checkRepository(dir));
  writeFileSync(p,original); const cargo=join(dir,'plugins/title-normalizer/Cargo.toml'); writeFileSync(cargo,readFileSync(cargo,'utf8').replace(rev,'2'.repeat(40))); await assert.rejects(checkRepository(dir));
});

test('source inspection neither writes nor needs fetch', async t => {
  const dir=fixture(t), p=join(dir,'plugins/title-normalizer/landrive.plugin.json');
  const before=readFileSync(p); const fetchOriginal=globalThis.fetch; globalThis.fetch=() => { throw new Error('unexpected network access'); };
  try { await checkRepository(dir); assert.deepEqual(readFileSync(p),before); } finally { globalThis.fetch=fetchOriginal; }
});

test('manifest and repository index enforce their distinct byte limits', async t => {
  const dir = fixture(t);
  for (const [path, limit] of [['plugins/title-normalizer/landrive.plugin.json', 64 * 1024], ['landrive.repository.json', 128 * 1024]]) {
    const file = join(dir, path), original = readFileSync(file);
    writeFileSync(file, Buffer.concat([original, Buffer.alloc(limit + 1 - original.length, 32)]));
    await assert.rejects(checkRepository(dir), /file missing or too large/);
    writeFileSync(file, original);
  }
});

test('special files are refused before opening', async t => {
  if (process.platform === 'win32') return t.skip('FIFO fixture requires POSIX');
  const { execFileSync } = await import('node:child_process');
  const dir = fixture(t), path = join(dir, 'plugins/title-normalizer/README.md');
  rmSync(path); execFileSync('mkfifo', [path]);
  await assert.rejects(checkRepository(dir), /file missing or too large/);
});

test('schema strictness rejects unknown keywords', async t => {
  const dir = fixture(t), path = join(dir, 'plugins/title-normalizer/schemas/input.json');
  writeFileSync(path, JSON.stringify({type:'object', unknown_typo:true}));
  await assert.rejects(checkRepository(dir), /unknown keyword/);
});

test('Cargo TOML permits multiline tables but rejects misleading and unpinned dependencies', async t => {
  const dir = fixture(t), path = join(dir, 'plugins/title-normalizer/Cargo.toml');
  const original = readFileSync(path, 'utf8');
  let cargo = original.replace(/^landrive-plugin-sdk\s*=.*\n/m, '').replace(/^landrive-plugin-testkit\s*=.*\n/m, '');
  cargo += `\n[dependencies.landrive-plugin-sdk]\ngit = "https://github.com/Exlany/LanDrive.git"\nrev = "${rev}"\nversion = "=0.1.0"\n[dev-dependencies.landrive-plugin-testkit]\ngit = "https://github.com/Exlany/LanDrive.git"\nrev = "${rev}"\nversion = "=0.1.0"\n`;
  writeFileSync(path, cargo);
  assert.equal((await checkRepository(dir)).source_checked, true);
  for (const invalid of [
    cargo.replace(`rev = "${rev}"`, `rev = "${'2'.repeat(40)}" # ${rev}`),
    cargo.replace('version = "=0.1.0"', 'version = "0.1.0"'),
    cargo.replace('[dependencies.landrive-plugin-sdk]', '[dependencies.landrive-plugin-sdk]\npath = "../local"'),
    `${cargo}\n[target.'cfg(unix)'.dependencies.landrive-plugin-sdk]\npath = "../local"\n`,
    `${cargo}\n[target.'cfg(unix)'.dependencies.renamed]\npackage = "landrive-plugin-sdk"\npath = "../local"\n`,
    original.replace(`rev = "${rev}"`, `rev = "${rev}" #`, 1).replace(`git = "https://github.com/Exlany/LanDrive.git"`, `git = "https://example.invalid" # git = "https://github.com/Exlany/LanDrive.git"`),
  ]) {
    writeFileSync(path, invalid);
    await assert.rejects(checkRepository(dir));
  }
});
