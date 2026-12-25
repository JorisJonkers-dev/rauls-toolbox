// SPDX-License-Identifier: GPL-3.0-only
/* Numbers and times in words, the same on every page. */

export function plural(n: number, word: string): string {
  return `${n} ${word}${n === 1
    ? ''
    : 's'}`
}
export function sizeOf(bytes: number): string {
  for (const [unit, size] of [
    ['GB', 1e9],
    ['MB', 1e6],
    ['kB', 1e3],
  ] as const) {
    if (bytes >= size) return `${(bytes / size).toFixed(1)} ${unit}`
  }
  return plural(bytes, 'byte')
}
