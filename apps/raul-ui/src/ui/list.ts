// SPDX-License-Identifier: GPL-3.0-only
/* The state and helpers every filtered list shares: the filter bar, the column header row and the paginator all bind to
   one ListState; the list filters with hit(), sorts with sortRows() and slices with pageSlice(). */
import type { ListState } from './types'

export const PAGE_SIZES = [10, 25, 50, 100] as const

export function newList(d: Partial<ListState> = {}): ListState {
  return {
    q: '',
    f: 'all',
    x: {},
    s: '',
    d: 'asc',
    ...d,
  }
}
/* the text match every list uses */
export function hit(q: string, ...parts: string[]): boolean {
  return !q || parts.join(' ').toLowerCase().includes(q.toLowerCase())
}
/* sort by the column in the state; get maps a column id to the value of a row */
export function sortRows<T>(rows: T[], s: ListState, get: Record<string, (r: T) => string | number>): T[] {
  const g = get[s.s]
  if (!g) return rows
  const m = s.d === 'desc'
    ? -1
    : 1
  return rows.map((r, i) => ({ r, i })).sort((a, b) => {
    const x = g(a.r)
    const y = g(b.r)
    const c = typeof x === 'string' && typeof y === 'string'
      ? x.localeCompare(y)
      : Number(x) - Number(y)
    return c * m || a.i - b.i
  }).map((x) => x.r)
}
/* the rows of one page */
export function pageSlice<T>(rows: T[], page: number, size: number): T[] {
  const pages = Math.max(1, Math.ceil(rows.length / size))
  const p = Math.min(page, pages - 1)
  return rows.slice(p * size, p * size + size)
}
