// SPDX-License-Identifier: GPL-3.0-only
/* The grid lines of an axis that holds lo..hi: at most `max` (2 or more) round values (1, 2 or 5 times a power of ten),
   the first at or below lo and the last at or above hi; a flat series gets room around it. */
export function niceTicks(lo: number, hi: number, max: number): number[] {
  if (hi - lo < 1e-9) {
    const pad = Math.max(Math.abs(lo) * 0.1, 1)
    lo = Math.max(lo - pad, 0)
    hi += pad
  }
  max = Math.max(max, 2)
  const raw = (hi - lo) / (max - 1)
  const pw = 10 ** Math.floor(Math.log10(raw))
  let step = [1, 2, 5, 10].map((m) => m * pw).find((v) => v >= raw * (1 - 1e-9)) ?? 10 * pw
  for (let k = 0; k < 40; k++) {
    const a = Math.floor(lo / step + 1e-9)
    const b = Math.ceil(hi / step - 1e-9)
    if (b - a + 1 <= max)
      return Array.from({ length: b - a + 1 }, (_, i) => +((a + i) * step).toPrecision(12))
    const m = Math.round(step / 10 ** Math.floor(Math.log10(step)))
    step *= m < 2
      ? 2
      : m < 5
        ? 2.5
        : 2
  }
  return [lo, hi]
}
