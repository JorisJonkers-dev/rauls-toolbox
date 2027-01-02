// SPDX-License-Identifier: GPL-3.0-only
// Which npm packages end up in the build of the window: the packages of the modules the bundler put into it, read from the
// bundle itself. The release packages pass on their licence texts (.github/scripts/packaging-licenses.js). A package that is
// a devDependency, such as Vue, counts all the same when its code is in the bundle.
import type { Plugin } from 'vite'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname, join } from 'node:path'

export interface BundledPackage {
  name: string
  version: string
  path: string
}

/* the folder of the package a module is a file of, or null for a module of this project */
export function packageFolder(id: string): string | null {
  const found = /^(.*\/node_modules\/(?:@[^/]+\/)?[^/]+)\//.exec(id.replaceAll('\\', '/'))
  const folder = found?.[1]
  return folder
    ? folder.replace(/^\0/, '')
    : null
}

/* writes the packages of the bundle to `file`, as JSON */
export function bundledPackages(file: string): Plugin {
  return {
    name: 'raul-bundled-packages',
    generateBundle(_, bundle) {
      const ids = Object.values(bundle).flatMap((output) => output.type === 'chunk'
        ? output.moduleIds
        : [])
      const found = ids.map(packageFolder).filter((folder) => folder !== null)
      /* the Vue plugin puts a helper of its own into the bundle, as a module that is no file */
      if (ids.some((id) => id.startsWith('\0plugin-vue:'))) found.push(dirname(createRequire(import.meta.url).resolve('@vitejs/plugin-vue/package.json')))
      const folders = [
        ...new Set(found),
      ].sort()
      const packages = folders.map((path): BundledPackage => {
        const manifest: BundledPackage = JSON.parse(readFileSync(join(path, 'package.json'), 'utf8'))
        return {
          name: manifest.name,
          version: manifest.version,
          path,
        }
      })
      mkdirSync(dirname(file), { recursive: true })
      writeFileSync(file, `${JSON.stringify(packages, null, 2)}\n`)
    },
  }
}
