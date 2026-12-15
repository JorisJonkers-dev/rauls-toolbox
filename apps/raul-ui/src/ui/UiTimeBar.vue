<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's time bar: a label over the bar, then one line with the left text, the percent in the middle and the right
     text; a legend when some were skipped or failed, and counts under it. The texts come from the caller (time.ts). -->
<script setup lang="ts">
import type { TimeBar } from './types'
import { computed } from 'vue'
import UiBar from './UiBar.vue'
import UiIcon from './UiIcon.vue'

const p = defineProps<TimeBar & { done?: 'err' | 'muted' | undefined }>()
const T = computed(() => Math.max(1, p.total ?? 100))
const segs = computed(() => p.segs ?? [])
const got = computed(() => segs.value.filter((s) => s[0] !== 'miss').reduce((a, s) => a + s[1], 0))
const centre = computed(() => p.centre ?? `${p.pct ?? Math.round(got.value / T.value * 100)} %`)
const skipped = computed(() => segs.value.find((s) => s[0] === 'skip' || s[0] === 'hitch')?.[1] ?? 0)
const failed = computed(() => segs.value.find((s) => s[0] === 'fail')?.[1] ?? 0)
</script>

<template>
  <div class="ui-tbar">
    <div v-if="label" class="ui-tbar-lbl">{{ label }}</div>
    <UiBar :segs="segs" :total="T" :incomplete="incomplete" :tone="ind ? 'ind' : ''" :done="done" thick />
    <div v-if="left || centre || right" class="ui-tbar-row">
      <span class="ui-tbar-t ui-tbar-l">{{ left }}</span><b class="ui-tbar-p">{{ centre }}</b><span class="ui-tbar-t ui-tbar-r">{{ right }}</span>
    </div>
    <div v-if="(skipped && skipLabel !== '') || failed" class="ui-tbar-lg">
      <span v-if="skipped && skipLabel !== ''"><i class="ui-sw-warn" />{{ skipLabel ?? 'skipped' }} {{ skipped }}</span>
      <span v-if="failed"><i class="ui-sw-err" />failed {{ failed }}</span>
    </div>
    <div v-if="counts" class="ui-tbar-n">
      <span v-for="([i, c, l, k], n) in counts" :key="n" :class="k && `ui-n-${k}`">
        <UiIcon :name="i" :size="14" /> <b>{{ c }}</b> {{ l }}
      </span>
    </div>
  </div>
</template>

<style>
/* the time bar: a label, the bar, one line under it, a legend, the counts */
.ui-tbar {
  display: flex;
  flex-direction: column;
  gap: 4px;
  width: 100%;
  min-width: 0;
}

.ui-tbar-lbl {
  color: var(--muted);
  font-size: 0.9rem;
  text-align: center;

  b {
    color: var(--text);
    font-weight: 600;
  }
}

.ui-tbar-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  gap: var(--ui-gap-l);
  align-items: center;
}

.ui-tbar-l {
  text-align: left;
}

.ui-tbar-t {
  overflow: hidden;
  color: var(--muted);
  font-size: 0.82rem;
  font-variant-numeric: tabular-nums;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-tbar-r {
  text-align: right;
}

.ui-tbar-p {
  min-width: 3ch;
  color: var(--text);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  text-align: center;
}

.ui-tbar-lg {
  display: flex;
  gap: 14px;
  justify-content: center;
  color: var(--muted);
  font-size: 0.78rem;

  span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  i {
    display: inline-block;
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .ui-sw-warn {
    background: var(--warn);
  }

  .ui-sw-err {
    background: var(--err);
  }
}

.ui-tbar-n {
  display: flex;
  gap: 16px;
  justify-content: center;
  color: var(--muted);
  font-size: 0.85rem;

  span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .ui-n-ok {
    color: var(--ok);
  }

  .ui-n-warn {
    color: var(--warn);
  }

  .ui-n-err {
    color: var(--err);
  }

  .ui-n-rd {
    color: var(--accent);
  }

  .ui-n-dlc {
    color: var(--muted);
  }
}
</style>
