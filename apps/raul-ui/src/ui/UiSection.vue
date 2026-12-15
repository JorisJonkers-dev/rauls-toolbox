<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A part of a page: the heading, then its body. card puts the body in a raised card. Without a title the body stands
     alone: its content names itself (a chart with its caption).
     Use this for a part of an ordinary page or dialog; the rows of a settings page are UiSetSection. -->
<script setup lang="ts">
defineProps<{ title?: string | undefined; card?: boolean | undefined }>()
</script>

<template>
  <section class="ui-section">
    <h3 v-if="title" class="ui-sh">{{ title }}</h3>
    <div :class="card ? 'ui-sbody ui-card' : 'ui-sbody'"><slot /></div>
  </section>
</template>

<style>
.ui-section {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-s);

  > .ui-sh {
    margin: 0;
    padding: 0 6px;
    color: var(--muted);
    font-size: 0.86rem;
    font-weight: 600;
  }

  > .ui-sbody {
    display: flex;
    flex-direction: column;
    gap: var(--ui-gap-m);

    &.ui-card {
      padding: var(--ui-pad-card);
      background: var(--raise);
      border-radius: var(--ui-r-card);
    }
  }
}
</style>
