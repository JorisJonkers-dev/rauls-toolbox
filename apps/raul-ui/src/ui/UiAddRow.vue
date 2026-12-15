<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The quiet add row at the end of a list (New group, Install a collection): a full-width dashed button with a plus and
     a label. A page binds it through act and arg, or listens to click. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  label: string
  icon?: string | undefined
  act?: string | undefined
  arg?: string | undefined
  k?: string | undefined
  /* pop: the button opens a dialog */
  pop?: 'dialog' | undefined
}>(), { icon: 'plus', arg: '' })
</script>

<template>
  <button type="button" class="ui-add" :data-act="act" :data-arg="arg" :data-k="k" :aria-haspopup="pop">
    <UiIcon :name="icon" :size="16" />{{ label }}
  </button>
</template>

<style>
.ui-add {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--ui-gap-m);
  width: 100%;
  min-height: 40px;
  margin: 0 0 var(--ui-pad-card);
  border: 1px dashed var(--line);
  border-radius: var(--ui-r-card);
  background: none;
  color: var(--muted);

  &:hover {
    color: var(--text);
    border-color: var(--muted);
  }
}
</style>
