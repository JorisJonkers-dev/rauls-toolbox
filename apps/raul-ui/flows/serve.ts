// SPDX-License-Identifier: GPL-3.0-only
/* Serves what `pnpm build` made, on this machine only and at a port that is free. */
import { existsSync } from 'node:fs'
import { join } from 'node:path'
import { preview } from 'vite'

const ROOT = new URL('..', import.meta.url).pathname

export interface Served { url: string; close: () => Promise<void> }

export async function serve(folder: string): Promise<Served> {
  if (!existsSync(join(ROOT, folder, 'index.html'))) throw new Error(`there is no ${folder}/index.html: run \`pnpm build\` first`)
  const server = await preview({
    root: ROOT,
    configFile: false,
    /* an address that is not there is a 404 and not the first page */
    appType: 'mpa',
    logLevel: 'error',
    build: { outDir: folder },
    preview: { host: '127.0.0.1', port: 0, open: false },
  })
  const url = server.resolvedUrls?.local[0]
  if (!url) throw new Error('the server has no address')
  return {
    url,
    close: () => server.close(),
  }
}
