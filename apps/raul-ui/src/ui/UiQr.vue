<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A QR code out of rows of text, where a full block is two light squares, one over the other, as a terminal shows it. It is black on
     white in every look, because a phone reads it. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ rows: string[]; label: string }>()
const LIGHT: Record<string, [boolean, boolean]> = {
  '\u2588': [true, true],
  '\u2580': [true, false],
  '\u2584': [false, true],
}
const width = computed(() => p.rows[0]?.length ?? 0)
/* the dark squares as one path, a square each; the last half of a row under the code is no part of it */
const dark = computed(() => p.rows.flatMap((row, y) => Array.from(row).flatMap((square, x) => {
  const light = LIGHT[square] ?? [false, false]
  return [0, 1]
    .filter((half) => !light[half] && y * 2 + half < width.value)
    .map((half) => `M${x} ${y * 2 + half}h1v1h-1z`)
})).join(''))
</script>

<template>
  <svg class="ui-qr" :viewBox="`0 0 ${width} ${width}`" shape-rendering="crispEdges" role="img" :aria-label="label">
    <path :d="dark" />
  </svg>
</template>

<style>
.ui-qr {
  display: block;
  width: 232px;
  height: 232px;
  margin: 0 auto 12px;
  border-radius: var(--ui-r-row);
  background: var(--ui-qr-light);
  fill: var(--ui-qr-dark);
}
</style>
