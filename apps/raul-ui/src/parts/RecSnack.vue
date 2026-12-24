<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The "Not tested yet" bar of a page: shown when the profile's mods and order have not been tested and the person has
     not dismissed it for this state, and no test is running. where is the page that asked (Not now and Run stability
     test remember it). -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiToast } from '../ui'

const p = defineProps<{ where: string }>()
const v = computed(() => {
  tick()
  const pr = G.P()
  if (!pr) return null
  const running = !!G.J[`stab:${pr.id}`]
  return !G.stableNow(pr) && !pr.dismissed.includes(G.sig(pr)) && !running
    ? { revert: !!G.lastStable(pr) }
    : null
})
</script>

<template>
  <UiToast v-if="v" snack icon="flask" text="Not tested yet" @close="act('recDismiss', p.where)">
    <template #actions>
      <UiButton kind="ghost" sm label="Not now" act="recDismiss" :arg="p.where" />
      <UiButton v-if="v.revert" sm icon="undo" label="Revert to last stable version" act="vRevertStable" />
      <UiButton
        kind="primary" sm icon="play" label="Run stability test" act="stabGo" :arg="p.where"
        title="A 20-minute test checks these mods in this order."
      />
    </template>
  </UiToast>
</template>
