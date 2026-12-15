<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's footer: no status, only the design notes and the shortcuts on the right (#default). -->
<script setup lang="ts">
import { providePlace } from './context'

providePlace('foot')
</script>

<template>
  <footer class="ui-foot"><span class="ui-foot-sp" /><slot /></footer>
</template>

<style>
.ui-foot {
  grid-column: 1 / 3;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 var(--pad);
  color: var(--muted);
  font-size: 0.86rem;
}

.ui-foot-sp {
  flex: 1;
}
</style>
