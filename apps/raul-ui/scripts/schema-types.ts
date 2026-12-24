// SPDX-License-Identifier: GPL-3.0-only
/* Turns the document of `raul schema` into TypeScript: an interface for the request and the outcome of each job, the
   events of a run, and JobTypes, which maps the name of a job to its two types. Pure: text in, text out.

   It knows the part of JSON Schema that the Rust side writes. Anything else is an error and not a loose type, so a new
   kind of schema is noticed when the types are made and not when a page reads the wrong thing. */

interface Schema { [key: string]: unknown }

/* words that say something about a value which TypeScript cannot hold */
const NOTES = new Set([
  '$schema',
  '$defs',
  'title',
  'description',
  'default',
  'examples',
  'deprecated',
  'format',
  'pattern',
  'minimum',
  'maximum',
  'exclusiveMinimum',
  'exclusiveMaximum',
  'multipleOf',
  'minLength',
  'maxLength',
  'minItems',
  'maxItems',
  'uniqueItems',
])
const SHAPES = new Set([
  '$ref',
  'const',
  'enum',
  'oneOf',
  'anyOf',
  'allOf',
  'type',
  'properties',
  'required',
  'additionalProperties',
  'items',
  'prefixItems',
])

/* the words that only say something about a value of one type */
const BELONGS = {
  properties: 'object',
  required: 'object',
  additionalProperties: 'object',
  items: 'array',
  prefixItems: 'array',
}

