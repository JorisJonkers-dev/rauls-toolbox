<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's tag: a quiet label without a state (Latest, Current, Bundle). A state is a UiStatus, not a tag. -->
<script setup lang="ts">
import { computed, inject } from 'vue'
import { PLACE, toValue } from './context'
import UiIcon from './UiIcon.vue'

const props = withDefaults(defineProps<{ label: string; tone?: '' | 'acc' | 'ok' | 'info' | 'warn' | 'err' | undefined; icon?: string | undefined; iconSize?: number | undefined }>(), { tone: '', iconSize: 14 })
const place = inject(PLACE, undefined)
/* in a list row a tag is one step above the row */
const inRow = computed(() => ['row', 'row-open'].includes(toValue(place) ?? ''))
const cls = computed(() => [
  props.tone && `ui-tag-${props.tone}`,
  { 'ui-tag-in-row': inRow.value },
])
</script>

<template>
<span class="ui-tag" :class="cls"><UiIcon v-if="icon" :name="icon" :size="iconSize" />{{ label }}</span>
</template>

<style>
.ui-tag {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);
  height: 20px;
  padding: 0 7px;
  border-radius: var(--ui-r-tag);
  background: var(--bg);
  color: var(--muted);
  font-size: 0.84rem;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;

  > svg {
    flex: none;
    display: block;
  }

  &.ui-tag-ok {
    background: var(--ui-tint-ok);
    color: var(--ok);
  }

  &.ui-tag-warn {
    background: var(--ui-tint-warn);
    color: var(--warn);
  }

  &.ui-tag-err {
    background: var(--ui-tint-err);
    color: var(--err);
  }

  &.ui-tag-acc {
    background: var(--ui-tint-acc);
    color: var(--accent);
  }

  /* info is neutral, not blue */
  &.ui-tag-info {
    background: var(--raise2);
    color: var(--muted);
  }

  /* in a list row every tag is one step above the row, whatever its tone */
  &.ui-tag-in-row {
    background: var(--raise2);
  }
}

:root[data-hc="1"] .ui-tag {
  border: 1px solid var(--line);
}
</style>
