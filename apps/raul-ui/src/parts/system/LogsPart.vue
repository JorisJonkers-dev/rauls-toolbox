<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The run logs: what Raul and its programs wrote while they ran, of the last run or of all, with a filter on how bad it is, when it
     was and what it says. The job filters, so a match in an old run is found too. -->
<script setup lang="ts">
import type { ListState } from '../../ui'
import type { Least } from './logs'
import { computed, onUnmounted, ref, watch } from 'vue'
import { plainText } from '../../service'
import { newList, UiButton, UiEmpty, UiFilterBar, UiLog, UiNotice, UiToolbar } from '../../ui'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { useRead } from '../reads'
import { plural } from '../words'
import { filterOf, lineOf } from './logs'

const RUNS: [string, string][] = [
  ['last', 'The last run'],
  ['all', 'All runs'],
]
const TIMES: [string, string][] = [
  ['', 'Any time'],
  ['1h', 'The last hour'],
  ['1d', 'The last day'],
  ['7d', 'The last week'],
]
const LEAST: [Least, string][] = [
  ['all', 'All'],
  ['warn', 'Warnings'],
  ['error', 'Problems'],
]
/* nobody types a word faster than this, and each question starts a job */
const PAUSE = 350

const list = ref<ListState>(newList())
const text = ref('')
let timer = 0
watch(() => list.value.q, (now) => {
  clearTimeout(timer)
  timer = window.setTimeout(() => {
    text.value = now
  }, PAUSE)
})
onUnmounted(() => clearTimeout(timer))

const least = computed(() => LEAST.find(([id]) => id === list.value.f)?.[0] ?? 'all')
const logs = useRead('logs', () => ({
  run: list.value.x.run ?? 'last',
  since: list.value.x.time || null,
  filter: filterOf(least.value, text.value),
}))
/* the newest first: that is what somebody looks for */
const lines = computed(() => (logs.value?.records ?? []).map(lineOf).reverse())
const count = computed(() => {
  const at = logs.value
  if (!at) return ''
  return at.matched > at.records.length
    ? `The newest ${at.records.length} of ${at.matched} lines`
    : plural(at.matched, 'line')
})
/* nothing was run yet, or the logs are gone: that is no fault */
const none = computed(() => logs.error.includes('no run log'))
</script>

<template>
  <UiToolbar>
    <UiFilterBar
      v-model="list" label="Search the logs" ph="Search the logs" :chips="LEAST"
      :sels="[['run', 'Runs', RUNS], ['time', 'Time', TIMES]]"
    />
    <template #end><UiButton kind="ghost" icon="refresh" label="Look again" :busy="logs.busy" @click="logs.again()" /></template>
  </UiToolbar>
  <UiNotice
    v-if="logs.value?.unreadable.length" kind="warn" text="Some lines could not be read"
    :details="logs.value.unreadable.map((one) => `${one.file}: ${plainText(one.reason)}`).join('\n')"
  />
  <UiEmpty v-if="none" text="There is no log yet" detail="Each run of Raul writes one." />
  <PageWait v-else-if="!logs.value" :wait="waitOf(logs)" />
  <UiLog v-else :lines="lines" :label="count" :title="count" tall />
</template>
