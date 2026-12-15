<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The history chart: the average line, the 1 % low dashed, and markers between runs (version changed: blue,
     settings changed: amber), each with its tooltip; the legend under it when there are markers. Clicking a point emits pick. -->
<script setup lang="ts">
import { computed } from 'vue'
import { niceTicks } from './chart'
import UiEmpty from './UiEmpty.vue'

export interface ChartRun {
  avg: number
  low: number
  tip: string
  label: string
  cur?: boolean | undefined
  /* menu: the legacy action that opens the menu of the run (act, its arg, and the focus key the menu anchors to) */
  menu?: { act: string; arg: string; k: string } | undefined
}
export interface ChartMark { after: number; kind: 'ev' | 'ch'; tip: string }
const p = defineProps<{
  runs: ChartRun[]
  marks?: ChartMark[] | undefined
  label: string
  empty?: string | undefined
}>()
const emit = defineEmits<{ pick: [index: number] }>()
const W = 680
const H = 200
const L = 34
const R = 24
const T = 18
const B = 42
/* a label under a point keeps to its own slot: a long one is cut with an ellipsis, so two never run into each other */
/* the last label ends at the right edge of the chart, so it is not cut off there; the others sit under their point */
function edge(i: number): { anchor: 'middle' | 'end'; x?: number } {
  return i === p.runs.length - 1 && p.runs.length > 1
    ? { anchor: 'end', x: W - 2 }
    : { anchor: 'middle' }
}
function fit(t: string, i: number): string {
  const slot = Math.floor((W - L - R) / Math.max(1, p.runs.length - 1) / 6.5)
  /* the last label is drawn leftwards from the edge, so it and its neighbour share less room */
  const max = Math.max(4, i >= p.runs.length - 2 && p.runs.length > 2
    ? Math.floor(slot * 0.66)
    : slot)
  return t.length > max
    ? `${t.slice(0, max - 1)}…`
    : t
}
const g = computed(() => {
  const vals = p.runs.flatMap((r) => [r.avg, r.low])
  const ticks = vals.length
    ? niceTicks(Math.min(...vals), Math.max(...vals), 6)
    : [0, 1]
  const lo = ticks[0] ?? 0
  const hi = ticks.at(-1) ?? 1
  const x = (i: number): number => L + i * (W - L - R) / Math.max(1, p.runs.length - 1)
  const y = (v: number): number => T + (hi - v) * (H - T - B) / (hi - lo || 1)
  return {
    ticks: ticks.map((v) => ({
      v,
      y: y(v),
    })),
    low: p.runs.map((r, i) => `${x(i)},${y(r.low)}`).join(' '),
    avg: p.runs.map((r, i) => `${x(i)},${y(r.avg)}`).join(' '),
    pts: p.runs.map((r, i) => ({
      x: x(i),
      y: y(r.avg),
      r,
    })),
    marks: (p.marks ?? []).map((m) => ({
      ...m,
      x: (x(m.after) + x(m.after + 1)) / 2,
      c: m.kind === 'ev'
        ? 'var(--info)'
        : 'var(--warn)',
    })),
  }
})
const legend = computed(() => [
  ['run', 'Run: average fps', 1],
  ['low', '1 % low', 1],
  ['ev', 'Version changed', g.value.marks.filter((m) => m.kind === 'ev').length],
  ['ch', 'Settings changed', g.value.marks.filter((m) => m.kind === 'ch').length],
] as const)
</script>

