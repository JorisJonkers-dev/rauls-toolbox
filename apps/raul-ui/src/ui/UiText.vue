<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Text in the muted colour, the one component for it. The words come from `text` or the slot.
     spacing: inline = a word or a line inside something else, no room of its own (a span; tag="p" for a line of its own);
     note = a quiet line between the parts of a page (what a list holds, what happens next);
     block = a sentence in a dialog or a card, with room under it;
     tight = the same with less room, for a line that introduces a list. -->
<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  text?: string | undefined
  spacing?: 'inline' | 'note' | 'block' | 'tight' | undefined
  tag?: 'span' | 'p' | 'div' | undefined
}>()
const space = computed(() => props.spacing ?? 'inline')
const element = computed(() => props.tag ?? (space.value === 'inline'
  ? 'span'
  : 'p'))
</script>

<template>
  <component :is="element" class="ui-text" :class="`ui-text-${space}`"><slot>{{ text }}</slot></component>
</template>

<style>
.ui-text {
  color: var(--muted);

  &.ui-text-note {
    margin: 0 var(--ui-gap-s);
  }

  &.ui-text-block {
    margin: 0 0 12px;
  }

  &.ui-text-tight {
    margin: 0 0 6px;
  }
}
</style>
