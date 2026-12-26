<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The keys that work in the window, by what they do. The search (Ctrl K) opens it. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { UiButton, UiDialog, UiKv } from '../ui'

const emit = defineEmits<{ close: [] }>()
const KEYS: KvItem[] = [
  ['Ctrl K', 'Search, or go to a page'],
  ['Alt ← and Alt →', 'Back and forward through the pages'],
  ['Alt ↑ and Alt ↓', 'Move the mod or the plugin that has the focus'],
  ['Tab and Shift Tab', 'To the next control, and back'],
  ['Enter', 'Press the button that has the focus'],
  ['Escape', 'Close a dialog, a menu or the search'],
]
</script>

<template>
  <UiDialog title="Keyboard shortcuts" @close="emit('close')">
    <UiKv :items="KEYS" />
    <template #actions><UiButton kind="primary" label="Close" @click="emit('close')" /></template>
  </UiDialog>
</template>
