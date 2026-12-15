<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's sidebar: headed groups of pages; the current page is marked, a running job shows a spinner, and attention
     shows as the shared dot. -->
<script setup lang="ts">
import type { NavGroup } from './types'
import UiDot from './UiDot.vue'
import UiIcon from './UiIcon.vue'

defineProps<{ groups: NavGroup[]; cur: string }>()
</script>

<template>
  <nav class="ui-side" aria-label="Pages">
    <template v-for="g in groups" :key="g.head">
      <div class="ui-side-h">{{ g.head }}</div>
      <button
        v-for="it in g.items" :key="it.id" type="button" class="ui-side-nav" :class="{ 'ui-side-on': it.on ?? it.id === cur }"
        data-act="nav" :data-arg="it.id" :data-k="`nav:${it.id}`" :data-tour="`nav-${it.id}`" :aria-current="it.id === cur ? 'page' : undefined"
      >
        <UiIcon :name="it.icon" /><span>{{ it.label }}</span>
        <span v-if="it.busy" class="ui-side-spin" role="img" :aria-label="`${it.label}: running`" title="Running">
          <UiIcon name="refresh" :size="16" cls="spin" />
        </span>
        <UiDot v-if="it.dot" :sev="it.dot.sev" :why="it.dot.why" :after="!!it.busy" />
      </button>
    </template>
  </nav>
</template>

<style>
.ui-side {
  padding: 8px 6px;
  overflow: auto;
}

.ui-side-h {
  padding: 10px 10px 4px;
  color: var(--muted);
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.08em;
}

.ui-side-nav {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--btn-r);
  color: var(--muted);
  font-weight: 500;
  text-align: left;

  &:hover {
    background: var(--raise);
    color: var(--text);
  }

  &.ui-side-on {
    background: var(--raise2);
    color: var(--text);

    > svg {
      color: var(--accent);
    }
  }
}

/* a running job: the turning icon at the right edge */
.ui-side-spin {
  display: inline-flex;
  margin-left: auto;
  color: var(--accent);
}
</style>
