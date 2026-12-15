<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of label and value pairs (kv): the label muted on the left, the value on the right. A value may be a list of
     lines (one under the other); the third item of a pair says the value is a file name (code font). #value-<label>
     replaces one value. -->
<script setup lang="ts">
export type KvItem = [label: string, value: string | string[], mono?: boolean]
defineProps<{ items: KvItem[]; narrow?: boolean | undefined }>()
</script>

<template>
  <dl class="ui-kv" :class="{ 'ui-kv-narrow': narrow }">
    <template v-for="[l, v, mono] in items" :key="l">
      <dt>{{ l }}</dt>
      <dd :class="{ 'ui-kv-mono': mono }">
        <slot :name="`value-${l}`">
          <template v-if="Array.isArray(v)">
            <template v-for="(x, i) in v" :key="i"><br v-if="i">{{ x }}</template>
          </template>
          <template v-else>{{ v }}</template>
        </slot>
      </dd>
    </template>
  </dl>
</template>

<style>
.ui-kv {
  display: grid;
  grid-template-columns: 150px 1fr;
  gap: 6px 12px;
  font-size: 0.92rem;

  /* in the detail of a row the labels are narrower */
  &.ui-kv-narrow {
    grid-template-columns: 110px 1fr;
  }

  > dt {
    color: var(--muted);
  }

  > dd {
    margin: 0;
  }

  > .ui-kv-mono {
    font-family: var(--mono);
    font-size: 0.9em;
    cursor: text;
    user-select: text;
  }
}
</style>
