<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One page of install options: the line saying which page, the big picture (a click shows it full size), and the
     options under it, two side by side. The install flow and the options a collection asks use it. -->
<script setup lang="ts">
import type { FomodModel } from '../legacy'
import { computed } from 'vue'
import { act } from '../made-up'
import { UiBigPicture, UiChoice, UiText } from '../ui'

const p = defineProps<{ m: FomodModel }>()
const on = computed(() => p.m.opts.filter((o) => o.on).map((o) => o.id))
const marks = computed(() => Object.fromEntries(p.m.opts.map((o) => [
  o.id,
  {
    tag: o.tag,
    note: o.note,
    lock: o.lock,
  },
])))
/* the option that changed: a radio gives the new one, a checkbox list the one that was ticked or unticked */
function change(id: string | undefined): void {
  const o = p.m.opts.find((x) => x.id === id)
  if (o) act(p.m.act, o.arg)
}
function ticks(v: string[]): void {
  change([
    ...v.filter((x) => !on.value.includes(x)),
    ...on.value.filter((x) => !v.includes(x)),
  ][0])
}
</script>

<template>
  <UiText :text="m.line" spacing="tight" />
  <UiBigPicture v-bind="m.pic" @zoom="act('picZoom')" />
  <UiChoice
    :label="m.group" :multi="m.kind === 'many'" :cols="2" :marks="marks"
    :model-value="on[0] ?? ''" :ticked="on" :opts="m.opts.map((o): [string, string, string] => [o.id, o.label, o.text])"
    @update:model-value="change" @update:ticked="ticks"
  />
</template>
