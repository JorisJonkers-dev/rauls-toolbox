// SPDX-License-Identifier: GPL-3.0-only
/* The form of a job, made from its description only, so it works for a job that this build has never heard of. A field holds what
   the player typed, as text; requestOf() turns the fields into a request or says what is wrong with them. */
import type { JobSpec, ParamSpec } from './types'

/** What a field holds: the texts of a value or a list of values, or a switch. */
export type FieldValue = string[] | boolean
export type FormValues = Record<string, FieldValue>
/** What is wrong with the fields, by the name of the parameter and the row of the value; a single value is row 0. */
export type Wrong = Record<string, Record<number, string>>

function textOf(x: unknown): string {
  return x === null || x === undefined
    ? ''
    : String(x)
}

/* a new form: each field holds what the job takes by itself */
export function blankForm(spec: JobSpec): FormValues {
  return Object.fromEntries(spec.params.map((p): [string, FieldValue] => {
    if (p.kind === 'switch') return [p.name, p.default === true]
    if (Array.isArray(p.default)) {
      return [
        p.name,
        p.default.map(textOf),
      ]
    }
    return [
      p.name,
      p.default === null
        ? []
        : [
            textOf(p.default),
          ],
    ]
  }))
}

/* the texts of a field that are drawn: a list always has one empty field at its end, to type the next value in */
export function shownTexts(p: ParamSpec, value: FieldValue | undefined): string[] {
  const texts = Array.isArray(value)
    ? value
    : []
  if (!p.repeated) return [texts[0] ?? '']
  return texts.at(-1) === ''
    ? texts
    : [...texts, '']
}

/* the words of a choice, '' for none: a list may always end, and one value only when the job does not take one by itself */
export function wordsOf(p: ParamSpec): string[] | null {
  if (typeof p.kind !== 'object') return null
  return p.repeated || p.default === null
    ? ['', ...p.kind.choice]
    : p.kind.choice
}

/* the value of one text, or what it must be. A text and a path are sent as they were typed: a folder may end in a space. */
function valueOf(p: ParamSpec, typed: string): { value: string | number } | { wrong: string } {
  const text = typed.trim()
  if (typeof p.kind === 'object') {
    return p.kind.choice.includes(text)
      ? { value: text }
      : { wrong: `Must be one of ${p.kind.choice.join(', ')}` }
  }
  if (p.kind === 'integer') {
    return /^-?\d+$/.test(text) && Number.isSafeInteger(Number(text))
      ? {
          value: Number(text),
        }
      : { wrong: 'Must be a whole number' }
  }
  if (p.kind === 'number') {
    return Number.isFinite(Number(text))
      ? {
          value: Number(text),
        }
      : { wrong: 'Must be a number' }
  }
  return { value: typed }
}

/* the request that the fields make, and what is wrong with them. An empty field is left out, so the job takes its own value. */
export function requestOf(spec: JobSpec, values: FormValues): { request: Record<string, unknown>; wrong: Wrong } {
  const request: Record<string, unknown> = {}
  const wrong: Wrong = {}
  for (const p of spec.params) {
    const field = values[p.name]
    if (p.kind === 'switch') {
      if (field === true || p.required || (field === false && p.default === true)) request[p.name] = field === true
      continue
    }
    const good: (string | number)[] = []
    const rows: Record<number, string> = {}
    for (const [row, typed] of (Array.isArray(field)
      ? field
      : []).entries()) {
      if (!typed.trim()) continue
      const read = valueOf(p, typed)
      if ('wrong' in read) rows[row] = read.wrong
      else good.push(read.value)
    }
    if (Object.keys(rows).length) {
      wrong[p.name] = rows
    } else if (good.length) {
      request[p.name] = p.repeated
        ? good
        : good[0]
    } else if (p.required) {
      wrong[p.name] = { 0: 'Required' }
    }
  }
  return { request, wrong }
}

/* the label of a field: the option in words, `fail-on` is Fail on */
export function labelOf(p: ParamSpec): string {
  const words = p.long.replace(/-/g, ' ')
  return words.charAt(0).toUpperCase() + words.slice(1)
}
/* the help of a job or a parameter without the marks for code: they are written for the command line and the documents */
export function plainText(help: string): string {
  return help.replace(/`/g, '')
}
