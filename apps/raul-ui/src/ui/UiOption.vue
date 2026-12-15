<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One option of an installer: a radio (pick one) or a checkbox (pick any), a picture of it, its name, why it is chosen and
     where the choice comes from. A locked option cannot be changed. The picture is drawn from hue, so each option has its
     own colour until the mod's real pictures are shown. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

defineProps<{
  kind: 'one' | 'many'
  on: boolean
  name: string
  hue: number
  why?: string | undefined
  /* tag: who chose it (WSG, Recommended, Required) */
  tag?: string | undefined
  lock?: boolean | undefined
}>()
const emit = defineEmits<{ pick: [] }>()
</script>

<template>
  <div
    class="ui-opt" :class="{ 'ui-opt-lock': lock }" :role="kind === 'one' ? 'radio' : 'checkbox'" :aria-checked="on" tabindex="0"
    @click="emit('pick')" @keydown.enter.prevent="emit('pick')" @keydown.space.prevent="emit('pick')"
  >
    <span class="ui-opt-chk" :class="[`ui-opt-chk-${kind}`, { 'ui-opt-chk-on': on }]"><UiIcon v-if="on" name="check" :size="12" /></span>
    <span class="ui-opt-thumb" :style="{ background: `linear-gradient(135deg,hsl(${hue},40%,35%),hsl(${hue + 60},45%,22%))` }" />
    <span class="ui-opt-nm">{{ name }}<UiIcon v-if="lock" name="lock" :size="12" tone="muted" /></span>
    <span class="ui-opt-why" :title="why">{{ why }}</span>
    <span><UiTag v-if="tag && on" :label="tag" /></span>
  </div>
</template>

<style>
/* one option of a choice: a mark, a picture, its name, where the choice comes from, and who chose it */
.ui-opt {
  display: grid;
  grid-template-columns: 22px 36px minmax(120px, 200px) minmax(0, 1fr) 120px;
  gap: var(--ui-gap-l);
  align-items: center;
  min-height: 44px;
  cursor: pointer;
  padding: 0 var(--ui-gap-m);
  border-bottom: 1px solid var(--line);

  &:hover {
    background: var(--hover);
  }

  &.ui-opt-lock {
    cursor: default;
    opacity: 0.8;
  }
}

.ui-opt-chk {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  border: 2px solid var(--muted);
  color: var(--on-accent);

  &.ui-opt-chk-one {
    border-radius: 50%;
  }

  &.ui-opt-chk-many {
    border-radius: var(--ui-r-thumb);
  }

  &.ui-opt-chk-on {
    border-color: var(--accent);
    background: var(--accent);
  }
}

.ui-opt-thumb {
  width: 36px;
  height: 28px;
  border-radius: var(--ui-r-thumb);
}

.ui-opt-why {
  overflow: hidden;
  color: var(--muted);
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
