<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Doctor, built only from the shared components: the findings of the job `doctor`, problems first. The status and the time of
     the last run sit in the page bar; before the first run the page says what a run does. While a run is going a bar shows the
     check it is at. -->
<script setup lang="ts">
import type { DoctorOutcomeFindingOut } from '../service'
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { barOf, endedText, endOf, UNANSWERED } from '../parts/jobRun'
import { isBusy, useRun } from '../service'
import { UiButton, UiEmpty, UiJobCard, UiNotice, UiPage, UiPageBar, UiRow, UiRows, UiStatus } from '../ui'

const ROW: RowParts = {
  meta: ['140px'],
}
/* the order of the severities, and how each looks; one that this build does not know comes last */
const LOOK: Record<string, [rank: number, kind: string, label: string]> = {
  error: [0, 'fail', 'Problem'],
  warning: [1, 'warn', 'Warning'],
  info: [2, 'info', 'Note'],
}
const lookOf = (f: DoctorOutcomeFindingOut): [number, string, string] => LOOK[f.severity] ?? [3, 'off', f.severity]
function plural(n: number, word: string): string {
  return `${n} ${word}${n === 1
    ? ''
    : 's'}`
}

const run = useRun('doctor')
const v = computed(() => {
  const state = run.value
  const busy = isBusy(state.phase)
  const found = state.value?.summary
  const status: [string, string][] = []
  if (busy) {
    status.push([
      'run',
      state.phase === 'stopping'
        ? 'Stopping'
        : 'Checking',
    ])
  }
  if (found?.errors) {
    status.push([
      'fail',
      plural(found.errors, 'problem'),
    ])
  }
  if (found?.warnings) {
    status.push([
      'warn',
      plural(found.warnings, 'warning'),
    ])
  }
  if (found && !found.errors && !found.warnings) status.push(['ok', 'All good'])
  return {
    busy,
    unanswered: state.unanswered,
    status,
    ran: state.phase !== 'idle',
    note: endedText(state),
    bar: barOf(state),
    /* a completed run speaks through its findings, when it has them */
    end: found
      ? null
      : endOf(state),
    findings: (found?.findings ?? [])
      .map((f) => ({
        ...f,
        look: lookOf(f),
      }))
      .sort((a, b) => a.look[0] - b.look[0]),
  }
})
function start(): void {
  void run.start({})
}
</script>

<template>
  <UiPage id="doctor">
    <template #bar>
      <UiPageBar icon="doctor" title="Doctor" :note="v.note">
        <template #status><UiStatus v-for="s in v.status" :key="s[1]" :kind="s[0]" :label="s[1]" /></template>
        <template #actions>
          <UiButton v-if="v.busy" kind="ghost" label="Cancel" @click="run.cancel()" />
          <UiButton v-else-if="v.ran" icon="refresh" label="Run again" @click="start" />
          <UiButton v-else kind="primary" icon="refresh" label="Run all checks" data-tour="doctor-run" @click="start" />
        </template>
      </UiPageBar>
    </template>

    <UiNotice v-if="v.unanswered" kind="warn" :text="UNANSWERED.text" :details="UNANSWERED.details" />
    <UiJobCard v-if="v.busy" kind="doctor" title="Checking your setup" :bar="v.bar" />
    <UiNotice v-else-if="v.end" :kind="v.end.kind" :text="v.end.text" />
    <UiEmpty
      v-else-if="!v.ran" text="Run the checks to see how your setup is doing"
      detail="It looks at the game folder, your mods, the load order, the script extender and the engine. It changes nothing."
    />
    <UiEmpty v-else-if="!v.findings.length" text="Nothing to report" detail="Every check passed." />
    <UiRows v-else>
      <UiRow
        v-for="(f, i) in v.findings" :key="i" :parts="ROW" :name="f.subject" :note="f.code" :sub="f.message" tall
      >
        <template #meta0><UiStatus :kind="f.look[1]" :label="f.look[2]" /></template>
      </UiRow>
    </UiRows>
  </UiPage>
</template>
