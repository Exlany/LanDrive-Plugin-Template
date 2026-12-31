// Generated from the LanDrive static SVG icon profile; never inject SVG as markup.
const profile = {"version":1,"namespace":"http://www.w3.org/2000/svg","limits":{"bytes":32768,"nodes":512,"depth":18,"attributes":32,"attribute_bytes":2048,"identifier_bytes":64,"number_absolute":1000000,"intrinsic":4096,"points_values":256,"dash_values":32,"paint_name_bytes":32},"elements":["svg","g","path","rect","circle","ellipse","line","polyline","polygon","title","desc","defs","linearGradient","radialGradient","stop"],"attributes":{"identifier":["id"],"view_box":["viewBox"],"paint":["fill","stroke","color","stop-color"],"number":["width","height","x","y","cx","cy","r","rx","ry","x1","y1","x2","y2","fx","fy","offset","stroke-width","stroke-miterlimit","stroke-dashoffset"],"opacity":["opacity","fill-opacity","stroke-opacity","stop-opacity"],"points":["points"],"dash_array":["stroke-dasharray"],"path":["d"],"enums":{"fill-rule":["nonzero","evenodd"],"clip-rule":["nonzero","evenodd"],"stroke-linecap":["butt","round","square"],"stroke-linejoin":["miter","round","bevel"],"gradientUnits":["userSpaceOnUse","objectBoundingBox"],"spreadMethod":["pad","reflect","repeat"]}},"fixtures":[{"valid":true,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path d=\"M2 2h20v20H2z\"/></svg>"},{"valid":true,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\"><defs><linearGradient id=\"color\"><stop offset=\"0%\" stop-color=\"#123\"/></linearGradient></defs><path fill=\"url(#color)\" d=\"M1 1L2 2\"/><title>Example</title></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><script/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path fill=\"url(#missing)\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"1000000\"/>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" height=\"-1\"/>"},{"valid":false,"svg":"<!DOCTYPE svg [<!ENTITY x 'bad'>]><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"/>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 24 24\"/>"},{"valid":false,"svg":"<?danger value?><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"/>"},{"valid":true,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"5\" fill=\"#abc\"/></svg>"},{"valid":true,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"4096\" height=\"0.5\"/>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" width=\"0\"/>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 4097 24\"/>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><rect x=\"1000001\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path style=\"fill:red\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><image href=\"https://example.invalid/\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path fill=\"url(https://example.invalid/a)\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><g id=\"same\"/><g id=\"same\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><g transform=\"translate(1)\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path fill=\"url(#unknown)\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><g xmlns=\"https://example.invalid\"/></svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\">text outside title</svg>"},{"valid":false,"svg":"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"><path d=\"M0 0\" onclick=\"x\"/></svg>"}],"path_characters":"MmLlHhVvCcSsQqTtAaZzEe.,+-"} as const;
const bytes = (value: string) => new TextEncoder().encode(value).length;
const has = (values: readonly string[], value: string) => values.includes(value);
const numeric = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const number = (value: string): number | null => {
  if (!numeric.test(value)) return null;
  const result = Number(value);
  return Number.isFinite(result) ? result : null;
};
const identifier = (value: string) => bytes(value) <= profile.limits.identifier_bytes && /^[A-Za-z][A-Za-z0-9_-]*$/.test(value);
const split = (value: string) => value.split(/[\t\n\v\f\r ,]+/).filter(Boolean);
function numbers(value: string, max: number, percentage: boolean): boolean {
  const parts = split(value);
  return parts.length > 0 && parts.length <= max && parts.every(part => {
    const n = number(percentage && part.endsWith("%") ? part.slice(0, -1) : part);
    return n !== null && Math.abs(n) <= profile.limits.number_absolute;
  });
}
function intrinsic(value: string): boolean {
  const n = number(value); return n !== null && n > 0 && n <= profile.limits.intrinsic;
}
function viewBox(value: string): boolean {
  const parts = split(value);
  return parts.length === 4 && numbers(value, 4, false) && intrinsic(parts[2]) && intrinsic(parts[3]);
}
function paint(value: string): boolean {
  if (value.startsWith("url(#") && value.endsWith(")")) return identifier(value.slice(5, -1));
  if (value.startsWith("#")) return /^(?:[0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(value.slice(1));
  return value.length > 0 && bytes(value) <= profile.limits.paint_name_bytes && /^[A-Za-z]+$/.test(value);
}
function attribute(name: string, value: string): boolean {
  const a = profile.attributes;
  if (has(a.identifier, name)) return identifier(value);
  if (has(a.view_box, name)) return viewBox(value);
  if (has(a.paint, name)) return paint(value);
  if (has(a.number, name)) return numbers(value, 1, true);
  if (has(a.opacity, name)) { const n = number(value); return n !== null && n >= 0 && n <= 1; }
  if (has(a.points, name)) return numbers(value, profile.limits.points_values, false);
  if (has(a.dash_array, name)) return value === "none" || numbers(value, profile.limits.dash_values, false);
  if (has(a.path, name)) return value.length > 0 && [...value].every(char => /^[0-9\t\n\v\f\r ]$/.test(char) || profile.path_characters.includes(char));
  const enums = a.enums as Record<string, readonly string[]>;
  return Object.hasOwn(enums, name) && has(enums[name], value);
}
/** Validates bounded static icon bytes. This is not package trust or authorization. */
export function validatePluginIconSvg(raw: string): boolean {
  if (typeof raw !== "string" || !raw || bytes(raw) > profile.limits.bytes || raw.includes("<!DOCTYPE")) return false;
  let doc: Document;
  try { doc = new DOMParser().parseFromString(raw, "image/svg+xml"); } catch { return false; }
  const root = doc.documentElement;
  if (doc.doctype || root.localName !== "svg" || root.namespaceURI !== profile.namespace || !root.hasAttribute("viewBox") || !viewBox(root.getAttribute("viewBox")!)) return false;
  const ids = new Set<string>(), gradients = new Set<string>(), references: string[] = [];
  let count = 0;
  function visit(node: Node, depth: number): boolean {
    if (++count > profile.limits.nodes || depth > profile.limits.depth || node.nodeType === Node.PROCESSING_INSTRUCTION_NODE) return false;
    if (node.nodeType === Node.TEXT_NODE || node.nodeType === Node.CDATA_SECTION_NODE) {
      if ((node.nodeValue ?? "").trim() && !(node.parentNode instanceof Element && ["title", "desc"].includes(node.parentNode.localName))) return false;
    } else if (node.nodeType === Node.ELEMENT_NODE) {
      const el = node as Element;
      if (el.namespaceURI !== profile.namespace || !has(profile.elements, el.localName)) return false;
      let countAttributes = 0;
      for (const attr of Array.from(el.attributes)) {
        if (attr.namespaceURI === "http://www.w3.org/2000/xmlns/") { if (attr.value !== profile.namespace) return false; continue; }
        if (++countAttributes > profile.limits.attributes || attr.namespaceURI !== null || bytes(attr.value) > profile.limits.attribute_bytes || !attribute(attr.name, attr.value)) return false;
        if (el === root && (attr.name === "width" || attr.name === "height") && !intrinsic(attr.value)) return false;
        if (attr.name === "id") { if (ids.has(attr.value)) return false; ids.add(attr.value); if (["linearGradient", "radialGradient"].includes(el.localName)) gradients.add(attr.value); }
        if (attr.value.startsWith("url(#") && attr.value.endsWith(")")) references.push(attr.value.slice(5, -1));
      }
    }
    for (const child of Array.from(node.childNodes)) if (!visit(child, depth + 1)) return false;
    return true;
  }
  return visit(doc, 1) && references.every(id => gradients.has(id));
}
