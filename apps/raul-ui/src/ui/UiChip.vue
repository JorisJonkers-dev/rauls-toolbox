<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's count chip: "X of Y verb" in its fixed slot (green when all, orange with warn, red with err), or a plain number. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{
  x?: number | undefined
  of?: number | undefined
  verb?: string | undefined
  n?: number | string | undefined
  warn?: boolean | undefined
  err?: boolean | undefined
  title?: string | undefined
  /* label: a quiet pill with free text (142 GB free) */
  label?: string | undefined
}>()
const tone = computed(() => p.of === undefined
  ? ''
  : `gcnt ${p.err
    ? 'ui-count-err'
    : p.warn
      ? 'ui-count-warn'
      : p.of > 0 && (p.x ?? 0) >= p.of
        ? 'ui-count-ok'
        : ''}`)
const text = computed(() => p.of === undefined
  ? String(p.n ?? '')
  : `${p.x ?? 0} of ${p.of} ${p.verb ?? ''}`)
</script>

<template>
<span v-if="label" class="ui-chip" :title="title">{{ label }}</span>
<span v-else class="ui-count" :class="tone" :title="title">{{ text }}</span>
</template>

<style>
/* a quiet label with free text has no look of its own: it is text */
.ui-chip {
  display: block;
}

/* the count "X of Y verb", or a plain number */
.ui-count {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  height: 20px;
  min-width: 22px;
  padding: 0 8px;
  border-radius: var(--ui-r-row);
  background: color-mix(in srgb, var(--text) 8%, transparent);
  color: var(--muted);
  font-size: 0.76rem;
  font-style: normal;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  white-space: nowrap;
  flex: none;

  &.ui-count-ok {
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    color: var(--ok);
  }

  &.ui-count-warn {
    background: color-mix(in srgb, var(--warn) 16%, transparent);
    color: var(--warn);
  }

  &.ui-count-err {
    background: color-mix(in srgb, var(--err) 16%, transparent);
    color: var(--err);
  }
}
</style>
