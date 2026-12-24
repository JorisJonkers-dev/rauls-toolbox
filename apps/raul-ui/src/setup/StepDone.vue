<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Done: what Setup made, in the card every step uses. One boxed row per part (game, storage, engine, TTW, profile,
     LOD) with its state at the end of the line. Next goes to Home. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiPanel, UiRow, UiRows, UiStatus, UiStepNav } from '../ui'

interface Part { name: string; kind: string; label: string }
const rows = computed<Part[]>(() => {
  tick()
  const W = G.S.wiz
  const free = W.store?.free ?? 0
  const prof = W.prof === 'empty'
    ? 'My profile'
    : W.prof === 'mo2'
      ? (W.mo2?.profile ?? 'My profile')
      : (G.wizListOf(W)?.name ?? 'My list')
  return [
    { name: 'Fallout: New Vegas', kind: 'ok', label: 'Found' },
    {
      name: 'Toolbox storage',
      kind: free < 20
        ? 'warn'
        : 'ok',
      label: `${free} GB free`,
    },
    { name: 'Engine', kind: 'ok', label: '0.24.0' },
    {
      name: 'Tale of Two Wastelands',
      kind: W.ttw === 'added'
        ? 'ok'
        : 'wait',
      label: W.ttw === 'added'
        ? 'Installed'
        : 'Not installed',
    },
    { name: 'Profile', kind: 'ok', label: prof },
    {
      name: 'LOD',
      kind: W.far === 'built'
        ? 'ok'
        : 'wait',
      label: W.far === 'built'
        ? 'Built'
        : 'Not built',
    },
  ]
})
</script>

<template>
  <UiPanel>
    <UiRows>
      <UiRow v-for="r in rows" :key="r.name" :parts="{ meta: ['max-content'] }" :name="r.name">
        <template #meta0><UiStatus :kind="r.kind" :label="r.label" /></template>
      </UiRow>
    </UiRows>
  </UiPanel>
  <UiStepNav ready label="Go to Home" @back="act('wizBack')" @next="act('wizFinish')" />
</template>
