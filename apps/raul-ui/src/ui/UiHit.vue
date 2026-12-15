<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A text with the first part that matches a search marked (a plugin name under the search "fall"). Without a search, or
     without a match, the text as it is. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ text: string; q?: string | undefined }>()
const parts = computed((): [before: string, hit: string, after: string] | null => {
  const i = p.q
    ? p.text.toLowerCase().indexOf(p.q.toLowerCase())
    : -1
  return p.q && i >= 0
    ? [
        p.text.slice(0, i),
        p.text.slice(i, i + p.q.length),
        p.text.slice(i + p.q.length),
      ]
    : null
})
</script>

<template>
  <template v-if="parts">{{ parts[0] }}<mark>{{ parts[1] }}</mark>{{ parts[2] }}</template>
  <template v-else>{{ text }}</template>
</template>
