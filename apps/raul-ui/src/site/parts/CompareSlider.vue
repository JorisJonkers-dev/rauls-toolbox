<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The same place with an option off and on. Without scripts both pictures stand one above the other; with them they lie on
     each other and a line parts them. The line is a range input over the whole picture, so it moves with a pointer, a finger
     and the arrow keys. -->
<script setup lang="ts">
import type { Compare } from '../pictures'
import { onMounted, ref } from 'vue'
import SitePicture from './SitePicture.vue'

defineProps<{ compare: Compare; sizes: string }>()
const joined = ref(false)
/* how far from the left the line stands, in hundredths */
const at = ref(50)
onMounted(() => {
  joined.value = true
})
</script>

<template>
  <div class="s-compare" :class="{ 's-joined': joined }">
    <div class="s-off">
      <SitePicture :picture="compare.off" :sizes="sizes" />
      <span class="s-tag">{{ compare.off.label }}</span>
    </div>
    <div class="s-on" :style="joined ? { clipPath: `inset(0 0 0 ${at}%)` } : undefined">
      <SitePicture :picture="compare.on" :sizes="sizes" />
      <span class="s-tag">{{ compare.on.label }}</span>
    </div>
    <template v-if="joined">
      <span class="s-line" :style="{ left: `${at}%` }" aria-hidden="true" />
      <input
        v-model.number="at" type="range" min="0" max="100" step="1"
        :aria-label="`${compare.title}: the line between ${compare.off.label} on the left and ${compare.on.label} on the right`"
        :aria-valuetext="`${at} percent ${compare.off.label}`"
      >
    </template>
  </div>
</template>
