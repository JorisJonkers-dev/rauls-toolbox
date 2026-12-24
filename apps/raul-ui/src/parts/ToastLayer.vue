<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The toasts of the app: the jobs that run on another page, then the notes ("Saved", "Moved …", with Undo). The legacy
     state holds them and runs their timers (it pauses a timer while the pointer or focus is on a toast); this only draws. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiToast, UiToasts } from '../ui'

const m = computed(() => {
  tick()
  return G.toastModel()
})
</script>

<template>
  <UiToasts>
    <UiToast
      v-for="j in m.jobs" :key="`job:${j.key}`" job :tid="`job:${j.key}`" :icon="j.icon" :text="j.text" :label="j.label"
    >
      <template #actions><UiButton kind="ghost" sm :label="j.go" act="nav" :arg="j.page" :k="`jobgo:${j.key}`" /></template>
    </UiToast>
    <UiToast
      v-for="t in m.toasts" :key="t.id" :tid="t.id" :text="t.text" :bad="t.bad" @close="act('toastX', t.id)"
    >
      <template v-if="t.undo" #actions><UiButton kind="ghost" icon="undo" label="Undo" act="undo" :k="`toastundo:${t.id}`" /></template>
    </UiToast>
  </UiToasts>
</template>
