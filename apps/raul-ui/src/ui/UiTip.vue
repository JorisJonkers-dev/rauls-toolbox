<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's tooltip: a short hint on hover and focus, drawn by the shared stylesheet from data-tip. edge 'l' keeps it
     inside the window at the left edge. -->
<script setup lang="ts">
defineProps<{ tip: string; edge?: 'l' | undefined }>()
</script>

<template>
  <span class="ui-tip" :data-tip="tip" :data-tipx="edge"><slot /></span>
</template>

<style>
.ui-tip {
  display: inline-flex;
  position: relative;
}
</style>
