// Generated from the shared bounded plugin JSON decoder.
const fail = (): never => { throw new Error("invalid plugin JSON"); };
function checkJson(raw: string): void {
  let i = 0, nodes = 0;
  const ws = () => { while (i < raw.length && /[ \t\r\n]/.test(raw[i])) i++; };
  const string = (): string => {
    const start = i++;
    while (i < raw.length) {
      if (raw[i] === "\\") { i += 2; continue; }
      if (raw[i++] === '"') return JSON.parse(raw.slice(start, i)) as string;
    }
    return fail();
  };
  const value = (depth: number): void => {
    ws(); if (++nodes > 16384 || depth > 32) return fail();
    if (raw[i] === '"') { string(); return; }
    if (raw[i] === "{" || raw[i] === "[") {
      const map = raw[i++] === "{", end = map ? "}" : "]", seen = new Set<string>();
      ws(); if (raw[i] === end) { i++; return; }
      for (;;) {
        ws();
        if (map) {
          if (raw[i] !== '"') return fail();
          const key = string(); if (seen.has(key)) return fail(); seen.add(key);
          ws(); if (raw[i++] !== ":") return fail();
        }
        value(depth + 1); ws();
        if (raw[i] === end) { i++; return; }
        if (raw[i++] !== ",") return fail();
      }
    }
    const match = /^(?:true|false|null|-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)/.exec(raw.slice(i));
    if (!match || (/^-?[0-9]/u.test(match[0]) && !Number.isFinite(Number(match[0])))) return fail(); i += match[0].length;
  };
  value(0); ws(); if (i !== raw.length) return fail();
}
export function decodePluginJson(raw: string, maximumBytes = 64 * 1024): unknown {
  if (!Number.isInteger(maximumBytes) || maximumBytes < 1 || maximumBytes > 128 * 1024 || typeof raw !== "string" || raw.length > maximumBytes || new TextEncoder().encode(raw).length > maximumBytes) return fail();
  checkJson(raw);
  return JSON.parse(raw) as unknown;
}
