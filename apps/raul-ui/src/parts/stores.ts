// SPDX-License-Identifier: GPL-3.0-only
/* The stores that sold the game: what one asks somebody who signs in, and the check that the window makes by itself. */
import type { OutcomeOf, Pages } from '../service'

export type StoreName = OutcomeOf<'account_login'>['store']
export const STORES: Record<StoreName, string> = { steam: 'Steam', gog: 'GOG' }

/** What a store wants from the player now. */
export interface Asked {
  step: string
  says: string
  /** An address to open in the browser. */
  address: string | null
  /** The rows of a QR code. */
  rows: string[]
  /** Whether something has to be typed, and whether it must not be seen. */
  asks: boolean
  hidden: boolean
}
function readAsked(value: unknown): Asked | null {
  if (typeof value !== 'object' || value === null) return null
  const of = new Map<string, unknown>(Object.entries(value))
  const [step, says, address, rows] = [
    of.get('step'),
    of.get('says'),
    of.get('address'),
    of.get('rows'),
  ]
  if (typeof step !== 'string' || typeof says !== 'string') return null
  return {
    step,
    says,
    address: typeof address === 'string'
      ? address
      : null,
    rows: Array.isArray(rows)
      ? rows.filter((row) => typeof row === 'string')
      : [],
    asks: of.get('asks') === true,
    hidden: of.get('hidden') === true,
  }
}
/* What is asked now, out of the parts of the run, and what was wrong with the last answer: after a wrong one the same is asked again. */
export function askedNow(parts: readonly { value: unknown }[]): { asked: Asked | null; wrong: string } {
  const all = parts.map((part) => readAsked(part.value)).filter((one) => one !== null)
  const last = all.at(-1)
  return {
    asked: all.filter((one) => one.step !== 'again').at(-1) ?? null,
    wrong: last?.step === 'again'
      ? last.says
      : '',
  }
}

/* When the window opens, and a check is a week old or a new copy of a game is there, the stores are asked again. Only a check that ends
   soon is told: whoever plays without a connection has weeks. */
export async function checkStores({ newRun, useRun }: Pick<Pages, 'newRun' | 'useRun'>, tell: (text: string) => void): Promise<void> {
  const status = newRun('account_status')
  await status.start({})
  const { value: now } = await status.ended()
  if (!now) return
  const isNew = now.instances.some((one) => !one.valid_until) && now.stores.some((one) => one.signed_in)
  if (!now.due && !isNew) return
  const renew = useRun('account_renew')
  await renew.start({ if_due: true })
  const { value } = await renew.ended()
  if (value?.notice) tell(value.notice)
}
