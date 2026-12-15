<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The routes a benchmark walks, one small map per place: the route seen from above, north up, the start hollow and the end
     filled, the stops numbered, and the place with the length of the route under it. A place with no route says why. -->
<script setup lang="ts">
import { computed } from 'vue'

/* points: x and y in game units; null when no route was found, with why */
export interface RouteMap { name: string; points: [number, number][] | null; why?: string | undefined }
const p = defineProps<{ routes: RouteMap[]; label: string }>()
const W = 168
const H = 96
const PAD = 10
const maps = computed(() => p.routes.map((r) => {
  const pts = r.points
  if (!pts) {
    return {
      name: r.name,
      why: r.why ?? '',
      title: r.name,
      line: '',
      stops: [],
      ends: null,
    }
  }
  const xs = pts.map((q) => q[0])
  const ys = pts.map((q) => q[1])
  const x0 = Math.min(...xs)
  const y0 = Math.min(...ys)
  const sw = Math.max(...xs) - x0 || 1
  const sh = Math.max(...ys) - y0 || 1
  const k = Math.min((W - 2 * PAD) / sw, (H - 2 * PAD) / sh)
  const ox = (W - sw * k) / 2
  const oy = (H - sh * k) / 2
  const xy = (q: [number, number]): [number, number] => [ox + (q[0] - x0) * k, H - oy - (q[1] - y0) * k]
  const at = pts.map(xy)
  const len = Math.round(pts.slice(1).reduce((s, q, i) => {
    const from = pts[i] ?? q
    return s + Math.hypot(q[0] - from[0], q[1] - from[1])
  }, 0))
  return {
    name: r.name,
    why: '',
    title: `${r.name} · ${len.toLocaleString('en')} units`,
    line: at.map((q) => q.map((n) => n.toFixed(1)).join(',')).join(' '),
    stops: at.slice(1, -1).map((q, i) => ({ x: q[0], y: q[1], n: i + 2 })),
    ends: { a: at[0] ?? [0, 0], b: at.at(-1) ?? [0, 0], n: pts.length },
  }
}))
</script>

<template>
  <div class="ui-rmaps" role="list" :aria-label="label">
    <figure v-for="m in maps" :key="m.name" class="ui-rmap" role="listitem">
      <div v-if="!m.ends" class="ui-rmv ui-empty" role="img" :aria-label="`${m.name}: ${m.why}`">{{ m.why }}</div>
      <svg v-else class="ui-rmv" :viewBox="`0 0 ${W} ${H}`" role="img" :aria-label="`${m.name}: route of ${m.ends.n} points`">
        <g class="ui-rgrid">
          <line v-for="g in 3" :key="`v${g}`" :x1="g * W / 4" y1="0" :x2="g * W / 4" :y2="H" />
          <line v-for="g in 2" :key="`h${g}`" x1="0" :y1="g * H / 3" :x2="W" :y2="g * H / 3" />
        </g>
        <polyline class="ui-rpath" :points="m.line" fill="none" />
        <template v-for="s in m.stops" :key="s.n">
          <circle :cx="s.x" :cy="s.y" r="2.6" class="ui-rwp" />
          <text :x="s.x" :y="s.y - 5" class="ui-rnum" text-anchor="middle">{{ s.n }}</text>
        </template>
        <circle :cx="m.ends.a[0]" :cy="m.ends.a[1]" r="5" class="ui-rstart" />
        <text :x="m.ends.a[0]" :y="m.ends.a[1] + 2.6" class="ui-rnum ui-rnum-s" text-anchor="middle">1</text>
        <circle :cx="m.ends.b[0]" :cy="m.ends.b[1]" r="5" class="ui-rend" />
        <text :x="m.ends.b[0]" :y="m.ends.b[1] + 2.6" class="ui-rnum ui-rnum-e" text-anchor="middle">{{ m.ends.n }}</text>
      </svg>
      <figcaption class="ui-rcap">{{ m.title }}</figcaption>
    </figure>
  </div>
</template>

<style>
.ui-rmaps {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: var(--ui-gap-m);

  > .ui-rmap {
    margin: 0;
    padding: var(--ui-gap-m) 10px;
    background: var(--raise2);
    border-radius: var(--ui-r-card);

    > .ui-rmv {
      display: block;
      width: 100%;
      aspect-ratio: 168 / 96;
      border-radius: var(--ui-r-row);
      background: var(--raise2);
      border: 1px solid var(--line);

      &.ui-empty {
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--muted);
        font-size: 0.86rem;
        background: var(--bg);
        border-color: transparent;
      }
    }

    > .ui-rcap {
      margin-top: 6px;
      color: var(--muted);
      font-size: 0.86rem;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
  }

  .ui-rgrid line {
    stroke: var(--line);
    stroke-width: 0.6;
  }

  .ui-rpath {
    stroke: var(--accent);
    stroke-width: 2.5;
    stroke-linejoin: round;
    stroke-linecap: round;
  }

  .ui-rstart {
    fill: var(--bg);
    stroke: var(--accent);
    stroke-width: 2;
  }

  .ui-rend,
  .ui-rwp {
    fill: var(--accent);
  }

  .ui-rnum {
    font-size: 6px;
    fill: var(--text);
    font-weight: 600;

    &.ui-rnum-s {
      fill: var(--accent);
    }

    &.ui-rnum-e {
      fill: var(--on-accent);
    }
  }
}
</style>