function isSchema(x: unknown): x is Schema {
  return typeof x === 'object' && x !== null && !Array.isArray(x)
}
function list(x: unknown): unknown[] {
  return Array.isArray(x)
    ? x
    : []
}
/* game_find and FoundInstall both become a type name: GameFind, FoundInstall */
export function typeName(name: string): string {
  return name.split(/[^a-z0-9]+/i).filter(Boolean).map((w) => w[0]?.toUpperCase() + w.slice(1)).join('')
}
function quoted(text: string): string {
  return `'${JSON.stringify(text).slice(1, -1).replace(/\\"/g, '"').replace(/'/g, '\\\'')}'`
}
function literal(value: unknown): string {
  return typeof value === 'string'
    ? quoted(value)
    : JSON.stringify(value)
}
function key(name: string): string {
  return /^[a-z_$][\w$]*$/i.test(name)
    ? name
    : quoted(name)
}
function comment(schema: unknown, indent: string): string {
  const text = isSchema(schema) && typeof schema.description === 'string'
    ? schema.description.replace(/\s+/g, ' ').replace(/\*\//g, '*\\/').trim()
    : ''
  return text
    ? `${indent}/** ${text} */\n`
    : ''
}
function union(types: string[]): string {
  return [
    ...new Set(types),
  ].join(' | ')
}
/* a union inside an array or an intersection needs brackets */
function closed(type: string): string {
  return /^[\w$]+$/.test(type) || /^\{[^{}]*\}$/.test(type)
    ? type
    : `(${type})`
}

/* JSON.parse rounds a number above 2^53. A count, a size, a number of milliseconds or an exit code stays far below that. An id, a
   hash, a seed or a set of flags uses all 64 bits, and a wrong digit makes it another one; a time in nanoseconds is above it
   too. The schema does not tell them apart, so the name of the field does. */
const TOO_LARGE = /(?:^|_)(?:ids?|hash(?:es)?|checksums?|seeds?|keys?|flags?|masks?|ns|nanos)(?:\[\])?$/i
function whole(schema: Schema, where: string): string {
  if (/^u?int64$/.test(String(schema.format)) && TOO_LARGE.test(where.replace(/.*\./, ''))) {
    throw new Error(`${where}: a 64-bit number loses digits on the way to the window, send it as text`)
  }
  return 'number'
}

/* the type of one schema; root is the name in front of the names of its $defs, where says which schema it is */
function typeOf(schema: unknown, root: string, where: string, indent: string): string {
  if (schema === true) return 'unknown'
  if (!isSchema(schema)) throw new Error(`${where}: not a schema`)
  const odd = Object.keys(schema).find((k) => !NOTES.has(k) && !SHAPES.has(k))
  if (odd) throw new Error(`${where}: the types cannot hold \`${odd}\``)

  if (typeof schema.$ref === 'string') {
    const name = /^#\/\$defs\/([^/]+)$/.exec(schema.$ref)?.[1]
    if (!name) throw new Error(`${where}: \`${schema.$ref}\` is not one of its own $defs`)
    return root + typeName(name)
  }
  if ('const' in schema) return literal(schema.const)
  if (Array.isArray(schema.enum)) return union(schema.enum.map(literal))

  const parts: string[] = []
  for (const word of ['oneOf', 'anyOf']) {
    const options = list(schema[word])
    if (options.length) parts.push(union(options.map((o, i) => typeOf(o, root, `${where}.${word}[${i}]`, indent))))
  }
  for (const [i, part] of list(schema.allOf).entries()) parts.push(typeOf(part, root, `${where}.allOf[${i}]`, indent))
  const names = typeof schema.type === 'string'
    ? [schema.type]
    : list(schema.type).map(String)
  for (const [word, type] of Object.entries(BELONGS)) {
    if (word in schema && !names.includes(type)) throw new Error(`${where}: it has \`${word}\` and no type \`${type}\``)
  }
  /* `type: object` next to a oneOf only repeats what the options say */
  if (names.length && !(parts.length && !schema.properties)) {
    parts.push(union(names.map((n) => plain(n, schema, root, where, indent))))
  }
  return parts.length > 1
    ? parts.map(closed).join(' & ')
    : parts[0] ?? 'unknown'
}

function plain(name: string, schema: Schema, root: string, where: string, indent: string): string {
  switch (name) {
    case 'null':
    case 'boolean':
    case 'string':
      return name
    case 'integer':
      return whole(schema, where)
    case 'number':
      return name
    case 'array': {
      const fixed = list(schema.prefixItems)
      if (fixed.length && !(schema.minItems === fixed.length && schema.maxItems === fixed.length)) {
        throw new Error(`${where}: the types can only hold a list that is as long as its first items`)
      }
      if (fixed.length) return `[${fixed.map((s, i) => typeOf(s, root, `${where}[${i}]`, indent)).join(', ')}]`
      return schema.items === undefined
        ? 'unknown[]'
        : `${closed(typeOf(schema.items, root, `${where}[]`, indent))}[]`
    }
    case 'object': {
      const more = schema.additionalProperties
      if (isSchema(schema.properties)) return fields(schema, root, where, indent)
      if (more === false) return 'Record<string, never>'
      return `Record<string, ${more === undefined
        ? 'unknown'
        : typeOf(more, root, `${where}{}`, indent)}>`
    }
    default:
      throw new Error(`${where}: there is no type \`${name}\``)
  }
}

function fields(schema: Schema, root: string, where: string, indent: string): string {
  const required = new Set(list(schema.required))
  const inner = `${indent}  `
  const lines = Object.entries(isSchema(schema.properties)
    ? schema.properties
    : {}).map(([name, field]) => {
    const type = typeOf(field, root, `${where}.${name}`, inner)
    return `${comment(field, inner)}${inner}${key(name)}${required.has(name)
      ? ''
      : '?'}: ${type}\n`
  })
  const more = schema.additionalProperties
  if (more !== undefined && more !== false) lines.push(`${inner}[key: string]: unknown\n`)
  return lines.length
    ? `{\n${lines.join('')}${indent}}`
    : 'Record<string, never>'
}

function declare(name: string, schema: unknown, root: string, taken: Set<string>): string {
  if (!/^[a-z]\w*$/i.test(name)) throw new Error(`\`${name}\` cannot be the name of a type`)
  if (taken.has(name)) throw new Error(`\`${name}\` is the name of two types`)
  taken.add(name)
  const type = typeOf(schema, root, name, '')
  return `${comment(schema, '')}export ${type.startsWith('{\n') && !type.includes('\n} ')
    ? `interface ${name} ${type}`
    : `type ${name} = ${type}`}\n`
}

/* the type called name, after the types of its $defs, whose names start with it: two jobs may both have a `Findings` */
function withDefs(name: string, schema: unknown, taken: Set<string>): string[] {
  const defs = isSchema(schema) && isSchema(schema.$defs)
    ? Object.entries(schema.$defs)
    : []
  return [
    ...defs.map(([def, s]) => declare(name + typeName(def), s, name, taken)),
    declare(name, schema, name, taken),
  ]
}

export function typesOf(document: unknown): string {
  if (!isSchema(document) || !Array.isArray(document.jobs)) throw new Error('this is not what `raul schema` prints')
  const out: string[] = []
  const taken = new Set(['JobTypes'])
  const map: string[] = []
  for (const job of document.jobs) {
    if (!isSchema(job) || typeof job.name !== 'string') throw new Error('a job has no name')
    const base = typeName(job.name)
    out.push(...withDefs(`${base}Request`, job.request_schema, taken), ...withDefs(`${base}Outcome`, job.outcome_schema, taken))
    map.push(`  ${key(job.name)}: { request: ${base}Request; outcome: ${base}Outcome }\n`)
  }
  out.push(...withDefs('RunEvent', document.run_event, taken))
  out.push(`/** The request and the outcome of each job that this build knows, by the name of the job. */\nexport interface JobTypes {\n${map.join('')}}\n`)
  return [
    '// SPDX-License-Identifier: GPL-3.0-only\n/* Generated from jobs.json by `pnpm types`. Do not edit. */\n',
    ...out,
  ].join('\n')
}
