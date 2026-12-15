<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one icon: 24 px grid, 1.6 px stroke, round caps, in the current text colour. name is a key of icons.ts. -->
<script setup lang="ts">
import { computed } from 'vue'
import { ICONS } from './icons'

const p = withDefaults(defineProps<{
  name: string
  size?: number | undefined
  cls?: string | undefined
  /* tone: the icon in a colour of its own (the meaning of a line: done, a warning, a failure, quiet) */
  tone?: 'ok' | 'warn' | 'err' | 'info' | 'acc' | 'muted' | undefined
}>(), { size: 18, cls: '' })
const inner = computed(() => ICONS[p.name] ?? '')
/* spin is the turning icon of work that goes on; every other name is the caller's own class */
const classes = computed(() => p.cls.split(' ').filter(Boolean).map((c) => c === 'spin'
  ? 'ui-icon-spin'
  : c))
</script>

<template>
  <svg
    class="ui-icon" :class="[classes, tone && `ui-icon-tone-${tone}`]" :width="size" :height="size" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" v-html="inner"
  />
</template>

<style>
.ui-icon {
  flex: none;
  display: inline-block;
  vertical-align: -3px;
}

.ui-icon-tone-ok {
  color: var(--ok);
}

.ui-icon-tone-warn {
  color: var(--warn);
}

.ui-icon-tone-err {
  color: var(--err);
}

.ui-icon-tone-acc {
  color: var(--accent);
}

.ui-icon-tone-info,
.ui-icon-tone-muted {
  color: var(--muted);
}

.ui-icon-spin {
  animation: ui-icon-spin 1s linear infinite;
}

@keyframes ui-icon-spin {
  to {
    transform: rotate(360deg);
  }
}

@keyframes ui-icon-pulse {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.35;
  }
}

/* no motion: the turning icon pulses instead */
@media (prefers-reduced-motion: reduce) {
  .ui-icon-spin {
    animation: ui-icon-pulse 1.6s ease-in-out infinite;
  }
}

:root[data-motion="0"] .ui-icon-spin {
  animation: ui-icon-pulse 1.6s ease-in-out infinite;
}
</style>
