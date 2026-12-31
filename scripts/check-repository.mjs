import { createHash } from 'node:crypto';
import { readSync, lstatSync, openSync, closeSync, fstatSync, constants } from 'node:fs';
import { resolve, relative, sep, posix } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import Ajv2020 from 'ajv/dist/2020.js';
import { JSDOM } from 'jsdom';
import { parse as parseToml } from 'smol-toml';

const contractFiles = ['generated/json.ts','generated/metadata.ts','generated/repository.ts','generated/permissions.ts','generated/icon.ts','manifest-v1.schema.json','descriptor-v1.schema.json','repository-v1.schema.json','requested-permissions-v1.schema.json','svg-icon-profile-v1.json'].map(x => `contracts/sdk/${x}`);
const fail = message => { throw new Error(message); };
const decoder = new TextDecoder('utf-8', { fatal: true });
function safeFile(root, rel, limit) {
  if (typeof rel !== 'string' || !rel || rel.includes('\\') || rel.startsWith('/') || rel.split('/').some(x => !x || x === '.' || x === '..')) fail('invalid relative path');
  const base = resolve(root), path = resolve(base, rel);
  if (relative(base, path).startsWith('..' + sep) || path === base) fail('invalid relative path');
  // Source inspection rejects known symlinks and special files; pathname
  // components can still race without kernel openat-style directory handles.
  let current = base;
  const parts = rel.split('/');
  for (const [index, part] of parts.entries()) {
    current = resolve(current, part);
    const stat = lstatSync(current);
    if (stat.isSymbolicLink()) fail('symbolic link rejected');
    if (index < parts.length - 1 ? !stat.isDirectory() : !stat.isFile()) fail('file missing or too large');
  }
  const fd = openSync(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0));
  try {
    const stat = fstatSync(fd);
    if (!stat.isFile() || stat.size > limit) fail('file missing or too large');
    const bytes = Buffer.alloc(limit + 1);
    let length = 0;
    while (length < bytes.length) {
      const count = readSync(fd, bytes, length, bytes.length - length, null);
      if (count === 0) break;
      length += count;
    }
    if (length > limit) fail('file missing or too large');
    return bytes.subarray(0, length);
  } finally { closeSync(fd); }
}
const string = (root, path, max = 65536) => decoder.decode(safeFile(root, path, max));
const sha = b => createHash('sha256').update(b).digest('hex');
function schemaRefs(value, refs = []) {
  if (!value || typeof value !== 'object') return refs;
  for (const [key, child] of Object.entries(value)) {
    if (key === '$id') fail('schema identifiers are not supported');
    if (key === '$ref' || key === '$dynamicRef') {
      if (typeof child !== 'string' || /^(?:[a-z][a-z0-9+.-]*:|\/\/|\/)/i.test(child) || child.includes('\\')) fail('external schema reference rejected');
      const path = child.split('#', 1)[0];
      if (path) refs.push(path);
    }
    schemaRefs(child, refs);
  }
  return refs;
}
/** Validate indexed source only; does not build, execute, install or grant trust. */
export async function checkRepository(root) {
  root = resolve(root);
  // Load only the bundled generated SDK after the pin has verified its bytes.
  let pin;
  try { pin = JSON.parse(string(root, 'sdk-source.json')); } catch { fail('SDK source pin missing or invalid'); }
  if (!pin || Object.keys(pin).sort().join(',') !== 'contracts,repository,revision,version' || pin.repository !== 'https://github.com/Exlany/LanDrive.git' || !/^[0-9a-f]{40}$/.test(pin.revision) || /^0+$/.test(pin.revision) || pin.version !== '0.1.0' || !pin.contracts || typeof pin.contracts !== 'object' || Array.isArray(pin.contracts) || Object.keys(pin.contracts).sort().join('\n') !== [...contractFiles].sort().join('\n')) fail('SDK source pin invalid');
  for (const path of contractFiles) if (!/^[0-9a-f]{64}$/.test(pin.contracts[path]) || sha(safeFile(root, path, 1024 * 1024)) !== pin.contracts[path]) fail('SDK contract digest mismatch');
  const generated = name => import(pathToFileURL(resolve(root, `contracts/sdk/generated/${name}.ts`)).href);
  const [{ decodePluginJson }, { parsePluginRepositoryIndex }, { pluginDescriptorFromManifest }, { parsePluginRequestedPermissions }, { validatePluginIconSvg }] = await Promise.all(['json','repository','metadata','permissions','icon'].map(generated));
  const dom = new JSDOM('');
  const old = [globalThis.DOMParser, globalThis.Node, globalThis.Element];
  [globalThis.DOMParser, globalThis.Node, globalThis.Element] = [dom.window.DOMParser, dom.window.Node, dom.window.Element];
  try {
    decodePluginJson(string(root, 'sdk-source.json'));
    const index = parsePluginRepositoryIndex(string(root, 'landrive.repository.json', 128 * 1024));
    const ajv = new Ajv2020({ strictSchema: true, strictTypes: false, allErrors: false });
    const manifestSchema = decodePluginJson(string(root, 'contracts/sdk/manifest-v1.schema.json', 128 * 1024), 128 * 1024);
    const validateManifest = ajv.compile(manifestSchema);
    for (const entry of index.plugins) {
      const prefix = entry.path;
      const manifest = decodePluginJson(string(root, `${prefix}/landrive.plugin.json`, 64 * 1024), 64 * 1024);
      if (!validateManifest(manifest)) fail('manifest schema rejected');
      const descriptor = pluginDescriptorFromManifest(manifest);
      if (descriptor.plugin_id !== entry.plugin_id) fail('plugin identity mismatch');
      parsePluginRequestedPermissions(manifest.permissions);
      if (!validatePluginIconSvg(string(root, `${prefix}/${descriptor.metadata.icon.path}`, 32768))) fail('plugin icon rejected');
      for (const file of ['README.md','BUILD.md','LICENSE']) string(root, `${prefix}/${file}`, 256 * 1024);
      const cargo = parseToml(string(root, `${prefix}/Cargo.toml`, 256 * 1024));
      for (const [table, name] of [['dependencies', 'landrive-plugin-sdk'], ['dev-dependencies', 'landrive-plugin-testkit']]) {
        const dependency = cargo[table]?.[name];
        if (!dependency || typeof dependency !== 'object' || Array.isArray(dependency) ||
            dependency.git !== pin.repository || dependency.rev !== pin.revision ||
            dependency.version !== `=${pin.version}` || Object.hasOwn(dependency, 'path')) fail('SDK dependency pin mismatch');
      }
      const inspectDependencies = value => {
        if (!value || typeof value !== 'object') return;
        for (const [key, child] of Object.entries(value)) {
          if (key === 'landrive-plugin-sdk' || key === 'landrive-plugin-testkit' ||
              (child && typeof child === 'object' && ['landrive-plugin-sdk', 'landrive-plugin-testkit'].includes(child.package))) {
            if (!child || typeof child !== 'object' || Array.isArray(child) ||
                child.git !== pin.repository || child.rev !== pin.revision ||
                child.version !== `=${pin.version}` || Object.hasOwn(child, 'path')) fail('SDK dependency pin mismatch');
          } else inspectDependencies(child);
        }
      };
      for (const table of ['dependencies', 'dev-dependencies', 'build-dependencies', 'target', 'workspace']) inspectDependencies(cargo[table]);
      const schemas = new Set([manifest.config_schema, ...manifest.provides.flatMap(p => [p.input_schema, p.output_schema])]);
      const schemaAjv = new Ajv2020({ strictSchema: true, strictTypes: false, allErrors: false });
      const loaded = new Set();
      const load = file => {
        if (loaded.has(file)) return;
        if (loaded.size >= 64) fail('schema closure too large');
        loaded.add(file);
        const schema = decodePluginJson(string(root, `${prefix}/${file}`, 65536));
        for (const ref of schemaRefs(schema)) {
          if (ref.includes('?') || ref.includes('%')) fail('invalid schema reference');
          const target = posix.normalize(posix.join(posix.dirname(file), ref));
          if (target === '..' || target.startsWith('../')) fail('invalid schema reference');
          load(target);
        }
        schemaAjv.addSchema(schema, `https://local.invalid/${file}`);
      };
      for (const file of schemas) load(file);
      for (const file of schemas) schemaAjv.getSchema(`https://local.invalid/${file}`) ?? fail('schema compilation failed');
    }
    return { source_checked: true, sdk_revision: pin.revision, plugins: index.plugins.length, component_checked: false, abi_checked: false, installed: false, executed: false };
  } finally { [globalThis.DOMParser, globalThis.Node, globalThis.Element] = old; dom.window.close(); }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try { console.log(JSON.stringify(await checkRepository(process.cwd()))); }
  catch (error) { console.error(`Source check failed: ${error instanceof Error && /^(SDK|manifest|plugin|symbolic|invalid relative|file |external schema|schema identifiers)/.test(error.message) ? error.message : 'invalid or inaccessible source'}`); process.exitCode = 1; }
}
