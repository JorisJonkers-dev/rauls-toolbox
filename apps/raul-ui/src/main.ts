// SPDX-License-Identifier: GPL-3.0-only
import { createApp, nextTick } from 'vue'
import App from './App.vue'
import { afterRender, listen } from './bridge'
import { installTour } from './tour'
import './ui/tokens.css'
import './ui/base.css'
import './app.css'

installTour()
listen()
createApp(App).mount('#app')
nextTick(afterRender)
