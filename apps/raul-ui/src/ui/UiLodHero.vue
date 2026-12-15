<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The LOD picture: near objects at full detail on the left, the far view on the right, coloured by the LOD state
     (ok: matches your mods, never: not built, building, stale). Denser with a higher quality. The card holds the picture
     on the left. On the right, from top to bottom: head with #chip (the state as a chip) beside it, sub (a line of
     explanation, only when the chip does not say it all), facts (label and value pairs, in two columns), #default (a
     running job's bar) and #actions (the buttons, in one row under a line). -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{
  st: 'ok' | 'never' | 'building' | 'stale'
  q: 'performance' | 'balanced' | 'high'
  /* the two lines beside the picture; #default adds the action under them */
  head?: string | undefined
  sub?: string | undefined
  /* what is known of the build: [label, value] pairs, drawn in two columns */
  facts?: [string, string][] | undefined
}>()
const farCol = computed(() => p.st === 'ok'
  ? 'var(--accent)'
  : p.st === 'never'
    ? 'var(--ctl)'
    : p.st === 'building'
      ? 'var(--info)'
      : 'var(--warn)')
const dash = computed(() => p.st === 'never'
  ? '4 5'
  : undefined)
const trees = computed(() => {
  const n = (p.q === 'high'
    ? 3
    : p.q === 'balanced'
      ? 2
      : 1) * 3
  return Array.from({ length: n }, (_, i) => {
    const x = 306 + i * (210 / n)
    return `M${x} 118 v-${6 + (i % 3) * 2} M${x - 3} ${113 - (i % 3)} l3 -4 l3 4`
  })
})
const title = computed(() => `LOD${p.st === 'ok'
  ? ' · matches your mods'
  : p.st === 'never'
    ? ' · not built'
    : p.st === 'building'
      ? ' · building'
      : ' · out of date'}`)
</script>

<template>
  <div class="ui-lod">
  <div class="ui-lod-art">
  <svg
    viewBox="0 0 560 140" role="img" aria-label="Near objects at full detail on the left, the LOD on the right" fill="none"
    stroke-linecap="round" stroke-linejoin="round"
  >
    <text x="22" y="22" fill="var(--muted)" font-size="12">Near · full detail</text>
    <text x="300" y="22" fill="var(--text)" font-size="12" font-weight="600">{{ title }}</text>
    <g stroke="var(--text)" stroke-width="2">
      <circle cx="40" cy="80" r="6" /><path d="M40 86v18M40 104l-7 14M40 104l7 14M40 92l12-4M40 92l-9 6M54 86l10-3" />
      <path d="M86 118V80M78 92c0-8 16-8 16 0M78 92v-8M94 92v-8" />
      <path d="M124 118V90L156 66 188 90V118M142 118v-18h14v18M166 92h12v10h-12z" />
    </g>
    <path d="M276 32V128" stroke="var(--text)" stroke-dasharray="4 5" opacity=".7" />
    <g :stroke="farCol" stroke-width="2">
      <template v-if="st !== 'never'">
        <path d="M300 118 L330 84 L372 84 L396 118" />
        <path d="M412 118 v-26 h12 v-10 h10 v36 M440 118 v-22 h12 v22" />
        <path d="M462 118 q18 -22 36 0 q16 -16 30 0" />
        <path v-for="d in trees" :key="d" :d="d" opacity=".8" />
      </template>
      <template v-else>
        <path d="M300 118 L540 118" :stroke-dasharray="dash" />
        <text x="420" y="96" text-anchor="middle" fill="var(--muted)" stroke="none" font-size="12">No LOD yet</text>
      </template>
    </g>
    <path d="M14 120H546" stroke="var(--line)" stroke-width="2" />
  </svg>
  </div>
  <div class="ui-lod-side">
    <div v-if="head || $slots.chip" class="ui-lod-top">
      <b v-if="head" class="ui-lod-h">{{ head }}</b>
      <slot name="chip" />
    </div>
    <div v-if="sub" class="ui-lod-s">{{ sub }}</div>
    <dl v-if="facts?.length" class="ui-lod-facts">
      <div v-for="f in facts" :key="f[0]" class="ui-lod-fact">
        <dt class="ui-lod-k">{{ f[0] }}</dt>
        <dd class="ui-lod-v">{{ f[1] }}</dd>
      </div>
    </dl>
    <slot />
    <div v-if="$slots.actions" class="ui-lod-acts"><slot name="actions" /></div>
  </div>
  </div>
</template>

<style>
.ui-lod {
  display: grid;
  grid-template-columns: 1.3fr 1fr;
  gap: 16px;
  align-items: center;
  margin: 0;
  padding: var(--ui-pad-card);
  border-radius: var(--ui-r-row);
  background: var(--raise);

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-lod-art > svg {
  display: block;
  width: 100%;
  height: auto;
}

.ui-lod-side {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-m);
  min-width: 0;
}

.ui-lod-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--ui-gap-m);
}

.ui-lod-h {
  font-size: 15px;
}

.ui-lod-s {
  color: var(--muted);
}

.ui-lod-facts {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--ui-gap-m) 16px;
  margin: 0;
}

.ui-lod-fact {
  min-width: 0;
}

.ui-lod-k {
  color: var(--muted);
  font-size: 12px;
}

.ui-lod-v {
  margin: 0;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* the buttons: one row under a line, the main one first */
.ui-lod-acts {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ui-gap-m);
  padding-top: var(--ui-gap-m);
  border-top: 1px solid var(--line);
}
</style>
