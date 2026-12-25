<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A title of a catalogue: what it has in backticks is code. Everything is text. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ title: string }>()
const pieces = computed(() => p.title.split(/(`[^`]+`)/).filter(Boolean).map((text) => ({
  code: /^`[^`]+`$/.test(text),
  text: text.replace(/^`([^`]+)`$/, '$1'),
})))
</script>

<template>
  <template v-for="(piece, i) in pieces" :key="i">
<code v-if="piece.code">{{ piece.text }}</code><!--
    --><template v-else>{{ piece.text }}</template>
</template>
</template>
