// SPDX-License-Identifier: GPL-3.0-only
/* The judge page: the components that are not in the approved gallery yet, each in a few versions, drawn with the real
   Vue components. The state they read is the mock of bridge.ts, which is not drawn. */
import { createApp } from 'vue'
import { listen } from '../bridge'
import JudgeApp from './JudgeApp.vue'
import '../ui/tokens.css'
import '../ui/base.css'
import './judge.css'

listen()
createApp(JudgeApp).mount('#judge')
