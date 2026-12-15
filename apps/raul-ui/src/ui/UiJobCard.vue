<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's job card (approved, "terrific"): kind icon, title, state and one action; the bar under it at full width;
     then the card's own lines (#default). The bar is the time bar of the job. -->
<script setup lang="ts">
import type { TimeBar } from './types'
import { computed } from 'vue'
import { providePlace } from './context'
import UiIcon from './UiIcon.vue'
import UiStatus from './UiStatus.vue'
import UiTimeBar from './UiTimeBar.vue'

const p = withDefaults(defineProps<{
  kind?: string | undefined
  title: string
  state?: 'idle' | 'running' | 'paused' | 'failed' | 'done' | undefined
  stateText?: string | undefined
  bar: TimeBar
  /* note: a muted line under the bar */
  note?: string | undefined
}>(), { kind: 'box', state: 'running' })

providePlace('sunk')

const ST = {
  idle: ['wait', 'Waiting'],
  running: ['run', 'Running'],
  paused: ['off', 'Paused'],
  failed: ['err', 'Failed'],
  done: ['ok', 'Done'],
}
const st = computed(() => ST[p.state])
</script>

<template>
  <div class="ui-jcard" :class="`ui-jc-${state}`" role="status" :aria-label="`${title}: ${st[1]}`">
    <div class="ui-jh">
      <span class="ui-jk"><UiIcon :name="kind" /></span><b class="ui-jt" :title="title">{{ title }}</b>
      <UiStatus :kind="st[0]" :label="stateText || st[1]" fixed />
      <span v-if="$slots.action" class="ui-ja"><slot name="action" /></span>
    </div>
    <UiTimeBar v-bind="bar" :done="state === 'failed' ? 'err' : state === 'paused' || state === 'idle' ? 'muted' : undefined" />
    <div v-if="note" class="ui-jnote">{{ note }}</div>
    <slot />
  </div>
</template>

<style>
/* the job card: a sunk card with the kind icon, the title, the state and one action in a line, the bar under it */
.ui-jcard {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 0;
  padding: 14px 16px;
  border-radius: var(--ui-r-row);
  background: var(--raise2);
}

:root[data-hc="1"] .ui-jcard {
  border: 1px solid var(--line);
}

.ui-jh {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  min-height: var(--hsm);
}

.ui-jk {
  display: grid;
  flex: none;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: var(--ui-r-jcard-icon);
  background: color-mix(in srgb, var(--accent) 16%, var(--raise2));
  color: var(--accent);

  .ui-jc-failed > .ui-jh > & {
    background: color-mix(in srgb, var(--err) 16%, var(--raise2));
    color: var(--err);
  }

  .ui-jc-done > .ui-jh > & {
    background: color-mix(in srgb, var(--ok) 16%, var(--raise2));
    color: var(--ok);
  }

  .ui-jc-paused > .ui-jh > &,
  .ui-jc-idle > .ui-jh > & {
    background: var(--raise2);
    color: var(--muted);
  }
}

.ui-jt {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  font-size: 1rem;
  font-weight: 700;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-ja {
  display: flex;
  flex: none;
  gap: var(--ui-gap-m);
}

.ui-jnote {
  margin-top: 6px;
  color: var(--muted);
}
</style>
