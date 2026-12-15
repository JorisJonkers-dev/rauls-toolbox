<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A page: its bar, then its body. Pages only put components inside; they carry no markup or styling of their own. It is the
     page place: the bar sticks to the top, rows sit on the page, banners are flat lines (see context.ts). -->
<script setup lang="ts">
import { providePlace } from './context'

defineProps<{ id: string }>()
providePlace('page')
</script>

<template>
  <div class="ui-page" :data-key="id"><slot name="bar" /><div class="ui-body"><slot /></div></div>
</template>

<style>
.ui-page {
  display: flex;
  flex-direction: column;
  gap: var(--gap);
  animation: ui-page-in 0.22s ease-out;
}

.ui-body {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

@keyframes ui-page-in {
  from {
    opacity: 0;
    transform: translateY(6px);
  }

  to {
    opacity: 1;
    transform: none;
  }
}
</style>
