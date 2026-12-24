// SPDX-License-Identifier: GPL-3.0-only
import { createApp, nextTick } from 'vue'
import App from './App.vue'
import { afterRender, listen } from './bridge'
import { connect } from './service'
import { mockWire } from './service/mock'
import { installTour } from './tour'
import './ui/tokens.css'
import './ui/base.css'
import './app.css'

/* The demo runs in a browser without Raul, so its jobs are made up. Any other build has to connect its own wire here; it stops
   when it does not, for made-up results must never look like what Raul found. */
if (import.meta.env.MODE !== 'demo') throw new Error(`the build \`${import.meta.env.MODE}\` has no connection to Raul`)
connect(mockWire())
installTour()
listen()
createApp(App).mount('#app')
nextTick(afterRender)
