// SPDX-License-Identifier: GPL-3.0-only
/* The attention dot of a tab: the worst severity of the notes that point at it, with the reasons as its title. Call after tick(). */
import { G } from '../made-up'

export function tabDot(tab: string): { sev: 'warn' | 'err'; why: string } | undefined {
  const list = G.NOTES().filter((n) => n.tab === tab)
  if (!list.length) return undefined
  const sev = list.some((n) => n.sev === 'err')
    ? 'err'
    : 'warn'
  const n = list.length
  const noun = sev === 'err'
    ? (n === 1
        ? 'problem'
        : 'problems')
    : (n === 1
        ? 'warning'
        : 'warnings')
  return { sev, why: `${n} ${noun}: ${list.map((x) => x.text).join('; ')}` }
}
