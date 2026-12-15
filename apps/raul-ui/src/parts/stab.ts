// SPDX-License-Identifier: GPL-3.0-only
/* What the Stability page reads of a running test job. */

/* the suite of a running test job (rapid or ext) */
export function suiteOf(j: object): string {
  const s: unknown = Reflect.get(j, 'suite')
  return typeof s === 'string'
    ? s
    : 'ext'
}
