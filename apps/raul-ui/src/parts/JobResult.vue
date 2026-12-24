<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A run of any job: its progress while it runs, a cancel that got no answer, the parts of the result as they come, how it ended,
     and the result as text. -->
<script setup lang="ts">
import type { RunState } from '../service'
import { computed } from 'vue'
import { isBusy } from '../service'
import { UiJobCard, UiLogBox, UiNotice } from '../ui'
import { barOf, endOf, UNANSWERED } from './jobRun'

const p = defineProps<{ title: string; run: RunState<unknown> }>()
const v = computed(() => ({
  busy: isBusy(p.run.phase),
  stopping: p.run.phase === 'stopping',
  end: endOf(p.run),
  parts: [
    ...(p.run.dropped
      ? [`(${p.run.dropped} earlier lines are not shown)`]
      : []),
    ...p.run.parts.map((part) => part.text),
  ].join('\n'),
}))
</script>

<template>
  <UiJobCard
    v-if="v.busy" kind="term" :title="title" :bar="barOf(run)" :state-text="v.stopping ? 'Stopping' : undefined"
  />
  <UiNotice v-if="run.unanswered" kind="warn" :text="UNANSWERED.text" :details="UNANSWERED.details" />
  <UiNotice v-if="v.end" :kind="v.end.kind" :text="v.end.text" />
  <UiLogBox v-if="v.parts" :text="v.parts" label="What came so far" />
  <UiLogBox v-if="run.text" :text="run.text" label="Result" />
</template>
