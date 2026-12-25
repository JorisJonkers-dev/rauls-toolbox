// SPDX-License-Identifier: GPL-3.0-only
/* A run of a job in the words and colours of the shared components: its progress bar, and how it ended. */
import type { RunState } from '../service'
import type { TimeBar } from '../ui'
import { plainText } from '../service'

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
/* text is the whole sentence; title and why are its two halves, for a place with room for both */
export interface RunEnd { kind: 'ok' | 'info' | 'warn' | 'err'; text: string; title: string; why: string }
function said(kind: RunEnd['kind'], title: string, why = ''): RunEnd {
  return {
    kind,
    title,
    why,
    text: why
      ? `${title}: ${why}`
      : title,
  }
}
/* how a run ended, from its result and the exit code that the command line would give; null while it has not ended */
export function endOf(run: RunState<unknown>): RunEnd | null {
  switch (run.phase) {
    case 'completed':
      if (run.exitCode === 3) return said('err', 'Done, and a check failed')
      return run.exitCode === 0
        ? said('ok', 'Done')
        : said('warn', 'Done, and a problem was found')
    case 'cancelled':
      return said('info', 'Cancelled')
    case 'failed':
      return run.failure
        ? said('err', FAILED[run.failure.kind], plainText(run.failure.summary))
        : said('err', FAILED.internal)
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
