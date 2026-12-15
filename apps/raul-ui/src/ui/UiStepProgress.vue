<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The progress of a Setup step's work (engine, TTW, LOD): the bar with its percentage, and under it the stage the work is
     in ("Step 2 of 4 · Converting sound") while it runs. err turns the bar red (a failed download keeps its place). -->
<script setup lang="ts">
import { computed } from 'vue'
import UiTimeBar from './UiTimeBar.vue'

const p = defineProps<{
  pct: number
  err?: boolean | undefined
  /* the names of the stages, and the one the work is in (from 0); with done the line under the bar is gone */
  stages?: string[] | undefined
  stage?: number | undefined
  done?: boolean | undefined
  /* right: the time left, at the right end under the bar */
  right?: string | undefined
}>()
const left = computed(() => p.done || !p.stages
  ? undefined
  : `Step ${(p.stage ?? 0) + 1} of ${p.stages.length} · ${p.stages[p.stage ?? 0] ?? ''}`)
</script>

<template>
  <UiTimeBar :segs="[[err ? 'err' : 'ok', pct]]" :total="100" :centre="`${pct} %`" :left="left" :right="done ? undefined : right" />
</template>
