// SPDX-License-Identifier: GPL-3.0-only
/* A report comes as the rules behind a job write it and has no type here, so each part is looked at before it is used. */
export function at(from: unknown, key: string): unknown {
  return typeof from === 'object' && from !== null
    ? Reflect.get(from, key)
    : null
}
export function listAt(from: unknown, key: string): unknown[] {
  const found = at(from, key)
  return Array.isArray(found)
    ? found
    : []
}
export function textAt(from: unknown, key: string): string | null {
  const found = at(from, key)
  return typeof found === 'string'
    ? found
    : null
}
