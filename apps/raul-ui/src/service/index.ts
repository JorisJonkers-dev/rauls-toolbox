// SPDX-License-Identifier: GPL-3.0-only
/* What a page may use of the service. The wires (mock/, later the desktop shell) are for the entry files only. */
export { blankForm, type FieldValue, type FormValues, labelOf, plainText, requestOf, shownTexts, wordsOf, type Wrong } from './form'
export type { DoctorOutcomeCommandReady, DoctorOutcomeFindingOut, JobTypes } from './jobs.gen'
export { connect, isBusy, isMadeUp, newRun, type Pages, pagesOver, type Run, type RunState, type SignIn, useChanges, useChooseFolder, useJobs, useRun, useSaveNexusKey, useSignIn } from './runs'
export type { First, JobName, JobSpec, OutcomeOf, ParamSpec, Plan, RequestOf } from './types'
