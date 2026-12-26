<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Set up: what was chosen, then the run with the step that it is at, then what it did and what the check at the end found. The run
     goes on while the player looks around, and after a stop it goes on with the step that is next. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { computed, ref, watch } from 'vue'
import { GAMES } from '../parts/games'
import { barOf, endOf, UNANSWERED } from '../parts/jobRun'
import { useOpened } from '../parts/opened'
import { useRead } from '../parts/reads'
import { askHalfway, draft, engineOf, halfway, leaveSetup, move } from '../parts/setup/setup'
import { goOn, start } from '../parts/setup/start'
import { isBusy, plainText, useRun } from '../service'
import { UiButton, UiGroup, UiJobCard, UiKv, UiLines, UiNotice, UiPanel, UiRow, UiStatus, UiStepNav, UiText } from '../ui'

const SEVERITY: Record<string, string> = { error: 'err', warning: 'warn' }
const STATE = {
  'done': { kind: 'ok', title: 'Done' },
  'done-before': { kind: 'ok', title: 'Done before' },
  'not-needed': { kind: 'off', title: 'Not needed' },
  'failed': { kind: 'fail', title: 'Failed' },
}
const opened = useOpened()
const listed = computed(() => opened.profiles.length ? null : opened.instance)
const run = useRun('setup')
const busy = computed(() => isBusy(run.value.phase))
/* the end that was read: after it, the questions are open again */
const read = ref<number | null>(null)
const end = computed(() => run.value.endedAt === read.value
  ? null
  : endOf(run.value))
const done = computed(() => end.value && run.value.value?.removed === false
  ? run.value.value
  : null)
const engine = useRead('engine_status', () => done.value
  ? { instance: done.value.instance }
  : null)
const lacksEngine = computed(() => !!engine.value?.engines.some((one) => one.chosen && !one.ready))
function nameOf(request: unknown): string | null {
  return typeof request === 'object' && request !== null && 'instance' in request && typeof request.instance === 'string'
    ? request.instance
    : null
}
/* after a run, whether there is something to go on with */
watch(() => run.value.endedAt, (at) => {
  const instance = done.value?.instance ?? nameOf(run.value.request) ?? opened.instance
  if (at !== null && instance !== null) void askHalfway(instance)
}, { immediate: true })
const chosen = computed((): KvItem[] => {
  const d = draft.value
  return [
    ['Game', `${GAMES[d.plays].name}, in ${d.game}`],
    d.place === 'listed'
      ? ['Instance', listed.value ?? '']
      : ['Instance', `${d.name}, in ${d.folder}`],
    [
      'Begins with',
      d.from === 'mo2'
        ? `The mods of ${d.mo2}`
        : 'No mods',
    ],
    ['Profile', d.profile || (d.from === 'mo2'
      ? 'The one that is selected there'
      : 'Default')],
    [
      'Engine',
      engineOf(d) === 'original'
        ? 'The game’s own engine'
        : 'nv-rs',
    ],
    ...(d.plays === 'new-vegas'
      ? [
          ['Tale of Two Wastelands', d.pack || 'Not now'] satisfies KvItem,
        ]
      : []),
  ]
})
</script>

<template>
  <template v-if="busy">
    <UiJobCard kind="box" title="Setting up" :bar="barOf(run.value)" :note="run.value.unanswered ? UNANSWERED.text : 'You can look around: it goes on, and the bar at the bottom brings you back.'">
      <template #action><UiButton kind="ghost" label="Stop" :dis="run.value.phase === 'stopping' && !run.value.unanswered" @click="run.cancel()" /></template>
    </UiJobCard>
    <UiStepNav ready :back="false" label="Look around" @next="leaveSetup" />
  </template>
  <template v-else-if="done">
    <UiNotice
      :kind="done.verified === false ? 'warn' : 'ok'" inline :text="done.verified === false ? `${done.instance} is made, and its check found something` : `${done.instance} is ready to play`"
      :details="done.verified === false ? 'Everything stays. Put right what is named here, then check again.' : `In ${done.folder}, with the profile ${done.profile}.`"
    >
      <template v-if="done.verified === false" #action><UiButton kind="sec" label="Check again…" @click="goOn(done.instance)" /></template>
    </UiNotice>
    <UiGroup v-if="done.findings.length" title="What the check found" :parts="{ lead: '24px' }" :foldable="false">
      <UiRow
v-for="one in done.findings" :key="one.code + one.subject" :name="plainText(one.message)"
        :sub="one.subject"
      >
        <template #lead><UiStatus :kind="SEVERITY[one.severity] ?? 'info'" :title="one.severity" /></template>
      </UiRow>
    </UiGroup>
    <UiGroup title="What was done" :parts="{ lead: '24px' }" :foldable="false">
      <UiRow v-for="one in done.steps" :key="one.step" :name="plainText(one.what)" :title="plainText(one.what)">
        <template #lead><UiStatus v-bind="STATE[one.state]" /></template>
      </UiRow>
    </UiGroup>
    <UiLines v-if="done.notes.length" :lines="done.notes.map(plainText)" label="Good to know" />
    <UiNotice v-if="lacksEngine" kind="warn" inline text="Its engine is not on this computer yet" details="The page System gets it.">
      <template #action><UiButton kind="sec" label="Open System" act="nav" arg="system" @click="leaveSetup" /></template>
    </UiNotice>
    <UiPanel>
      <UiText text="What next? A list of mods from Collections, or play it as it is." />
      <UiButton kind="sec" icon="box" label="Open Collections" act="nav" arg="colls" @click="leaveSetup" />
    </UiPanel>
    <UiStepNav ready :back="false" label="Done" @next="leaveSetup" />
  </template>
  <template v-else-if="end && end.kind !== 'ok'">
    <UiNotice :kind="end.kind" inline :text="end.title" :details="end.why || undefined" />
    <UiPanel v-if="halfway">
      <UiText text="What was made stays. These steps are left:" />
      <UiLines :lines="halfway.left" label="What is left" />
      <UiButton kind="primary" label="Go on…" @click="goOn(halfway.instance)" />
    </UiPanel>
    <UiStepNav ready :back="false" label="Back to the questions" @next="read = run.value.endedAt" />
  </template>
  <template v-else>
    <UiPanel>
      <UiKv :items="chosen" />
      <UiText muted text="The first setup gets the rules for sorting the load order from the internet, so it needs a connection." />
    </UiPanel>
    <UiStepNav :ready="!!draft.game" label="Set it up…" @back="move(-1)" @next="start(listed)" @blocked="move(-1)" />
  </template>
</template>
