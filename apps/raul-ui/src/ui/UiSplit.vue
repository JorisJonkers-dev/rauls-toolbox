<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list to choose from on the left (#list) and the chosen one on the right (default slot), under one line. -->
<template>
  <div class="ui-split">
    <div class="ui-split-l"><slot name="list" /></div>
    <div class="ui-split-r"><slot /></div>
  </div>
</template>

<style>
.ui-split {
  display: grid;
  grid-template-columns: 380px minmax(0, 1fr);
  align-items: start;
}

.ui-split-l {
  min-width: 0;
  min-height: 320px;
  padding-right: var(--ui-gap-l);
  border-right: 1px solid var(--line);
}

.ui-split-r {
  display: grid;
  gap: var(--ui-gap-m);
  min-width: 0;
  padding-left: var(--ui-pad-card);
}
</style>
