<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The tool line over a list: its search and switches on the left (default slot), its buttons on the right (#end). -->
<template>
  <div class="ui-toolbar">
    <slot />
    <span v-if="$slots.end" class="ui-tbend"><slot name="end" /></span>
  </div>
</template>

<style>
.ui-toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ui-gap-l);
  align-items: center;
  margin-bottom: var(--ui-gap-l);
}

.ui-tbend {
  display: flex;
  gap: var(--ui-gap-m);
  align-items: center;
  margin-left: auto;
}
</style>
