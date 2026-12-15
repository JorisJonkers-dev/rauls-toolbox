<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The raised card a Setup step's body sits in: rounded 10px, the raise background, 14px in. The folder block is one
     of these on its own. -->
<script setup lang="ts">
import { providePlace } from './context'

/* the rows in a panel are boxes like the folder field */
providePlace('panel')
</script>

<template>
  <div class="ui-panel"><slot /></div>
</template>

<style>
/* The raised card a Setup step's body sits in. Its parts sit one gap apart. */
.ui-panel {
  display: grid;
  gap: var(--ui-gap-l);
  padding: var(--ui-pad-card);
  border-radius: var(--ui-r-card);
  background: var(--raise);
}
</style>
