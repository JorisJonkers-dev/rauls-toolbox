<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A box of plain log text: monospace, selectable, scrolling when it is long. text is the whole log. -->
<script setup lang="ts">
defineProps<{ text: string; label?: string | undefined }>()
</script>

<template>
  <pre class="ui-logbox" tabindex="0" role="log" :aria-label="label ?? 'Log'">{{ text }}</pre>
</template>

<style>
.ui-logbox {
  margin: 0;
  max-height: 160px;
  overflow: auto;
  padding: 8px 10px;
  border-radius: var(--ui-r-card);
  background: var(--sunk);
  font-family: ui-monospace, Menlo, Consolas, monospace;
  font-size: .85rem;
  white-space: pre-wrap;
  user-select: text;
  cursor: text;
}
</style>
