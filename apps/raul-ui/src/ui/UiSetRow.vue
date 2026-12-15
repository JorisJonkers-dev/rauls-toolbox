<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One setting: its label on the left (with a muted status, e.g. Needs engine support), its control on the right.
     state: the word before a switch (On, Off). The control goes in #default; #before holds a button before it. -->
<script setup lang="ts">
import UiStatus from './UiStatus.vue'

defineProps<{
  label: string
  need?: string | undefined
  state?: string | undefined
  title?: string | undefined
  /* help: what the setting does, a muted line under the label; err: a problem with its value, under that */
  help?: string | undefined
  err?: string | undefined
  /* forId: the label belongs to this field (a click on it focuses it); mono: the label is a name in the code font;
     dim: the setting cannot be changed; hl: the row is picked out */
  forId?: string | undefined
  mono?: boolean | undefined
  dim?: boolean | undefined
  hl?: boolean | undefined
}>()
</script>

<template>
  <div class="ui-setrow" :class="{ 'ui-hl': hl }">
    <component :is="forId ? 'label' : 'span'" class="ui-setrow-l" :class="{ 'ui-dim': dim, 'ui-mono': mono }" :for="forId" :title="title">{{ label }}<UiStatus v-if="need" kind="off" :label="need" inline /><span v-if="help" class="ui-help">{{ help }}</span><span v-if="err" class="ui-err"><UiStatus kind="err" :label="err" inline /></span></component>
    <span class="ui-setrow-c"><slot name="before" /><span v-if="state" class="ui-setrow-s">{{ state }}</span><slot /></span>
  </div>
</template>

<style>
.ui-setrow {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  min-height: 48px;
  padding: 6px 16px;
  border-bottom: 1px solid var(--line);
  transition: background-color 0.12s;

  &:last-child {
    border-bottom: 0;
  }

  /* the setting under the pointer */
  &:hover {
    background: color-mix(in srgb, var(--text) 3%, transparent);
  }

  svg {
    flex: none;
  }

  &.ui-hl {
    border-radius: var(--ui-r-row);
    background: var(--sel);
  }

  > .ui-setrow-l {
    flex: 1;
    min-width: 0;

    &.ui-dim {
      color: var(--muted);
    }

    /* a name in the code font */
    &.ui-mono {
      font-family: var(--mono);
      font-size: 0.88rem;
      cursor: text;
      user-select: text;
    }

    /* the help line sits under the label */
    > .ui-help,
    > .ui-err {
      display: block;
      font-size: 0.85rem;
    }

    > .ui-help {
      color: var(--muted);
    }
  }

  > .ui-setrow-c {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--ui-gap-m);
    min-width: 240px;

    > .ui-setrow-s {
      min-width: 24px;
      margin-right: var(--ui-gap-m);
      color: var(--muted);
      font-size: 0.86rem;
      text-align: right;
    }
  }
}
</style>
