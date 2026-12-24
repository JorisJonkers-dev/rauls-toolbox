// SPDX-License-Identifier: GPL-3.0-only
/* What a folder field does with a path typed into it, shared by Settings and System. */
import { G } from '../made-up'

/* a path of the legacy state that holds no value: shown as empty */
export function clean(p?: string): string {
  return p && !/\bnull\b|\bundefined\b/.test(p)
    ? p
    : ''
}
/* a path typed into a folder field: the demo knows the folders of FOLDERS; any other path is kept as typed */
export function typed(id: string, path: string): void {
  const { S } = G
  const g = S.g
  const known = (G.FOLDERS[id] ?? []).find(([, p]) => p.toLowerCase() === path.toLowerCase())
  if (id === 'fnv') {
    g.gamePath = path
    g.gameOk = !!known?.[2]
    g.scen.game = !known?.[2]
  }
  if (id === 'fo3') {
    g.fo3Path = path
    g.scen.fo3 = !known?.[2]
  }
  if (id === 'store') {
    const dl = path.slice(0, 2).toUpperCase()
    const drive = (G.FOLDERS.store ?? []).find(([, p]) => p.slice(0, 2).toUpperCase() === dl)
    g.storePath = path
    g.storeFree = drive?.[3] ?? 142
    g.scen.disk = g.storeFree < 20
  }
  G.commit()
}
export function opened(path: string): void {
  G.toast(`Opened ${path} in the file manager`)
  G.commit()
}
