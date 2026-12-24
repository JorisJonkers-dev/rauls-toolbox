<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- System, built only from the shared components. Updates: the notices and job cards of a check or an update, then the load order
     rules, the Toolbox and the engine as rows that open their release notes. Folders: where the game and the storage are. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import type { Release, RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { clean, opened, typed } from '../parts/folders'
import { jobOf, stepBar } from '../parts/jobs'
import PageActs from '../parts/PageActs.vue'
import {
  UiButton,
  UiChangelog,
  UiDetail,
  UiFolder,
  UiIcon,
  UiJobCard,
  UiNotice,
  UiPage,
  UiPageBar,
  UiPanel,
  UiRow,
  UiRows,
  UiStatus,
} from '../ui'

const ROW: RowParts = {
  lead: '24px',
  meta: ['300px'],
  acts: '200px',
  chev: true,
}
const TB_STEPS = [
  'Downloading',
  'Checking the download',
  'Installing the parts',
  'Restarting Raul’s Toolbox',
]
const k4 = (p: number): number => Math.min(3, Math.floor(p * 4))

interface PartRow {
  id: string
  name: string
  role: string
  icon: string
  eng: boolean
  upd: boolean
  state: [kind: string, label: string]
  open: boolean
  releases: Release[]
  back: { label: string; act: string } | null
  go: { act: string; title: string; dev: boolean } | null
}

const v = computed(() => {
  tick()
  const { S, U, J } = G
  const g = S.g
  const chk = !!J.check
  const up = jobOf('update')
  const engup = jobOf('engup')
  const dev = G.isDev()
  const avail = G.updAvail()
  const engUpd = G.engUpd()
  const tb = G.TB()
  const nw = G.engNw()
  const lines = [
    avail
      ? `Raul's Toolbox ${tb.nw}`
      : '',
    engUpd
      ? `engine ${nw}`
      : '',
  ].filter(Boolean)
  const updLine = `${lines.join(' and ')} ${lines.length > 1
    ? 'are'
    : 'is'} ready`
  const status: [string, string] = chk
    ? ['run', 'Checking for updates…']
    : up
      ? ['run', 'Updating']
      : U.updErr
        ? ['warn', 'The update check could not finish']
        : dev
          ? ['info', 'Development build']
          : avail
            ? ['info', 'Update available']
            : ['ok', 'Up to date']
  const buttons: ActBtn[] = chk
    ? []
    : up
      ? [
          {
            label: 'Cancel',
            kind: 'ghost',
            act: 'cancelJob',
            arg: 'update',
          },
        ]
      : [
          {
            label: 'Check again',
            kind: 'sec',
            act: 'checkUpdates',
            icon: 'refresh',
            tour: 'system-check',
          },
          { label: 'Technical info', kind: 'ghost', act: 'sysTech' },
          ...(avail || engUpd
            ? [
                {
                  label: U.updErr || U.engErr
                    ? 'Try again'
                    : 'Update all',
                  kind: 'primary' as const,
                  act: 'updateAll',
                  tour: 'system-update-all',
                  dis: !!engup,
                  title: updLine,
                },
              ]
            : []),
        ]
  /* a row per part: the Toolbox and the engine */
  const rows: PartRow[] = G.parts().filter((c) => c.id === 'toolbox' || c.id === 'engine').map((c) => {
    const eng = c.id === 'engine'
    const cur = eng
      ? g.engine
      : c.cur
    const upd = !dev && G.vcmp(c.nw, cur) > 0
    const prev = eng
      ? g.engPrev
      : g.tbPrev
    const busy = eng
      ? !!engup
      : !!up
    return {
      id: c.id,
      name: c.n,
      role: c.role,
      icon: c.icon,
      eng,
      upd,
      state: upd
        ? ['dl', `Update available · ${cur} → ${c.nw}`]
        : ['ok', `Up to date · ${eng
            ? G.engShown(cur)
            : dev
              ? G.tbShown(G.tbNow())
              : cur}`],
      open: U.vopen === c.id,
      releases: c.v.map(([version, date, ls]): Release => ({
        version,
        date,
        tag: G.vcmp(version, cur) > 0
          ? {
              label: eng ? 'In the engine update' : 'With the update',
              kind: 'info',
            }
          : version === cur
            ? { label: 'Installed', kind: 'ok' }
            : undefined,
        lines: ls,
      })),
      back: prev && !busy
        ? {
            label: `Go back to ${prev}…`,
            act: eng ? 'engBack' : 'tbBack',
          }
        : null,
      go: upd && !busy
        ? {
            act: eng ? 'engUpdate' : 'update',
            title: `Update to ${c.nw}`,
            dev: eng && c.nw.includes('-dev'),
          }
        : null,
    }
  })
  const ml = !!J.ml
  const mlOpen = U.vopen === 'ml'
  const mlLog: [string, string][] = [
    [
      'Rules',
      g.mlNew ? '+14 rules, 3 changed, 2 removed since your copy' : '+9 rules, 2 changed, 1 removed in the last update',
    ],
    [
      'Masterlist',
      g.mlNew
        ? 'version 7.4.2, published today'
        : `version 7.4.1, published ${G.ago(g.mlAt)}`,
    ],
    ['Order', 'Plugins keep their order; only the rule list changes'],
    ['Groups', 'New group “Late fixes” sorts after the weather mods'],
    ['Check', 'Nothing in your load order breaks with these rules'],
  ]
  return {
    tab: U.ptab?.system === 'f'
      ? 'f'
      : 'u',
    status,
    checked: !chk && g.lastCheck
      ? `Checked ${G.ago(g.lastCheck)}`
      : '',
    buttons,
    chk,
    up,
    upTitle: `Updating to ${tb.nw}`,
    upStep: up
      ? `Step ${k4(up.p) + 1} of 4 · ${TB_STEPS[k4(up.p)]}`
      : '',
    updErr: !!U.updErr,
    engup,
    engTitle: `Updating the engine to ${nw}`,
    engStep: engup
      ? `Step ${k4(engup.p) + 1} of 4 · ${[
        'Downloading',
        'Checking the download',
        `Installing next to ${g.engine}`,
        'Checking that it starts',
      ][k4(engup.p)]}`
      : '',
    engine: g.engine,
    engErr: !!U.engErr,
    dev,
    devWhy: G.DEV_WHY,
    justUpdated: !!U.justUpdated && !chk && !up && !U.updErr,
    tbNw: tb.nw,
    tbCur: tb.cur,
    quiet: !chk && !up && !engup,
    rows,
    ml: {
      open: mlOpen,
      busy: ml,
      isNew: !!g.mlNew,
      state: ml
        ? ['run', 'Updating…']
        : g.mlNew
          ? ['dl', 'Update available · new rules']
          : ['ok', `Up to date · updated ${G.ago(g.mlAt)}`],
      log: mlLog,
    },
    folders: [
      {
        id: 'fnv',
        label: 'Fallout: New Vegas',
        path: clean(g.gamePath),
        state: g.gameOk
          ? 'ok'
          : 'err',
        why: g.gameOk
          ? 'Found'
          : 'Not found',
      },
      {
        id: 'fo3',
        label: 'Fallout 3',
        path: clean(g.fo3Path),
        state: g.fo3Path
          ? 'ok'
          : 'warn',
        why: g.fo3Path
          ? 'Found'
          : 'Optional',
      },
      {
        id: 'store',
        label: 'Toolbox storage',
        path: clean(g.storePath),
        state: 'ok',
        why: `${g.storeFree} GB free`,
      },
    ] as const,
    storeFree: g.storeFree ?? 0,
  }
})
</script>

<template>
  <UiPage id="system">
    <template #bar>
      <UiPageBar
        icon="versions" title="System" :note="v.checked" :tab="v.tab" :tabs="[['u', 'Updates'], ['f', 'Folders']]"
        @update:tab="act('ptab', `system:${$event}`)"
      >
        <template #status><UiStatus :kind="v.status[0]" :label="v.status[1]" /></template>
        <template #actions><PageActs :buttons="v.buttons" /></template>
      </UiPageBar>
    </template>

    <template v-if="v.tab === 'u'">
      <UiNotice v-if="v.chk" kind="acc" spin text="Checking for updates…" />
      <UiJobCard v-else-if="v.up" kind="refresh" :title="v.upTitle" :bar="stepBar(v.up, v.upStep)" />
      <UiNotice
        v-else-if="v.updErr" kind="err" text="The download stopped"
        details="The server didn't answer. Your current version is untouched."
      >
        <template #more>
          <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" arg="update" />
          <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
        </template>
      </UiNotice>
      <UiJobCard
        v-if="v.engup" kind="refresh" :title="v.engTitle" :bar="stepBar(v.engup, v.engStep)"
        :note="`The game keeps running on ${v.engine} until the next start.`"
      />
      <UiNotice
        v-else-if="v.engErr" kind="err" text="The engine update stopped"
        :details="`${v.engine} is still in use and untouched.`"
      >
        <template #action><UiButton kind="primary" label="Try again" act="engUpdate" /></template>
      </UiNotice>
      <UiNotice v-if="v.dev && v.quiet" kind="info" text="Updates come from elsewhere" :details="v.devWhy" />
      <UiNotice
        v-if="v.justUpdated" kind="ok" :text="`Updated to ${v.tbNw}`"
        :details="`The change list is under Raul's Toolbox below. ${v.tbCur} is kept, so you can go back.`"
      />

      <UiRows>
        <UiRow
          :parts="ROW" name="Load order rules" sub="Keeps mods in the right order" click chev :open="v.ml.open"
          @open="act('vopen', 'ml')"
        >
          <template #lead><UiIcon name="load" :size="20" /></template>
          <template #meta0><UiStatus :kind="v.ml.state[0]" :label="v.ml.state[1]" /></template>
          <template #acts>
            <UiButton v-if="v.ml.isNew || v.ml.busy" sm icon="dl" label="Update" act="mlUpdate" :dis="v.ml.busy" />
          </template>
          <template #detail><UiDetail title="What’s new" :items="v.ml.log" /></template>
        </UiRow>
        <UiRow
          v-for="r in v.rows" :key="r.id" :parts="ROW" :name="r.name" :sub="r.role" click chev :open="r.open"
          @open="act('vopen', r.id)"
        >
          <template #lead><UiIcon :name="r.icon" :size="20" /></template>
          <template #meta0><UiStatus :kind="r.state[0]" :label="r.state[1]" /></template>
          <template #acts>
            <UiStatus v-if="r.go?.dev" kind="warn" label="Dev build" />
            <UiButton v-if="r.go" sm icon="dl" label="Update" :act="r.go.act" :title="r.go.title" />
            <UiButton v-if="r.back" kind="ghost" sm icon="undo" :label="r.back.label" :act="r.back.act" />
          </template>
          <template #detail>
            <UiChangelog :releases="r.releases" :title="r.eng ? undefined : 'What’s new'" />
          </template>
        </UiRow>
      </UiRows>
    </template>

    <UiPanel v-else>
      <UiFolder
        v-for="f in v.folders" :id="`sys-${f.id}`" :key="f.id" :label="f.label" :path="f.path" none="Not set"
        :state="f.state" :why="f.id === 'store' ? undefined : f.why"
        :space="f.id === 'store' ? { free: v.storeFree, need: 30 } : undefined" @commit="typed(f.id, $event)"
        @browse="act('pickFolder', f.id)" @open="opened(f.path)"
      />
    </UiPanel>
  </UiPage>
</template>
