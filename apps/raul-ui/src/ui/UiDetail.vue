<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The detail under an open row (#detail of UiRow): an optional muted title, label and value pairs, then the row's actions (#acts). -->
<script setup lang="ts">
import type { KvItem } from './UiKv.vue'
import UiKv from './UiKv.vue'

defineProps<{ items: KvItem[]; title?: string | undefined }>()
</script>

<template>
  <div class="ui-det">
    <div v-if="title" class="ui-det-t">{{ title }}</div>
    <UiKv :items="items" narrow />
    <div v-if="$slots.acts" class="ui-det-a"><slot name="acts" /></div>
  </div>
</template>

<style>
/* the detail under an open row: the pairs on the left, the row's actions on the right */
.ui-det {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: var(--ui-gap-l);
  padding: 2px 16px var(--ui-gap-m) 80px;
  animation: ui-det-in 0.18s ease-out;

  > .ui-det-t {
    grid-column: 1 / -1;
    margin: 4px 0;
    color: var(--muted);
  }

  > .ui-det-a {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ui-gap-m);
    align-items: flex-end;
    justify-content: flex-end;
  }
}

@keyframes ui-det-in {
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
