<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, LOD: the far view, in the card every step uses. The picture of the far view, then the quality as a boxed row with
     its size and time. Next builds it (the bar shows the stage) and goes on by itself when it is built; Skip leaves it for
     later. While mods are still to install, LOD waits: it is built from the mods, so the step says so and Next goes on. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../made-up'
import { STEP_ROW, UiButton, UiLodHero, UiNotice, UiPanel, UiRow, UiRows, UiSeg, UiStatus, UiStepNav, UiStepProgress } from '../ui'
import { jobP } from './job'
import { useRequired } from './required'

const STAGES = [
  'Reading your mods',
  'Terrain',
  'Objects',
  'Trees',
  'Packing',
]
const last = ref(0)
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const p = jobP('wfar')
  const left = G.wizModsOpen()
    ? G.wizModsLeft()
    : -1
  return {
    far: W.far ?? null,
    q: W.q ?? 'balanced',
    p,
    left,
  }
})
watch(() => v.value.p, (p) => {
  if (p !== null) last.value = p
})
const q = computed({
  get: () => v.value.q,
  set: (x: string) => act('wizQ', x),
})
const OPTS = computed<[string, string][]>(() => Object.entries(G.QUAL).map(([k, x]) => [k, x[0]]))
const info = computed(() => {
  const [label, gb, min, text] = G.QUAL[v.value.q] ?? ['', 0, 0, '']
  return { label, gb, min, text }
})
const run = computed(() => v.value.p !== null)
const pct = computed(() => v.value.far === 'built'
  ? 100
  : Math.round((v.value.p ?? last.value) * 100))
const stage = computed(() => STAGES[Math.min(4, Math.floor((v.value.p ?? last.value) * 5))] ?? '')
const hero = computed(() => v.value.far === 'built'
  ? 'ok'
  : run.value ? 'building' : 'never')
/* Next goes on once LOD is built or left for later, or when it cannot be built yet; pressed early it points at Build */
const can = computed(() => v.value.left >= 0 || !!v.value.far)
const { blocked, press } = useRequired(() => can.value)
function skip(): void {
  act('wizFar', 'later')
  act('wizNext')
}
</script>

<template>
  <UiPanel>
    <UiNotice
      v-if="v.left >= 0" kind="info" inline icon="info"
      :text="v.left ? `${v.left} mods are still to install. LOD is built from your mods: build it from the LOD page once they are in.` : 'The collection is not in yet. Build LOD from the LOD page once it is.'"
    />
    <template v-else>
      <UiLodHero
        :st="hero" :q="v.q" head="Distant land"
        :sub="`What you see far away. About ${info.min} min · ${info.gb} GB`"
      />
      <UiRows>
        <UiRow :parts="{ lead: '24px', acts: 'max-content' }" name="Quality" :sub="info.text">
          <template #lead><UiStatus kind="info" /></template>
          <template #acts><UiSeg v-model="q" :opts="OPTS" label="LOD quality" /></template>
        </UiRow>
        <UiRow :parts="STEP_ROW" name="LOD" :sub="run ? stage : v.far === 'later' ? 'Left for later: the LOD page builds it' : `About ${info.min} min · ${info.gb} GB`">
          <template #lead><UiStatus :kind="v.far === 'built' ? 'ok' : run ? 'run' : 'off'" /></template>
          <template #meta0>
            <UiStatus v-if="v.far === 'built'" kind="ok" label="Built" />
            <UiStatus v-else-if="run" kind="run" label="Building" />
            <UiStatus v-else-if="v.far === 'later'" kind="wait" label="Later" />
            <UiStatus v-else kind="off" label="Not built" />
          </template>
          <template #acts>
            <UiButton
              v-if="v.far !== 'built' && !run" kind="primary" sm verb="run" label="Build" :nudge="blocked"
              @click="act('wizFar', 'build')"
            />
          </template>
        </UiRow>
      </UiRows>
      <UiStepProgress :pct="pct" />
    </template>
  </UiPanel>
  <UiStepNav
    :ready="can" :hold="run ? true : undefined" hold-title="LOD is building" :skip="v.left < 0 && !v.far && !run"
    @back="act('wizBack')" @skip="skip" @next="act('wizNext')" @blocked="press"
  />
</template>
