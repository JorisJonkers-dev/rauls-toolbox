<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What the plugins of the open profile need from each other: a plugin that is not there, or is off, with the plugins that need it and
     the mod of the list that brings it. -->
<script setup lang="ts">
import type { Of } from '../opened'
import type { Which } from './lists'
import { computed } from 'vue'
import { UiEmpty, UiGroup, UiRow, UiStatus } from '../../ui'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { useRead } from '../reads'

const p = defineProps<{ of: Of; which: Which }>()
const masters = useRead('modlist_masters', () => ({
  ...p.of,
  ...p.which,
}))
const missing = computed(() => masters.value?.missing ?? [])
</script>

<template>
  <PageWait v-if="!masters.value" :wait="waitOf(masters)" />
  <UiEmpty
    v-else-if="!missing.length" text="Nothing is missing"
    :detail="masters.value.plugins.length ? 'Every plugin of the profile has the plugins that it needs.' : 'No plugin of the profile needs another one.'"
  />
  <UiGroup v-else title="Not there, or off" :parts="{ lead: '24px' }" :foldable="false">
    <UiRow
      v-for="one in missing" :key="one.master" :name="one.master" :sub="`Needed by ${one.plugins.join(', ')}`"
      :note="one.brought_by ? `From ${one.brought_by}` : 'No mod of the list brings it'"
    >
      <template #lead><UiStatus kind="err" title="Missing" /></template>
    </UiRow>
  </UiGroup>
</template>
