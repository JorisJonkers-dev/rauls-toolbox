<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The findings of the Mod Organizer 2 import: a list of rows, each with what it is about, what it says and how bad it is. -->
<script setup lang="ts">
import type { Mo2Find } from '../legacy'
import { UiRow, UiRows, UiTag } from '../ui'

defineProps<{ finds: Mo2Find[] }>()
function tone(f: Mo2Find): 'err' | 'warn' | 'info' {
  return f.sev === 'Error'
    ? 'err'
    : f.sev === 'Warning'
      ? 'warn'
      : 'info'
}
</script>

<template>
  <UiRows scroll>
    <UiRow v-for="f in finds" :key="f.name + f.code" :name="f.name" :sub="`${f.text} ${f.code}`" tags tw="max-content" tall>
      <template #tags><UiTag :label="f.sev" :tone="tone(f)" :icon="tone(f)" /></template>
    </UiRow>
  </UiRows>
</template>
