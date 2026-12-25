<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The toasts of the app (toasts.ts): the last changes that were made, with Undo on the newest, and what failed. -->
<script setup lang="ts">
import { UiButton, UiToast, UiToasts } from '../ui'
import { undo } from './change'
import { useOpened } from './opened'
import { dismiss, toasts } from './toasts'

const opened = useOpened()
function takeBack(id: number): void {
  dismiss(id)
  if (opened.instance) undo(opened.instance)
}
</script>

<template>
  <UiToasts>
    <UiToast
      v-for="t in toasts" :key="t.id" :tid="String(t.id)" :icon="t.undo ? 'ok' : 'info'" :text="t.text" :bad="t.bad" @close="dismiss(t.id)"
    >
      <template v-if="t.undo" #actions><UiButton kind="ghost" icon="undo" label="Undo" @click="takeBack(t.id)" /></template>
    </UiToast>
  </UiToasts>
</template>
