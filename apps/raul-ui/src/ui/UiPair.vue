<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One or two panes side by side (two pictures to compare), the same width. one: only the one pane, the full width. -->
<script setup lang="ts">
defineProps<{ one?: boolean | undefined }>()
</script>

<template>
  <div class="ui-pair" :class="{ 'ui-one': one }"><slot /></div>
</template>

<style>
.ui-pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: var(--ui-gap-l);
  align-items: start;

  &.ui-one {
    grid-template-columns: minmax(0, 1fr);
  }

  > * {
    min-width: 0;
  }
}
</style>
