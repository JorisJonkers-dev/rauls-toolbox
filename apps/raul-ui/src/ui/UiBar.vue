<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's progress bar, the one bar everything draws: plain (p 0..1 with tone warn | err | ind) or segments (segs
     in a total, for a group header or a job). -->
<script setup lang="ts">
import type { BarSeg } from './types'
import { computed, inject } from 'vue'
import { PLACE, toValue } from './context'

const p = withDefaults(defineProps<{
  p?: number | undefined
  tone?: '' | 'warn' | 'err' | 'ind' | undefined
  segs?: BarSeg[] | undefined
  total?: number | undefined
  incomplete?: boolean | undefined
  /* done: the colour of the done part when it is not the ok green (a job that failed or is paused) */
  done?: 'err' | 'muted' | undefined
  /* thick: 10px high in place of 8px (the bar of a time bar) */
  thick?: boolean | undefined
}>(), { p: 0, tone: '' })
/* in a group header the bar takes the room that is left in the middle */
const where = inject(PLACE, undefined)
const KIND: Record<string, string> = { skip: 'hitch', done: 'ok' }
const model = computed(() => {
  if (p.segs) {
    const T = Math.max(1, p.total ?? 100)
    return {
      T,
      segs: p.segs,
      n: p.segs.filter((s) => s[0] !== 'miss').reduce((a, s) => a + s[1], 0),
    }
  }
  const k = p.tone === 'err'
    ? 'fail'
    : p.tone === 'warn'
      ? 'skip'
      : 'ready'
  const v = Math.max(2, Math.round(p.p * 100))
  return {
    T: 100,
    segs: [
      [k, v],
    ] satisfies BarSeg[],
    n: v,
  }
})
const parts = computed(() => model.value.segs.filter((s) => s[1] > 0).map(([k, v, l]) => ({
  cls: `ui-s-${KIND[k] ?? k}`,
  width: `${Math.max(v / model.value.T * 100, 0.6).toFixed(2)}%`,
  title: l
    ? `${l}: ${v}`
    : '',
})))
</script>

<template>
  <div
    class="ui-bar"
    :class="[{ 'ui-incomplete': incomplete, 'ui-ind': tone === 'ind', 'ui-bar-thick': thick, 'ui-bar-in-group': toValue(where) === 'group' }, done && `ui-done-${done}`]"
    role="progressbar" aria-valuemin="0"
    :aria-valuemax="model.T" :aria-valuenow="model.n"
  >
    <i v-if="tone === 'ind'" />
    <template v-else>
      <i v-for="(s, n) in parts" :key="n" :class="s.cls" :style="{ width: s.width }" :title="s.title" />
    </template>
  </div>
</template>

<style>
/* the bar: parts side by side in a striped track; a part is as wide as its share. The look of every part is its kind. */
.ui-bar {
  position: relative;
  display: flex;
  height: 8px;
  overflow: hidden;
  border-radius: var(--ui-r-bar);
  /* the outline is a real border, so the parts fill the inside of the track and never paint over its edge */
  border: 1px solid var(--line);
  background: repeating-linear-gradient(135deg, var(--sel) 0 6px, var(--raise2) 6px 12px);

  > i {
    display: block;
    flex: none;
    min-width: 0;
    height: 100%;
    background: var(--accent);
    transition: width 0.35s ease;
  }

  > .ui-s-ok {
    background: var(--ok);
  }

  > .ui-s-ready {
    background: var(--accent);
  }

  > .ui-s-hand,
  > .ui-s-hitch {
    background: var(--warn);
  }

  > .ui-s-fail {
    background: var(--err);
  }

  > .ui-s-there {
    background: var(--info);
  }

  /* what is here but not in yet: between the accent (in) and the striped rest */
  > .ui-s-got {
    background: var(--muted);
  }

  &.ui-bar-thick {
    height: 10px;
  }

  &.ui-bar-in-group {
    flex: 1;
    min-width: 0;
  }

  &.ui-done-err > .ui-s-ok {
    background: var(--err);
  }

  &.ui-done-muted > .ui-s-ok {
    background: var(--muted);
  }

  /* some parts are not counted: the track is warm */
  &.ui-incomplete {
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--warn) 55%, transparent) 0 5px,
      color-mix(in srgb, var(--warn) 18%, transparent) 5px 10px
    );
  }

  /* not knowing how long: a block runs along the track */
  &.ui-ind > i {
    position: absolute;
    width: 30%;
    transition: none;
    animation: ui-bar-slide 1.2s ease-in-out infinite;
  }
}

@keyframes ui-bar-slide {
  from {
    left: -30%;
  }

  to {
    left: 100%;
  }
}

@media (prefers-reduced-motion: reduce) {
  .ui-bar.ui-ind > i {
    left: 35%;
    animation: none;
  }
}

:root[data-motion="0"] .ui-bar.ui-ind > i {
  left: 35%;
  animation: none;
}
</style>
