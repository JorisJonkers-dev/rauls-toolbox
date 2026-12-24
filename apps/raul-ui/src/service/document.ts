// SPDX-License-Identifier: GPL-3.0-only
/* Reads the document of `raul schema`. It is checked here because no type covers it: the front end may be older than the
   program, and a job may come from a tool that a player added. So a job that cannot be read is left out, and the others stay. */
import type { Described, JobSpec, ParamKind, ParamSpec } from './types'
import { isFields } from './event'

type Fields = Record<string, unknown>
const PLAIN = [
  'text',
  'path',
  'integer',
  'number',
  'switch',
] as const

function isText(x: unknown): x is string {
  return typeof x === 'string'
}
function bad(where: string, wanted: string): never {
  throw new Error(`${where} is not ${wanted}`)
}
function text(x: Fields, name: string, where: string): string {
  const v = x[name]
  return isText(v)
    ? v
    : bad(`${where}.${name}`, 'text')
}
function flag(x: Fields, name: string, where: string): boolean {
  const v = x[name]
  return typeof v === 'boolean'
    ? v
    : bad(`${where}.${name}`, 'true or false')
}
function texts(x: Fields, name: string, where: string): string[] {
  const v = x[name]
  return Array.isArray(v) && v.every(isText)
    ? v
    : bad(`${where}.${name}`, 'a list of texts')
}
function many(x: unknown, where: string): Fields[] {
  return Array.isArray(x) && x.every(isFields)
    ? x
    : bad(where, 'a list of objects')
}
function nameOf(x: Fields): string | null {
  return isText(x.name)
    ? x.name
    : null
}
function kindOf(x: unknown, where: string): ParamKind {
  const plain = PLAIN.find((k) => k === x)
  if (plain) return plain
  return isFields(x) && 'choice' in x
    ? {
        choice: texts(x, 'choice', where),
      }
    : bad(where, 'a kind of parameter it knows')
}
const forWindow = (x: Fields, where: string): boolean => texts(x, 'faces', where).includes('window')

function param(x: Fields, where: string): ParamSpec {
  return {
    name: text(x, 'name', where),
    long: text(x, 'long', where),
    kind: kindOf(x.kind, `${where}.kind`),
    repeated: flag(x, 'repeated', where),
    required: flag(x, 'required', where),
    help: text(x, 'help', where),
    default: x.default ?? null,
  }
}

/* one job with the parameters that the window may pass, or null when the window may not show it */
function job(x: unknown, where: string): JobSpec | null {
  if (!isFields(x)) return bad(where, 'an object')
  const at = nameOf(x) ?? where
  if (!forWindow(x, at)) return null
  return {
    name: text(x, 'name', at),
    path: texts(x, 'path', at),
    summary: text(x, 'summary', at),
    help: text(x, 'help', at),
    changes: flag(x, 'changes', at),
    params: many(x.params, `${at}.params`)
      .filter((p) => forWindow(p, `${at}.params`))
      .map((p) => param(p, `${at}.${nameOf(p) ?? 'params'}`)),
  }
}

/* It fails only when there is no list of jobs at all. A parameter that cannot be read hides its job: without the parameter the
   player would not see all that the job can be told. */
export function readJobs(document: unknown): Described {
  if (!isFields(document)) return bad('the document', 'an object')
  const { jobs } = document
  if (!Array.isArray(jobs)) return bad('jobs', 'a list')
  const read: Described = { jobs: [], unread: [] }
  for (const [i, x] of jobs.entries()) {
    try {
      const spec = job(x, `jobs[${i}]`)
      if (spec) read.jobs.push(spec)
    } catch (error) {
      read.unread.push(String(error instanceof Error
        ? error.message
        : error))
    }
  }
  return read
}
