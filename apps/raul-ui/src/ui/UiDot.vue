<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's attention dot: amber for a warning, red for a problem; the title says why. -->
<script setup lang="ts">
defineProps<{
  sev: 'warn' | 'err'
  why: string
  /* after the spinner of a running job (the sidebar): a little room instead of the right edge */
  after?: boolean | undefined
}>()
</script>

<template>
<span class="ui-dot" :class="[`ui-dot-${sev}`, { 'ui-dot-after': after }]" role="img" :title="why" :aria-label="why" />
</template>

<style>
.ui-dot {
  display: inline-block;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  margin-left: auto;
  flex: none;

  &.ui-dot-after {
    margin-left: 8px;
  }

  &.ui-dot-warn {
    background: var(--warn);
  }

  &.ui-dot-err {
    background: var(--err);
  }
}
</style>
