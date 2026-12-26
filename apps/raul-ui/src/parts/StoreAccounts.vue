<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The stores that sold the game, a tall row each: whether somebody is signed in, which games the account owns, and until when that
     counts. Signing in is a dialog of its own. The demo cannot sign in, because nobody has to give a page of the web a password. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import type { StoreName } from './stores'
import { computed, ref } from 'vue'
import SignInDialog from '../dialogs/SignInDialog.vue'
import { isBusy, plainText, useRun, useSignIn } from '../service'
import { UiAvatar, UiButton, UiMore, UiNotice, UiRow, UiStatus, UiTag } from '../ui'
import { changes } from './change'
import { endOf } from './jobRun'
import { useRead } from './reads'
import { STORES } from './stores'

const PARTS: RowParts = {
  lead: '40px',
  tags: 'max-content',
  acts: 'max-content',
  menu: true,
}
const GAMES = { 'new-vegas': 'Fallout: New Vegas', 'fallout3': 'Fallout 3' }
const status = useRead('account_status', () => ({}))
const renew = useRun('account_renew')
const busy = computed(() => isBusy(renew.value.phase))
const signIn = useSignIn()
const open = ref<StoreName | null>(null)
const day = (seconds: number): string => new Date(seconds * 1000).toLocaleDateString([], { dateStyle: 'medium' })
type One = NonNullable<typeof status.value>['stores'][number]
function lineOf(one: One): string {
  const games = one.check?.games.map((game) => GAMES[game])
  const owns = one.check && games
    ? `The account owns ${games.join(' and ') || 'neither game'}. The check of ${day(one.check.checked_at)} counts until ${day(one.check.valid_until)}.`
    : one.signed_in
      ? 'The games of the account are not checked yet.'
      : 'Sign in to show that you own the game.'
  return one.problem
    ? `${owns} ${plainText(one.problem)}`
    : owns
}
function itemsOf(one: One): MenuItem[] {
  return [
    {
      label: 'Sign out…',
      icon: 'trash',
      danger: true,
      run: () => void changes.ask({
        job: 'account_logout',
        request: { steam: one.store === 'steam', gog: one.store === 'gog' },
        title: `Sign out of ${STORES[one.store]}?`,
        ok: 'Sign out',
        danger: true,
      }),
    },
  ]
}
/* what keeps the open Instance and the others from starting */
const stuck = computed(() => status.value?.instances.filter((one) => !one.valid_until) ?? [])
const failed = computed(() => {
  const end = endOf(renew.value)
  return end?.kind === 'err'
    ? end.why || end.title
    : ''
})
</script>

<template>
  <UiNotice v-if="status.error" kind="err" :text="status.error" />
  <UiRow v-for="one in status.value?.stores ?? []" :key="one.store" :parts="PARTS" tall :sub="lineOf(one)">
    <template #lead><UiAvatar :name="one.signed_in ? STORES[one.store] : undefined" icon="user" /></template>
    <template #name>{{ STORES[one.store] }}</template>
    <template #tags>
      <UiStatus v-if="busy && one.signed_in" kind="run" label="Checking…" />
      <UiTag v-else-if="one.signed_in" label="Signed in" tone="ok" />
    </template>
    <template #acts>
      <UiButton v-if="one.signed_in" sm icon="refresh" label="Check again" :dis="busy" @click="renew.start({ if_due: false })" />
      <UiButton v-else-if="signIn" sm icon="user" label="Sign in" @click="open = one.store" />
    </template>
    <template #menu><UiMore v-if="one.signed_in || one.check" :items="itemsOf(one)" title="More: sign out" /></template>
  </UiRow>
  <UiNotice v-if="failed" kind="err" :text="failed" />
  <UiNotice v-for="one in stuck" :key="one.instance" kind="warn" :text="`${one.instance} does not start with the engine of this project`" :details="plainText(one.why ?? '')" />
  <UiNotice v-if="status.value?.notice" kind="warn" :text="plainText(status.value.notice)" />
  <SignInDialog v-if="open" :store="open" @close="open = null" />
</template>
