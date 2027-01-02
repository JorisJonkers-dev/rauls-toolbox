// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-demo-vue
// Builds the front end. Three builds are single self-contained HTML files: the demo (dist/index.html), the judge page
// (dist/judge/judge.html) and the component gallery (dist/gallery/gallery.html). Every script and style is inlined, so each
// file opens from disk without a server. The fourth is the site, a folder for a web server (dist/site/, or dist/site-example/
// with made-up data). Only the real site reads files outside this folder: those that SITE_DATA names. The fifth is for the
// window of Raul (dist/desktop/), which ../raul-desktop builds into the program; beside it (dist/desktop-packages.json)
// it writes the npm packages whose code is in it.
import type { Plugin } from 'vite'
import { fileURLToPath } from 'node:url'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import { bundledPackages } from './scripts/bundled.ts'
import { site } from './scripts/site.ts'

/* puts the built JS and CSS inside the HTML page, so each artifact is one file */
function singleFile(): Plugin {
  return {
    name: 'raul-single-file',
    enforce: 'post',
    generateBundle(_, bundle) {
      const html = Object.values(bundle).find((a) => a.fileName.endsWith('.html'))
      if (!html || html.type !== 'asset' || typeof html.source !== 'string') return
      let src = html.source
      for (const [name, a] of Object.entries(bundle)) {
        if (a.type === 'chunk' && a.isEntry) {
          src = src.replace(new RegExp(`<script type="module" crossorigin src="[^"]*${a.fileName}"></script>`), () => `<script type="module">\n${a.code.replace(/<\/script/gi, '<\\/script')}\n</script>`)
          delete bundle[name]
        } else if (a.type === 'asset' && name.endsWith('.css')) {
          src = src.replace(new RegExp(`<link rel="stylesheet" crossorigin href="[^"]*${a.fileName}">`), () => `<style>\n${a.source}\n</style>`)
          delete bundle[name]
        }
      }
      html.source = src
    },
  }
}

/* `vite build --mode demo` makes the demo (dist/index.html), `--mode judge` the judge page (dist/judge/judge.html) and
     `--mode gallery` the component gallery (dist/gallery/gallery.html). `--mode site` makes the site and `--mode site-example` the
     same with made-up data (scripts/site.ts). There is no build without a mode: only the demo may hold made-up jobs, so it is never
     what somebody gets by leaving something out. */
const BUILDS = [
  'demo',
  'judge',
  'gallery',
  'site',
  'site-example',
  'desktop',
]

export default defineConfig(({ command, mode }) => {
  if (command === 'build' && !BUILDS.includes(mode)) throw new Error(`no build \`${mode}\`: give --mode ${BUILDS.join(', ')}`)
  const isSite = mode === 'site' || mode === 'site-example'
  /* the window allows no script and no style that stands in the page itself, so its build keeps them in files */
  const isDesktop = mode === 'desktop'
  return {
    base: './',
    /* only the site has files of its own: the pictures of the engine (scripts/pictures.ts) */
    publicDir: isSite ? 'public' : false,
    plugins: [
      vue(),
      isSite
        ? site(mode)
        : isDesktop
          ? bundledPackages(fileURLToPath(new URL('dist/desktop-packages.json', import.meta.url)))
          : singleFile(),
    ],
    build: {
      outDir: mode === 'demo'
        ? 'dist'
        : `dist/${mode}`,
      emptyOutDir: mode === 'demo' || isSite || isDesktop,
      /* Vite 8 names the Rolldown input here; rollupOptions is a deprecated alias */
      rolldownOptions: {
        input: mode === 'demo' || isDesktop
          ? 'index.html'
          : isSite
            ? 'site.html'
            : `${mode}.html`,
      },
      cssCodeSplit: false,
      assetsInlineLimit: 100000000,
      modulePreload: false,
      target: 'es2022',
    },
  }
})
