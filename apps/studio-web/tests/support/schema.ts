// The leaf key paths of a JSON Schema (the case keys of settings.schema): `a.b`, `*` for a map's values, `[]` for list items.
type SchemaNode = { readonly [k: string]: unknown };

const isObject = (v: unknown): v is SchemaNode => typeof v === 'object' && v !== null && !Array.isArray(v);

/** Every leaf key of a JSON Schema (as settings.schema writes it: properties, additionalProperties maps, items). */
export function schemaLeaves(schema: SchemaNode): Array<{ path: string; node: SchemaNode }> {
  const out: Array<{ path: string; node: SchemaNode }> = [];
  const walk = (node: SchemaNode, at: string[]) => {
    let inner = false;
    const props = node['properties'];
    if (isObject(props)) {
      for (const [k, v] of Object.entries(props)) {
        if (isObject(v)) {
          inner = true;
          walk(v, [...at, k]);
        }
      }
    }
    const ap = node['additionalProperties'];
    if (isObject(ap)) {
      inner = true;
      walk(ap, [...at, '*']);
    }
    const items = node['items'];
    if (isObject(items) && (isObject(items['properties']) || isObject(items['additionalProperties']))) {
      inner = true;
      walk(items, [...at, '[]']);
    }
    if (!inner && at.length > 0) out.push({ path: at.join('.'), node });
  };
  walk(schema, []);
  return out;
}
