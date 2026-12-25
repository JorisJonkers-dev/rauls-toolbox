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
/* A message of the masterlist is written in Markdown. It is shown as text, so its marks go, and a link gives its address. */
export function plainMarkdown(text: string): string {
  return text
    .replace(/!?\[([^[\]]*)\]\(([^()]*)\)/g, (_, words: string, to: string) => `${words} (${to.trim().split(/\s/)[0]})`)
    .replace(/(\*\*|__|`)(\S(?:.*?\S)?)\1/g, '$2')
    .replace(/\s+/g, ' ')
    .trim()
}
