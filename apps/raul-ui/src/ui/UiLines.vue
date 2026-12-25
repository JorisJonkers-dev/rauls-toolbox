<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of sentences, such as what a change would do or what a rule says. Each has a bullet and wraps; a long list scrolls.
     The sentences are shown as they are, never as markup. -->
<script setup lang="ts">
defineProps<{ lines: readonly string[]; label: string }>()
</script>

<template>
  <ul class="ui-lines" :aria-label="label" tabindex="0">
    <li v-for="(line, i) in lines" :key="i">{{ line }}</li>
  </ul>
</template>

<style>
.ui-lines {
  margin: 0;
  max-height: 40vh;
  overflow: auto;
  padding: 8px 12px 8px 28px;
  border-radius: var(--ui-r-card);
  background: var(--sunk);
  overflow-wrap: anywhere;
  user-select: text;

  li {
    padding: 2px 0;
  }

  li::marker {
    color: var(--muted);
  }
}
</style>
