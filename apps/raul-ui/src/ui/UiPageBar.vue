<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one page bar (approved B): icon, title, chips, status, actions on the right; then the tabs; then the list tools,
     search on the left and filters floating right. The status is a text, or the #status slot (UiStatus), and an optional muted note after it. tabs: [id, label, count?]; v-model:tab is the current tab id; back shows the Back button, which emits back. -->
<script setup lang="ts">
import type { Tab } from './UiTabs.vue'
import { computed } from 'vue'
import { providePlace, useArea } from './context'
import UiButton from './UiButton.vue'
import UiChip from './UiChip.vue'
import UiIcon from './UiIcon.vue'
import UiTabs from './UiTabs.vue'

const props = defineProps<{
  icon?: string | undefined
  title: string
  status?: string | undefined
  /* note: a muted line after the status (Checked 2 min ago) */
  note?: string | undefined
  back?: boolean | undefined
  /* tabs: [id, label, count, dot]: the dot is the shared attention dot with its reason */
  tabs?: [string, string, (number | undefined)?, ({ sev: 'warn' | 'err'; why: string } | undefined)?][] | undefined
  /* count: the result count of the list tools, after the filters (3 versions, 2 of 5) */
  count?: string | undefined
}>()

const emit = defineEmits<{ back: [] }>()

providePlace('pbar')
const onPage = useArea() === 'page'

const tab = defineModel<string | undefined>('tab')
const tabList = computed<Tab[]>(() => (props.tabs ?? []).map(([id, label, n, dot]) => ({ id, label, n, dot })))
</script>

<template>
  <div class="ui-pbar" :class="{ 'ui-pbar-tabs': tabs && tabs.length, 'ui-pbar-page': onPage }">
    <div class="ui-pbl1">
      <UiButton v-if="back" kind="ghost" icon="back" title="Back" @click="emit('back')" />
      <span v-else-if="icon" class="ui-pbi"><UiIcon :name="icon" :size="18" /></span>
      <h1 class="ui-pbt">{{ title }}</h1>
      <slot name="chips" />
      <span v-if="status || $slots.status || note" class="ui-pbs">
        <slot name="status">{{ status }}</slot><span v-if="note" class="ui-pbn">{{ note }}</span>
      </span>
      <span class="ui-pbsp" />
      <slot name="actions" />
    </div>
    <UiTabs v-if="tabs && tabs.length" v-model="tab" :tabs="tabList" bar />
    <div v-if="$slots.search || $slots.filters" class="ui-pblist">
      <slot name="search" /><span class="ui-pbsp" /><slot name="filters" />
      <UiChip v-if="count" :n="count" class="ui-pbcount" role="status" />
    </div>
  </div>
</template>

<style>
.ui-pbar {
  display: flex;
  flex-direction: column;
  border-bottom: 1px solid var(--line);
  background: var(--bg);

  /* on an app page the bar sticks to the top of the scrolling page and runs to its edges */
  &.ui-pbar-page {
    position: sticky;
    top: calc(-1 * var(--pad));
    z-index: 30;
    margin: 0 calc(-1 * var(--gut, var(--pad)));
    padding: 0 var(--gut, var(--pad));
  }
}

.ui-pbl1 {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 52px;

  /* a narrow window: what does not fit beside the title goes under it */
  @container (max-width: 760px) {
    flex-wrap: wrap;
    padding: 8px 0;
  }
}

.ui-pbi {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  border-radius: var(--ui-r-pbi);
  background: var(--raise2);
  color: var(--accent);
}

.ui-pbt {
  min-width: 0;
  margin: 0;
  overflow: hidden;
  font-size: 1.2rem;
  font-weight: 750;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ui-pbs {
  display: inline-flex;
  align-items: center;
  gap: var(--ui-gap-m);
  min-width: 0;
  overflow: hidden;
  color: var(--muted);
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* a quiet line after the status */
.ui-pbn {
  color: var(--muted);
}

.ui-pbsp {
  flex: 1;
}

.ui-pblist {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  margin-bottom: -1px;
  padding: 6px 0 var(--ui-gap-m);

  .ui-pbar-tabs > & {
    padding-top: var(--ui-gap-m);
    border-top: 1px solid var(--line);
  }
}

.ui-pbcount {
  margin-left: var(--ui-gap-m);
  padding: 0 10px;
  white-space: nowrap;
}
</style>
