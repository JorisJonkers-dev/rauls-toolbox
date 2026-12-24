<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Profile: where the setup starts. Every option is the same card: the tested profiles, Empty, and three ways in
     from outside (a Mod Organizer 2 profile, a collection file, a mod list from Nexus Mods). Picking MO2 opens its
     import at once. Next pressed with nothing picked turns red and shakes. -->
<script setup lang="ts">
import type { ChoiceMeta, Mark } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiChoice, UiPanel, UiStepNav } from '../ui'

type Opt = [value: string, title: string, text: string]

const v = computed(() => {
  tick()
  const W = G.S.wiz
  const ttwOk = W.ttw === 'added' || !!G.S.g.ttwInstalled
  /* the TTW part of a card's meta: red while TTW is not installed */
  const needsTtw = (needs: boolean): ChoiceMeta => {
    if (!needs) return []
    return [
      ttwOk
        ? 'requires TTW'
        : ['requires TTW', 'err'],
    ]
  }
  const marks: Record<string, Mark> = {}
  const cards: Opt[] = G.SEED.map((sd) => {
    marks[sd.id] = {
      icon: 'user',
      tag: 'Stable',
      meta: [
        `${sd.id === 'beaut'
          ? G.mlBeautiful().mods.filter((m) => m.on).length
          : sd.on.length} mods`,
        ...needsTtw(sd.ttw || sd.id === 'beaut'),
      ],
    }
    return [sd.id, sd.name, sd.blurb]
  })
  const mo2 = W.mo2 ?? null
  const from: Opt[] = [
    [
      'mo2',
      'MO2 import',
      mo2
        ? `${mo2.profile} · ${mo2.enabled} mods`
        : 'A Mod Organizer 2 profile.',
    ],
    ['nexus', 'Nexus Mods', 'Take a mod list from Nexus.'],
    ['mimport', 'Collection', 'Import one someone shared.'],
    ['empty', 'Empty', 'Every mod off. Build your own.'],
  ]
  const fromMarks: Record<string, Mark> = {
    mo2: { icon: 'archive' },
    nexus: { icon: 'dl' },
    mimport: { icon: 'box' },
    empty: { icon: 'plus' },
  }
  return {
    cards,
    marks,
    from,
    fromMarks,
    prof: W.prof ?? '',
    mo2,
  }
})
function pick(id: string): void {
  if (id === 'mo2' && !v.value.mo2) {
    act('mo2Open')
    return
  }
  act('wizProf', id)
}
</script>

<template>
  <UiPanel>
    <UiChoice :model-value="v.prof" :opts="v.cards" :marks="v.marks" :cols="3" keys="wizProf" label="Ready-made profiles" @pick="pick" />
    <UiChoice :model-value="v.prof" divided :opts="v.from" :marks="v.fromMarks" :cols="4" keys="wizProf" label="Or start from" @pick="pick" />
  </UiPanel>
  <UiStepNav :ready="!!v.prof" @back="act('wizBack')" @next="act('wizNext')" />
</template>
