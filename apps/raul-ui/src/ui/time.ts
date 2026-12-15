// SPDX-License-Identifier: GPL-3.0-only
/* The time texts of the bars: 4m 05s left, -4:05, almost done. */
const pad = (n: number): string => String(n).padStart(2, '0')

/* a duration in words: 45s, 4m 05s, 1h 04m */
export function fmtT(sec: number): string {
  const s = Math.max(0, Math.round(sec))
  if (s >= 3600) return `${Math.floor(s / 3600)}h ${pad(Math.floor(s % 3600 / 60))}m`
  return s >= 60
    ? `${Math.floor(s / 60)}m ${pad(s % 60)}s`
    : `${s}s`
}
/* a duration as a clock: 4:05, 1:04:05 */
export function clockT(sec: number): string {
  const s = Math.max(0, Math.floor(sec))
  const h = Math.floor(s / 3600)
  const m = Math.floor(s % 3600 / 60)
  return h
    ? `${h}:${pad(m)}:${pad(s % 60)}`
    : `${m}:${pad(s % 60)}`
}
/* time left, null while it is not known yet */
export function etaText(eta: number | null): string {
  if (eta == null) return 'estimating'
  return eta <= 1
    ? 'almost done'
    : `${fmtT(eta)} left`
}
