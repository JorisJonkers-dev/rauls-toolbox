<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one switch. v-model: true | false | 'mixed'; a click on mixed turns it on. -->
<script setup lang="ts">
defineProps<{ label: string; dis?: boolean | undefined }>()
const on = defineModel<boolean | 'mixed' | undefined>({ default: false })
</script>

<template>
  <button
    type="button" class="ui-switch" role="switch" :aria-checked="on === 'mixed' ? 'mixed' : on" :aria-label="label"
    :title="label" :disabled="dis" @click="on = on !== true"
  />
</template>

<style>
.ui-switch {
  position: relative;
  width: 42px;
  height: 24px;
  border-radius: 999px;
  background: var(--sunk);
  flex: none;
  transition: background 0.15s;
  border: 1px solid var(--line);

  &::after {
    content: '';
    position: absolute;
    left: 3px;
    top: 2px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--muted);
    transition: left 0.15s, background 0.15s;
  }

  &[aria-checked="true"] {
    background: var(--accent);
    border-color: var(--accent);

    &::after {
      left: 19px;
      background: var(--on-accent);
    }
  }

  &[aria-checked="mixed"] {
    background: var(--ui-tint-acc-strong);
    border-color: var(--accent);

    &::after {
      left: 11px;
      background: var(--accent);
    }
  }
}

:root[data-hc="1"] .ui-switch {
  border-color: var(--line);
}
</style>
