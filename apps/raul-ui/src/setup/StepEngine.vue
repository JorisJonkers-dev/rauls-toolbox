<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Engine: the engine installs by itself when the step opens. One row with its state, and the progress bar
     under it, which stays (full) when the install is done. Next is never greyed out: pressed before the engine is in,
     it turns red and shakes and the row says Required. A failed download offers Try again on the row. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../made-up'
import { STEP_ROW, UiButton, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiStepNav, UiStepProgress } from '../ui'
import { jobP, useAutoStart } from './job'
import { useRequired } from './required'

const STEPS = ['Downloading', 'Checking the download', 'Unpacking']
/* where the bar stood last, so a failed download keeps its place */
const last = ref(0)
const v = computed(() => {
  tick()
  const p = jobP('wengine')
  const done = !!G.S.wiz.engine
  const err = !!G.U.wEngErr && p === null
  return {
    p,
    done,
    err,
    step: Math.min(2, Math.floor((p ?? last.value) * 3)),
  }
})
watch(() => v.value.p, (p) => {
  if (p !== null) last.value = p
})
/* starts by itself whenever the engine is neither in, nor installing, nor failed */
useAutoStart(() => !v.value.done && v.value.p === null && !v.value.err, () => act('wizEngine'))
const pct = computed(() => v.value.done
  ? 100
  : Math.round((v.value.p ?? last.value) * 100))
const { blocked, press, reset } = useRequired(() => v.value.done)
function install(): void {
  reset()
  act('wizEngine')
}
</script>

<template>
  <UiPanel>
  <UiRows>
    <UiRow :parts="STEP_ROW" name="Engine 0.24.0" sub="Runs the game, script extenders built in · 182 MB">
      <template #lead><UiStatus :kind="v.done ? 'ok' : v.err || blocked ? 'fail' : v.p !== null ? 'run' : 'wait'" /></template>
      <template #meta0>
        <UiStatus v-if="v.done" kind="ok" label="Installed" />
        <UiStatus v-else-if="v.err" kind="fail" label="Download failed" />
        <UiStatus v-else-if="blocked" kind="fail" label="Required" />
        <UiStatus v-else-if="v.p !== null" kind="run" label="Installing" />
        <UiStatus v-else kind="wait" label="Not installed" />
      </template>
      <template #acts>
        <UiButton v-if="v.err" kind="sec" verb="download" label="Try again" :nudge="blocked" @click="install" />
      </template>
    </UiRow>
  </UiRows>
  <UiStepProgress :pct="pct" :err="v.err" :stages="STEPS" :stage="v.step" :done="v.done" />
  <UiNotice v-if="v.err" kind="err" inline text="The download stopped. Check your connection, then try again." />
  </UiPanel>
  <UiStepNav :ready="v.done" @back="act('wizBack')" @next="act('wizNext')" @blocked="press" />
</template>
