// SPDX-License-Identifier: GPL-3.0-only
/* Runs every *.test.ts of the package with the test runner of Node, in this process. The files are loaded through Vite, so they
   resolve imports and components as the builds do and no second bundler or test package is needed. */
import { globSync } from 'node:fs'
import process from 'node:process'
import { createServer } from 'vite'

const root = new URL('..', import.meta.url).pathname
const files = globSync('{src,scripts}/**/*.test.ts', { cwd: root }).sort()
if (!files.length) {
  console.error('there are no tests')
  process.exit(1)
}
const server = await createServer({
  root,
  appType: 'custom',
  logLevel: 'error',
  server: {
    middlewareMode: true,
    hmr: false,
    ws: false,
    watch: null,
  },
  optimizeDeps: { noDiscovery: true },
})
/* a file registers its tests as it loads, and they run after that. The server holds nothing open, so the process ends by
   itself, with an exit code of 1 when a test failed. */
for (const file of files) await server.ssrLoadModule(`/${file}`)
