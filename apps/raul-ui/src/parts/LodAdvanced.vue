<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The advanced LOD settings of the LOD page, shown when its bar says so: a section with its warning, the one-time
     "I understand" that unlocks the risky settings, then every setting with its switch or its text. A text is saved as
     it is typed and the page draws again when the field is left. -->
<script setup lang="ts">
import type { AdvSetting } from '../legacy'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiCheckbox, UiField, UiNotice, UiSetRow, UiSetSection, UiSwitch, UiTag } from '../ui'

const UNDERSTAND = 'I understand that wrong values can leave distant land missing, slow or broken.'
const WARNING = 'These settings change how distant land is built. The defaults match the game’s own LOD. '
  + 'Change them only if you know what each one does. Wrong values can leave LOD missing, slow or broken in the game. '
  + 'Restore defaults undoes every change on this page.'

const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const un = !!G.S.g.lodUnderstood
  const row = (s: AdvSetting, locked: boolean): {
    id: string
    label: string
    help: string
    err: string
    sw: boolean
    value: string | boolean
    changed: boolean
    locked: boolean
  } => {
    const dflt = s[5]
      ?? (s[3] === 'sw'
        ? ''
        : s[3] === 'num'
          ? 'Default: decided at run time'
          : s[0] === 'worlds' || s[0].startsWith('inclusion')
            ? 'Default: none'
            : '')
    const hint = s[3] === 'names'
      ? (s[0] === 'terrain.texture_scales'
          ? 'Record id and number, like 0012AB34=2, with commas between'
          : 'Separate names with commas')
      : ''
    return {
      id: s[0],
      label: s[1],
      help: [
        s[2],
        [dflt, hint].filter(Boolean).join(' · '),
      ].filter(Boolean).join(' '),
      err: G.lodWarnText(p, s),
      sw: s[3] === 'sw',
      value: G.advVal(p, s),
      changed: G.advChanged(p, s),
      locked,
    }
  }
  return {
    open: !!G.U.secs.lodAdv,
    un,
    rows: [
      ...G.ADV_FREE.map((s) => row(s, false)),
      ...G.ADV_LOCKED.map((s) => row(s, !un)),
    ],
  }
})
</script>

<template>
  <UiSetSection
    v-if="v?.open" id="lod-adv" title="Advanced"
  >
    <UiNotice inline kind="warn" text="Warning" :details="WARNING" />
    <UiSetRow :label="UNDERSTAND" :help="v.un ? undefined : 'Tick the box above to change these settings.'">
      <UiCheckbox :model-value="v.un" :label="UNDERSTAND" @update:model-value="act('advUnderstand')" />
    </UiSetRow>
    <UiSetRow v-for="r in v.rows" :key="r.id" :label="r.label" :help="r.help" :err="r.err || undefined">
      <template v-if="r.changed" #before><UiTag label="Changed" tone="info" /></template>
      <UiSwitch
        v-if="r.sw" :model-value="!!r.value" :label="r.label" :dis="r.locked" @update:model-value="act('advSw', r.id)"
      />
      <UiField
        v-else :id="`adv-${r.id}`" compact mono :model-value="String(r.value)" :label="r.label" :dis="r.locked"
        @update:model-value="inp('advIn', $event ?? '', { id: r.id })" @blur="G.render()"
      />
    </UiSetRow>
  </UiSetSection>
</template>
