<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Signing in to a store: what it asks, one thing at a time, and the field for the answer. What is typed is handed over once: the field
     is empty before the call, so the page holds it no longer. Closing it ends the sign-in. -->
<script setup lang="ts">
import type { StoreName } from '../parts/stores'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { endOf } from '../parts/jobRun'
import { askedNow, STORES } from '../parts/stores'
import { isBusy, plainText, useRun, useSignIn } from '../service'
import { UiButton, UiDialog, UiField, UiNotice, UiQr, UiStatus, UiText } from '../ui'

const p = defineProps<{ store: StoreName }>()
const emit = defineEmits<{ close: [] }>()
const name = computed(() => STORES[p.store])
const signIn = useSignIn()
const run = useRun('account_login')
const password = ref(false)
const typed = ref('')
/* how many questions there were at the last answer: until the next one the store looks at it */
const answered = ref(0)
const broken = ref('')
/* the run is one for the whole window: until this dialog has begun its own, it is about a sign-in that is ending */
const begun = ref(false)
let closed = false
const busy = computed(() => !begun.value || isBusy(run.value.phase))
const now = computed(() => askedNow(begun.value
  ? run.value.parts
  : []))
const count = computed(() => run.value.dropped + run.value.parts.length)
const waits = computed(() => busy.value && answered.value === count.value)
const end = computed(() => endOf(run.value))
/* the store has to hear first that an earlier sign-in ends. The dialog can be closed while it does. */
async function start(way: boolean): Promise<void> {
  begun.value = false
  await run.cancel()
  await run.ended()
  if (closed) return
  begun.value = true
  password.value = way
  typed.value = ''
  answered.value = 0
  broken.value = ''
  void signIn?.start({
    steam: p.store === 'steam',
    gog: p.store === 'gog',
    password: way,
  })
}
function send(): void {
  const text = typed.value
  if (!text.trim() || waits.value) return
  typed.value = ''
  broken.value = ''
  answered.value = count.value
  signIn?.answer(text).catch((error: unknown) => {
    broken.value = error instanceof Error
      ? error.message
      : String(error)
    /* nobody looks at it, so the field takes it once more */
    answered.value = 0
  })
}
function open(address: string): void {
  window.open(address, '_blank', 'noopener')
}
const LABELS: Record<string, string> = {
  open: 'The address of the empty page',
  name: 'Name of the account',
  password: 'Password',
  code: 'Code',
}
/* another question: what was typed for the one before is no answer to it */
watch(() => now.value.asked?.step, () => {
  typed.value = ''
})
onBeforeUnmount(() => {
  closed = true
  typed.value = ''
  void run.cancel()
})
void start(false)
</script>

<template>
  <UiDialog :title="`Sign in to ${name}`" @close="emit('close')">
    <template v-if="busy">
      <UiText v-if="now.asked" spacing="block" :text="`${now.asked.says}.`" />
      <template v-if="now.asked?.rows.length"><UiQr :rows="now.asked.rows" :label="`The code for the ${name} app`" /></template>
      <UiField
        v-if="now.asked?.asks" id="storeAnswer" v-model="typed" :label="LABELS[now.asked.step] ?? 'Answer'"
        :type="now.asked.hidden ? 'password' : 'text'" :reveal="now.asked.hidden" :dis="waits" :error="broken || (waits ? '' : now.wrong)" @enter="send"
      />
      <UiStatus v-if="!now.asked || waits || !now.asked.asks" kind="run" :label="now.asked && !waits ? `Waiting for your ${name} app` : `Asking ${name}`" />
    </template>
    <UiNotice
      v-else-if="run.value.value" :kind="end?.kind === 'ok' ? 'ok' : 'warn'" inline
      :text="end?.kind === 'ok' ? `You are signed in to ${name}` : 'You are signed in, but not every game starts'" :details="plainText(run.value.text)"
    />
    <UiNotice v-else-if="end" :kind="end.kind" inline :text="end.title" :details="end.why" />
    <template #actions>
      <template v-if="busy">
        <UiButton v-if="store === 'steam'" kind="ghost" :label="password ? 'Use the app instead' : 'Use a password'" :dis="!begun || waits" @click="start(!password)" />
        <UiButton kind="ghost" label="Cancel" @click="emit('close')" />
        <UiButton v-if="now.asked?.step === 'open' && now.asked.address" icon="link" :label="`Open ${name}`" @click="open(now.asked.address)" />
        <UiButton v-if="now.asked?.asks" kind="primary" label="Go on" :dis="!typed.trim() || waits" @click="send" />
      </template>
      <template v-else>
        <UiButton v-if="!run.value.value" label="Try again" @click="start(password)" />
        <UiButton kind="primary" label="Close" @click="emit('close')" />
      </template>
    </template>
  </UiDialog>
</template>
