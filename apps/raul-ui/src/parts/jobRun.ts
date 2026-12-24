// SPDX-License-Identifier: GPL-3.0-only
/* A run of a job in the words and colours of the shared components: its progress bar, and how it ended. */
import type { RunState } from '../service'
import type { TimeBar } from '../ui'

/* the bar of a run; without a total it only moves */
export function barOf(run: RunState<unknown>): TimeBar {
  const p = run.progress
  if (!p?.total) {
    const now = p?.label ?? (run.parts.length
      ? 'Running'
      : 'Starting')
    return { ind: true, left: now, centre: ' ' }
  }
  return {
    segs: [
      ['ok', p.done],
    ],
    total: p.total,
    left: p.label,
    right: `${p.done} of ${p.total}`,
  }
}

/* a run whose cancel got no answer (RunState.unanswered) */
export const UNANSWERED = {
  text: 'No answer to Cancel yet',
  details: 'The job was asked to stop and has not said that it did. It may still be on its way to a point where it can stop, or Raul does not answer. You can press Cancel again.',
}

const FAILED = {
  invalid: 'The options do not fit',
  refused: 'Refused, nothing was changed',
  corrupt: 'Something that was read is damaged',
  failed: 'Failed, what was changed is put back',
  internal: 'Something went wrong in Raul',
}
export interface RunEnd { kind: 'ok' | 'info' | 'warn' | 'err'; text: string }
/* how a run ended, from its result and the exit code that the command line would give; null while it has not ended */
export function endOf(run: RunState<unknown>): RunEnd | null {
  switch (run.phase) {
    case 'completed':
      if (run.exitCode === 3) return { kind: 'err', text: 'Done, and a check failed' }
      return run.exitCode === 0
        ? { kind: 'ok', text: 'Done' }
        : { kind: 'warn', text: 'Done, and a problem was found' }
    case 'cancelled':
      return { kind: 'info', text: 'Cancelled' }
    case 'failed':
      return run.failure
        ? { kind: 'err', text: `${FAILED[run.failure.kind]}: ${run.failure.summary}` }
        : { kind: 'err', text: FAILED.internal }
    default:
      return null
  }
}

/* when a run ended, as a time of day */
export function endedText(run: RunState<unknown>): string {
  return run.endedAt === null
    ? ''
    : `Ran at ${new Date(run.endedAt).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`
}
