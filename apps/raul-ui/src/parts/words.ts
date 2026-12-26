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
    if (bytes >= size) {
      return `${(bytes / size).toFixed(bytes < 100 * size
        ? 1
        : 0)} ${unit}`
    }
  }
  return plural(bytes, 'byte')
}
/* a time in seconds since 1970, as a date and a time of day */
export function dateOf(seconds: number): string {
  return new Date(seconds * 1000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })
}
/* how long something takes, roughly: nobody can say it to the second */
export function lengthOf(seconds: number): string {
  if (seconds < 90) return 'about a minute'
  return seconds < 5400
    ? `about ${Math.round(seconds / 60)} minutes`
    : `about ${plural(Math.round(seconds / 3600), 'hour')}`
}
/* how long something took, from milliseconds */
export function secondsOf(ms: number): string {
  const seconds = Math.max(1, Math.round(ms / 1000))
  return seconds < 60
    ? `${seconds} s`
    : `${Math.floor(seconds / 60)} min ${seconds % 60} s`
}
/* A message of the masterlist is written in Markdown. It is shown as text, so its marks go, and a link gives its address. */
export function plainMarkdown(text: string): string {
  return text
    .replace(/!?\[([^[\]]*)\]\(([^()]*)\)/g, (_, words: string, to: string) => `${words} (${to.trim().split(/\s/)[0]})`)
    .replace(/(\*\*|__|`)(\S(?:.*?\S)?)\1/g, '$2')
    .replace(/\s+/g, ' ')
    .trim()
}
