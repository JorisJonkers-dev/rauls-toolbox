// SPDX-License-Identifier: GPL-3.0-only
import { createApp, nextTick } from 'vue'
import App from './App.vue'
import { afterRender, listen } from './bridge'
import { G } from './made-up'
import { connect } from './service'
import { desktopWire } from './service/desktop'
import { mockWire } from './service/mock'
import { installTour } from './tour'
import './ui/tokens.css'
import './ui/base.css'
import './app.css'

/* The pages that run on the jobs. A page joins them when it imports nothing from made-up.ts any more. */
const REAL = [
  'home',
  'mods',
  'load',
  'game',
  'far',
  'doctor',
  'vers',
  'colls',
  'system',
  'commands',
  'settings',
]
/* The other pages show an invented state, and that must never look like what Raul found. So the window has the real ones only, and
   no made-up profile behind them. */
function onlyReal(): void {
  G.NAV = G.NAV.flatMap(([head, items]) => {
    const real = items.filter(([id]) => REAL.includes(id))
    return real.length
      ? [
          [head, real],
        ]
      : []
  })
  G.P = () => undefined
}

/* The demo runs in a browser without Raul, so its jobs are made up. The window of Raul has the real ones. Any other build has to
   connect its own wire here; it stops when it does not, for made-up results must never look like what Raul found. */
if (import.meta.env.MODE === 'demo') {
  connect(mockWire())
  installTour()
} else if (import.meta.env.MODE === 'desktop') {
  connect(desktopWire())
  onlyReal()
} else {
  throw new Error(`the build \`${import.meta.env.MODE}\` has no connection to Raul`)
}
listen()
createApp(App).mount('#app')
nextTick(afterRender)
