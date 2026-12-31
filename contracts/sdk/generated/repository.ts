// Generated from the LanDrive repository contract. Discovery does not imply trust.
export const PLUGINS_REPOSITORY_INDEX = "landrive.repository.json";
import { decodePluginJson } from "./json.ts";
import { validatePluginAssetPath, validatePluginId, validatePluginLocalizedText, type PluginLocalizedText } from "./metadata.ts";
export type { PluginLocalizedText } from "./metadata.ts";
export interface PluginRepositoryGroup { id: string; name: PluginLocalizedText; description: PluginLocalizedText }
export interface PluginRepositoryEntry { plugin_id: string; path: string; groups: string[] }
export interface PluginRepositoryIndex {
  repository_version: 1; repository_id: string; name: PluginLocalizedText;
  description: PluginLocalizedText; groups: PluginRepositoryGroup[]; plugins: PluginRepositoryEntry[];
}
const bytes = (s: string) => new TextEncoder().encode(s).length;
const fail = (): never => { throw new Error("invalid plugin repository index"); };
function object(v: unknown, keys: string[]): Record<string, unknown> {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return fail();
  const o = v as Record<string, unknown>;
  if (Object.keys(o).length !== keys.length || keys.some(k => !Object.hasOwn(o, k))) return fail();
  return o;
}
function id(v: unknown): v is string { return validatePluginId(v); }
function groupId(v: unknown): v is string {
  return typeof v === "string" && v.length <= 63 && /^[a-z](?:[a-z0-9-]*[a-z0-9])?$/.test(v);
}
function localized(v: unknown, max: 128 | 2048): boolean { return validatePluginLocalizedText(v, max); }
function path(v: unknown): boolean { return validatePluginAssetPath(v); }
export function parsePluginRepositoryIndex(raw: string): PluginRepositoryIndex {
  if (typeof raw !== "string" || bytes(raw) > 128 * 1024) return fail();
  let parsed: unknown;
  try { parsed = decodePluginJson(raw, 128 * 1024); } catch { return fail(); }
  const o = object(parsed, ["repository_version", "repository_id", "name", "description", "groups", "plugins"]);
  if (o.repository_version !== 1 || !id(o.repository_id) || !localized(o.name, 128) || !localized(o.description, 2048) ||
      !Array.isArray(o.groups) || o.groups.length > 32 || !Array.isArray(o.plugins) || o.plugins.length < 1 || o.plugins.length > 128) return fail();
  const groups = new Set<string>();
  for (const item of o.groups) {
    const g = object(item, ["id", "name", "description"]);
    if (!groupId(g.id) || groups.has(g.id) || !localized(g.name, 128) || !localized(g.description, 2048)) return fail();
    groups.add(g.id);
  }
  const ids = new Set<string>(), paths = new Set<string>();
  for (const item of o.plugins) {
    const p = object(item, ["plugin_id", "path", "groups"]);
    if (!id(p.plugin_id) || ids.has(p.plugin_id) || typeof p.path !== "string" || !path(p.path) || paths.has(p.path) ||
        !Array.isArray(p.groups) || p.groups.length > 32 || p.groups.some((g: unknown) => typeof g !== "string" || !groups.has(g)) || new Set(p.groups).size !== p.groups.length) return fail();
    ids.add(p.plugin_id); paths.add(p.path);
  }
  return parsed as PluginRepositoryIndex;
}
