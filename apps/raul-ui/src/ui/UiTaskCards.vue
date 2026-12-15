<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Task cards side by side, as many columns as there are cards (three at most). -->
<template>
  <div class="ui-tasks"><slot /></div>
</template>

<style>
.ui-tasks {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--ui-gap-l);
  margin-bottom: var(--ui-gap-l);
}
</style>
