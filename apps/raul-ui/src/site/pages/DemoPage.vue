<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The window of Raul with made-up data, drawn by the same components as the real one. It is as large as the real window, so it is
     made smaller to fit. -->
<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'
import DemoTabs from '../parts/DemoTabs.vue'

/* the size at which the window of the demo is drawn */
const WIDTH = 1320
const HEIGHT = 760
const box = useTemplateRef<HTMLElement>('box')
const scale = ref(1)
let watching: ResizeObserver | undefined
onMounted(() => {
  watching = new ResizeObserver(() => {
    scale.value = Math.min(1, (box.value?.clientWidth || WIDTH) / WIDTH)
  })
  if (box.value) watching.observe(box.value)
})
onBeforeUnmount(() => watching?.disconnect())
</script>

<template>
  <h1>Live demo</h1>
  <DemoTabs current="raul" />
  <p class="s-lead">
    This is the window of Raul in your browser. Everything in it is made up: no game, no mod and no file of yours is
    touched.
  </p>
  <p>
    The pages run made-up jobs the way the real ones run, and a change on one page is there on the next. Side by side,
    Benchmarks and Stability only show how they will look: their buttons do nothing yet.
  </p>
  <p><a class="s-button" href="./demo/">Open it on a page of its own</a></p>
  <p class="s-narrow s-quiet">The window needs a wide screen.</p>
  <div ref="box" class="s-demo s-wide" :style="{ height: `${HEIGHT * scale}px` }">
    <iframe
      src="./demo/" title="The window of Raul with made-up data" loading="lazy" :width="WIDTH" :height="HEIGHT"
      :style="{ transform: `scale(${scale})` }"
    />
  </div>
</template>
