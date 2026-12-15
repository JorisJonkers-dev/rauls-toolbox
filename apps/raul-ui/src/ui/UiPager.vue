<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's paginator: shown count, Prev, the page numbers with an ellipsis, Next, rows per page. Nothing when one
     page of the smallest size holds everything. v-model:page (from 0) and v-model:size; the list slices with pageSlice(). -->
<script setup lang="ts">
import { computed } from 'vue'
import { PAGE_SIZES } from './list'
import UiButton from './UiButton.vue'
import UiSelect from './UiSelect.vue'

const p = defineProps<{ total: number }>()
const page = defineModel<number | undefined>('page', { default: 0 })
const size = defineModel<number | undefined>('size', { default: 10 })
const per = computed(() => size.value ?? 10)
const pages = computed(() => Math.max(1, Math.ceil(p.total / per.value)))
const cur = computed(() => Math.min(page.value ?? 0, pages.value - 1))
const a = computed(() => cur.value * per.value)
const b = computed(() => Math.min(p.total, a.value + per.value))
const nums = computed(() => {
  const out: number[] = []
  for (let i = 0; i < pages.value; i++) {
    if (i === 0 || i === pages.value - 1 || Math.abs(i - cur.value) <= 1) out.push(i)
    else if (out[out.length - 1] !== -1) out.push(-1)
  }
  return out
})
function setSize(v: string): void {
  size.value = Number.parseInt(v, 10)
  page.value = 0
}
</script>

<template>
  <nav v-if="total > PAGE_SIZES[0]" class="ui-pager" aria-label="Pages">
    <span class="ui-pager-c">{{ `${a + 1}-${b} of ${total}` }}</span>
    <span class="ui-pager-n">
      <UiButton kind="ghost" sm icon="back" label="Prev" :dis="cur === 0" @click="page = cur - 1" />
      <template v-for="(i, n) in nums" :key="n">
        <span v-if="i < 0" class="ui-pager-e">…</span>
        <button v-else type="button" class="ui-pager-b" :aria-current="i === cur ? 'page' : 'false'" @click="page = i">{{ i + 1 }}</button>
      </template>
      <UiButton kind="ghost" sm trail="chev" label="Next" :dis="cur >= pages - 1" @click="page = cur + 1" />
    </span>
    <UiSelect
      :model-value="`${per} per page`" :opts="PAGE_SIZES.map((x) => `${x} per page`)" label="Rows per page"
      @update:model-value="setSize"
    />
  </nav>
</template>

<style>
.ui-pager {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ui-gap-l);
  padding: 10px var(--ui-gap-s) 2px;
}

/* which rows these are, in a fixed width so the buttons do not move */
.ui-pager-c {
  min-width: 90px;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}

.ui-pager-n {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-s);
  margin: 0 auto;
}

.ui-pager-e {
  padding: 0 var(--ui-gap-s);
  color: var(--muted);
}

.ui-pager-b {
  min-width: 32px;
  height: var(--btn-hs);
  border-radius: var(--btn-r);
  background: none;
  color: var(--muted);
  font-variant-numeric: tabular-nums;

  &:hover {
    color: var(--text);
  }

  &[aria-current="page"] {
    background: var(--sel);
    color: var(--text);
  }
}
</style>