<template>
  <UiEmpty v-if="runs.length === 1" text="Run the benchmark twice to see a history." />
  <svg v-else class="ui-chart" :viewBox="`0 0 ${W} ${H}`" role="img" :aria-label="label">
    <template v-if="!runs.length">
      <line v-for="i in 4" :key="i" :x1="L" :x2="W - R" :y1="T + (i - 1) * (H - T - B) / 3" :y2="T + (i - 1) * (H - T - B) / 3" stroke="var(--line)" />
      <text :x="W / 2" :y="(T + H - B) / 2 + 4" text-anchor="middle">{{ empty ?? 'Run a benchmark to fill this in.' }}</text>
    </template>
    <template v-else>
      <template v-for="t in g.ticks" :key="t.v">
        <line :x1="L" :x2="W - R" :y1="t.y" :y2="t.y" stroke="var(--line)" /><text :x="L - 8" :y="t.y + 4" text-anchor="end">{{ t.v }}</text>
      </template>
      <g v-for="(m, i) in g.marks" :key="`m${i}`" class="ui-chart-mk" tabindex="0" role="img" :data-tip="m.tip" :aria-label="m.tip">
        <rect :x="m.x - 7" :y="T - 10" width="14" :height="H - B - T + 10" fill="transparent" />
        <line :x1="m.x" :x2="m.x" :y1="T - 6" :y2="H - B" :stroke="m.c" stroke-dasharray="3 4" />
        <circle :cx="m.x" :cy="T - 6" r="4" :fill="m.c" />
      </g>
      <polyline fill="none" stroke="var(--muted)" stroke-width="1.6" stroke-dasharray="5 5" :points="g.low" />
      <polyline fill="none" stroke="var(--accent)" stroke-width="2.4" :points="g.avg" />
      <g
        v-for="(pt, i) in g.pts" :key="`p${i}`" class="ui-chart-pt" data-tour="chart-point" role="button" tabindex="0" :data-tip="pt.r.tip" :aria-label="pt.r.tip"
        :data-act="pt.r.menu?.act" :data-arg="pt.r.menu?.arg" :data-k="pt.r.menu?.k" :aria-haspopup="pt.r.menu ? 'menu' : undefined"
        @click="emit('pick', i)" @keydown.enter="emit('pick', i)"
      >
        <circle :cx="pt.x" :cy="pt.y" r="12" fill="transparent" />
        <circle
          :cx="pt.x" :cy="pt.y" :r="pt.r.cur ? 6 : 4.5" fill="var(--accent)" :stroke="pt.r.cur ? 'var(--text)' : undefined"
          :stroke-width="pt.r.cur ? 2 : undefined"
        />
      </g>
      <template v-for="(pt, i) in g.pts" :key="`l${i}`">
        <!-- a cut label shows its whole text under the pointer -->
        <g class="ui-chart-lbl" :data-tip="pt.r.label">
          <text :x="edge(i).x ?? pt.x" :y="H - 20" :text-anchor="edge(i).anchor">{{ fit(pt.r.label.split(' ').slice(0, -1).join(' '), i) }}</text>
          <text :x="edge(i).x ?? pt.x" :y="H - 6" :text-anchor="edge(i).anchor">{{ fit(pt.r.label.split(' ').at(-1) ?? '', i) }}</text>
        </g>
      </template>
    </template>
  </svg>
  <div v-if="g.marks.length" class="ui-chart-legend" aria-label="Legend">
    <template v-for="[k, t, n] in legend" :key="k"><span v-if="n" class="ui-chart-lg" :class="`ui-chart-lg-${k}`"><i />{{ t }}</span></template>
  </div>
</template>

<style>
.ui-chart {
  display: block;
  width: 100%;
  height: auto;

  text {
    fill: var(--muted);
    font-family: var(--font);
    font-size: 11px;
  }
}

/* a run: a point to click, that grows when it is looked at */
.ui-chart-pt {
  cursor: pointer;

  &:hover circle:last-of-type,
  &:focus-visible circle:last-of-type {
    r: 7px;
  }

  &:focus {
    outline: none;
  }

  &:focus-visible circle:first-child {
    stroke: var(--accent);
    stroke-width: 1;
  }
}

/* a change between two runs: a dotted line that thickens when it is looked at */
.ui-chart-mk {
  cursor: default;
  outline: none;

  &:hover line,
  &:focus-visible line {
    stroke-dasharray: none;
    stroke-width: 3.5;
  }

  &:hover circle,
  &:focus-visible circle {
    r: 6px;
  }
}

.ui-chart-legend {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 16px;
  margin-top: 6px;
  color: var(--muted);
  font-size: 0.8rem;
}

.ui-chart-lg {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);

  i {
    display: inline-block;
    width: 14px;
    height: 0;
    border-top: 3px solid var(--accent);
  }

  &.ui-chart-lg-low i {
    border-top: 2px dashed var(--muted);
  }

  &.ui-chart-lg-ev i {
    border-top: 3px dotted var(--info);
  }

  &.ui-chart-lg-ch i {
    border-top: 3px dotted var(--warn);
  }
}
</style>
