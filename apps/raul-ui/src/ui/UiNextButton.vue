<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE Next of a wizard: primary, a chevron after the text, never greyed out. Pressed while not ready it turns red,
     shakes once and emits blocked, so the step can say what is missing; it stays red until ready. busy shows the work
     running (label Installing and so on). -->
<script setup lang="ts">
import { ref, watch } from 'vue'
import UiButton from './UiButton.vue'

const p = withDefaults(defineProps<{ ready: boolean; label?: string | undefined; busy?: boolean | undefined }>(), { label: 'Next' })
const emit = defineEmits<{ next: []; blocked: [] }>()
const tried = ref(false)
const shake = ref(false)
watch(() => p.ready, (r) => {
  if (r) tried.value = false
})
function press(): void {
  if (p.ready) {
    emit('next')
    return
  }
  tried.value = true
  shake.value = false
  requestAnimationFrame(() => (shake.value = true))
  emit('blocked')
}
</script>

<template>
  <UiButton
    kind="primary" :label="label" trail="chev" :busy="busy" :danger="tried && !ready"
    :class="{ 'ui-shake': shake && tried && !ready }" @click="press" @animationend="shake = false"
  />
</template>

<style>
/* attention: a pressed action that cannot go on shakes once */
.ui-shake {
  animation: ui-shake 0.36s ease;
}

@keyframes ui-shake {
  0%,
  100% {
    transform: none;
  }

  20%,
  60% {
    transform: translateX(-5px);
  }

  40%,
  80% {
    transform: translateX(5px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .ui-shake {
    animation: none;
  }
}
</style>
