<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A picture of the engine: its two sizes, its width and height so that nothing jumps, and loaded when it comes near. -->
<script setup lang="ts">
import type { Picture } from '../pictures'
import { computed } from 'vue'
import { file, widths } from '../pictures'

const props = defineProps<{ picture: Picture; sizes: string; first?: boolean }>()
const set = computed(() => widths(props.picture).map((width) => `${file(props.picture.name, width)} ${width}w`).join(', '))
</script>

<template>
  <img
    :src="file(picture.name, picture.width)" :srcset="set" :sizes="sizes" :width="picture.width"
    :height="picture.height" :alt="picture.alt" :loading="first ? 'eager' : 'lazy'" decoding="async"
  >
</template>
