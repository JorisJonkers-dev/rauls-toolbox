// SPDX-License-Identifier: GPL-3.0-only
/* The run logs as the page System shows them: the filter in the words of `raul logs`, and a record as a line. */
import type { OutcomeOf } from '../../service'
import type { LogLine } from '../../ui'

type LogRecord = OutcomeOf<'logs'>['records'][number]
export type Least = 'all' | 'warn' | 'error'

/* the characters that mean something in a pattern */
const SPECIAL = /[\\^$.*+?()[\]{}|]/g
/* what is looked for as text, in small or capital letters, as a value of the filter */
function pattern(text: string): string {
  const escaped = text.replace(SPECIAL, '\\$&')
  return JSON.stringify(`(?i)${escaped}`)
}
/* the filter for what the player chose; null for every record */
export function filterOf(least: Least, text: string): string | null {
  const wanted = text.trim()
  const parts = [
    ...least === 'all'
      ? []
      : [`level >= ${least}`],
    ...wanted
      ? [
          `(${[
            'msg',
            'op',
            'mod',
            'tool',
          ].map((key) => `${key} ~ ${pattern(wanted)}`).join(' or ')})`,
        ]
      : [],
  ]
  return parts.join(' and ') || null
}

const LEVEL = { warn: 'warn', error: 'err' } as const
export function lineOf(one: LogRecord): LogLine {
  const at = new Date(one.ts)
  const fields = Object.entries(one.fields ?? {}).map(([key, value]) => `${key}: ${typeof value === 'string'
    ? value
    : JSON.stringify(value)}`)
  return {
    /* a time that cannot be read is shown as it was written */
    tm: Number.isNaN(at.getTime())
      ? one.ts
      : at.toLocaleString([], { dateStyle: 'short', timeStyle: 'medium' }),
    level: one.level === 'warn' || one.level === 'error'
      ? LEVEL[one.level]
      : 'info',
    text: [one.op, one.msg].filter(Boolean).join(': '),
    detail: [
      one.mod && `mod: ${one.mod}`,
      one.tool && `program: ${one.tool}`,
      one.step && `step: ${one.step}`,
      typeof one.exit_code === 'number' && one.exit_code !== 0 && `ended with ${one.exit_code}`,
      one.repeated && one.repeated > 1 && `${one.repeated} times`,
      ...fields,
    ].filter(Boolean).join(' · ') || undefined,
  }
}
