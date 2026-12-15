<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's stat tiles: [label, value, tone, icon] where tone is ok | warn | err | muted | '' and the icon (optional) sits
     before the label in the tone's colour. -->
<script setup lang="ts">
import type { StatTile } from './types'
import UiIcon from './UiIcon.vue'

defineProps<{ tiles: StatTile[] }>()
</script>

<template>
  <div class="ui-stiles">
    <div v-for="[label, value, tone, icon] in tiles" :key="label" class="ui-stile">
      <div class="ui-stile-l"><span v-if="icon" class="ui-stile-i" :class="tone && `ui-tone-${tone}`"><UiIcon :name="icon" :size="14" /></span>{{ label }}</div>
      <div class="ui-stile-v" :class="!icon && tone && `ui-tone-${tone}`">{{ value }}</div>
    </div>
  </div>
</template>

<style>
.ui-stiles {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: var(--gap);
  margin: 0;
}

.ui-stile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  margin: 0;
  padding: 10px var(--ui-gap-l);
  border-radius: var(--ui-r-tile);
  background: var(--raise2);
  text-align: center;

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-stile-l {
  justify-content: center;
  color: var(--muted);
  font-size: 0.86rem;
}

.ui-stile-i {
  display: inline-flex;
  margin-right: 6px;
  vertical-align: middle;
}

.ui-stile-v {
  margin: 2px 0;
  font-size: 1.45rem;
  font-variant-numeric: tabular-nums;
  font-weight: 750;
}

.ui-tone-ok {
  color: var(--ok);
}

.ui-tone-warn {
  color: var(--warn);
}

.ui-tone-err {
  color: var(--err);
}

.ui-tone-muted {
  color: var(--muted);
}
</style>
