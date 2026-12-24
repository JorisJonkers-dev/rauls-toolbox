<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Commands, built only from the shared components: every job that Raul describes, also one that has no page of its own and one
     of a tool that a player added. First the list; a click opens the options of a job, runs it and shows what came of it. A job
     whose description this window cannot read is not in the list, and the page says so. -->
<script setup lang="ts">
import type { FormValues, JobSpec, Wrong } from '../service'
import type { RowParts } from '../ui'
import { computed, ref } from 'vue'
import JobForm from '../parts/JobForm.vue'
import JobResult from '../parts/JobResult.vue'
import { endedText } from '../parts/jobRun'
import { blankForm, isBusy, plainText, requestOf, useJobs, useRun } from '../service'
import { UiButton, UiEmpty, UiNotice, UiPage, UiPageBar, UiRow, UiRows, UiStatus, UiText } from '../ui'

const ROW: RowParts = {
  meta: ['200px'],
  chev: true,
}
const jobs = useJobs()
const spec = ref<JobSpec | null>(null)
const values = ref<FormValues>({})
const wrong = ref<Wrong>({})
/* asking: a job that changes something is started by a second click. It counts the first clicks, so that each one draws the question
   again and takes the focus there */
const asking = ref(0)
/* refused: Raul was still busy with the job, so nothing was started */
const refused = ref(false)
const run = computed(() => spec.value && useRun(spec.value.name))
const v = computed(() => {
  const state = run.value?.value
  return {
    state,
    busy: !!state && isBusy(state.phase),
    ended: state
      ? endedText(state)
      : '',
  }
})

function unreadText(n: number): string {
  return n === 1
    ? '1 command cannot be shown'
    : `${n} commands cannot be shown`
}
const commandOf = (job: JobSpec): string => `raul ${job.path.join(' ')}`
function change(next: FormValues): void {
  values.value = next
  wrong.value = {}
  asking.value = 0
  refused.value = false
}
function open(job: JobSpec): void {
  spec.value = job
  change(blankForm(job))
}
async function start(sure: boolean): Promise<void> {
  if (!spec.value || !run.value) return
  const read = requestOf(spec.value, values.value)
  wrong.value = read.wrong
  if (Object.keys(read.wrong).length) return
  asking.value = spec.value.changes && !sure
    ? asking.value + 1
    : 0
  if (!asking.value) refused.value = !await run.value.start(read.request)
}
</script>

<template>
  <UiPage id="commands">
    <template #bar>
      <UiPageBar v-if="spec" back :title="commandOf(spec)" :note="v.ended" @back="spec = null">
        <template #actions>
          <UiButton
            v-if="v.busy" kind="ghost" label="Cancel" data-tour="command-cancel" @click="run?.cancel()"
          />
          <UiButton v-else kind="primary" icon="play" label="Start" data-tour="command-start" @click="start(false)" />
        </template>
      </UiPageBar>
      <UiPageBar v-else icon="term" title="Commands" note="Everything Raul can do from this window" />
    </template>

    <template v-if="spec">
      <UiNotice v-if="refused && v.busy" kind="warn" text="Not started: this command is still running" />
      <UiNotice v-if="asking" :key="asking" kind="warn" focus text="This changes something on your computer.">
        <template #action><UiButton kind="primary" label="Start anyway" @click="start(true)" /></template>
      </UiNotice>
      <JobResult v-if="v.state" :title="commandOf(spec)" :run="v.state" />
      <UiText spacing="note" :text="plainText(spec.help)" />
      <JobForm :spec="spec" :model-value="values" :wrong="wrong" :dis="v.busy" @update:model-value="change" />
    </template>
    <UiNotice v-else-if="jobs?.error" kind="err" text="Raul did not say what it can do" :details="jobs.error">
      <template #action><UiButton label="Try again" @click="useJobs()" /></template>
    </UiNotice>
    <UiEmpty v-else-if="!jobs" loading text="Asking Raul what it can do" />
    <template v-else>
      <UiNotice
        v-if="jobs.unread.length" kind="warn" :text="unreadText(jobs.unread.length)" :details="jobs.unread.join('; ')"
      />
      <UiRows>
        <UiRow
          v-for="job in jobs.jobs" :key="job.name" :parts="ROW" :name="commandOf(job)" :sub="plainText(job.summary)"
          click chev @open="open(job)"
        >
          <template #meta0><UiStatus v-if="job.changes" kind="warn" label="Changes something" /></template>
        </UiRow>
      </UiRows>
    </template>
  </UiPage>
</template>
