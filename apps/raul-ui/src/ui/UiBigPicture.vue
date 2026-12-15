<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The big picture of an install option: the drawing across the whole width, its caption and "Full size" under it. A click
     emits zoom, to show it full size (UiZoom). The same drawing as UiPicture. -->
<script setup lang="ts">
import type { SceneOpts } from './art'
import { computed } from 'vue'
import { scene } from './art'
import UiIcon from './UiIcon.vue'

const p = defineProps<SceneOpts>()
const emit = defineEmits<{ zoom: [] }>()
const svg = computed(() => scene(p))
</script>

<template>
  <button
    type="button" class="ui-bigpic" data-k="fpic" :aria-label="`${label}. Open the picture full size`"
    @click="emit('zoom')"
  >
    <!-- eslint-disable-next-line vue/no-v-html -- the drawing is built from fixed shapes, no outside text but the escaped label -->
    <span class="ui-bigpic-art" v-html="svg" />
    <span class="ui-bigpic-cap">{{ label }}<span class="ui-bigpic-fz"><UiIcon name="ext" :size="14" /> Full size</span></span>
  </button>
</template>

<style>
.ui-bigpic {
  display: block;
  width: 100%;
  padding: 0;
  overflow: hidden;
  border-radius: var(--ui-r-card);
  background: var(--raise2);
  cursor: zoom-in;
  text-align: left;
  color: var(--text);

  .ui-bigpic-art {
    display: block;

    > svg {
      display: block;
      width: 100%;
      height: 290px;
    }
  }

  .ui-bigpic-cap {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--ui-gap-m) var(--ui-gap-l);
    font-size: 0.9rem;
  }

  .ui-bigpic-fz {
    display: inline-flex;
    align-items: center;
    gap: var(--ui-gap-s);
    color: var(--muted);
    font-size: 0.82rem;
  }

  &:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
}
</style>
