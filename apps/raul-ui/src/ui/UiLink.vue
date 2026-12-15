<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one text link (the Details link of a notice): a button that looks like a link; the page handles @click. -->
<script setup lang="ts">
defineProps<{ label: string; inNotice?: boolean | undefined }>()
</script>

<template>
  <button type="button" class="ui-link" :class="{ 'ui-link-notice': inNotice }">{{ label }}</button>
</template>

<style>
.ui-link {
  background: none;
  border: 0;
  padding: 0;
  color: var(--accent);
  cursor: pointer;
  font: inherit;

  &:hover {
    text-decoration: underline;
  }

  /* the Details link of a notice: bold, on the line, with a little room around it */
  &.ui-link-notice {
    flex: none;
    padding: 0 4px;
    font-weight: 600;
  }
}
</style>
