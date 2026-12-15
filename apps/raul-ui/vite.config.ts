// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-demo-vue
// Builds the front end into single self-contained HTML files: the demo (dist/index.html), the judge page
// (dist/judge/judge.html) and the component gallery (dist/gallery/gallery.html). Every script and style is inlined, so
// each file opens from disk without a server. Nothing here reads a file outside this folder.
import type { Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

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

/* `vite build` makes the demo (dist/index.html); `vite build --mode judge` the judge page (dist/judge/judge.html) and
   `vite build --mode gallery` the component gallery (dist/gallery/gallery.html) */
export default defineConfig(({ mode }) => ({
  base: './',
  plugins: [
    vue(),
    singleFile(),
  ],
  build: {
    outDir: mode === 'production'
      ? 'dist'
      : `dist/${mode}`,
    emptyOutDir: mode === 'production',
    /* Vite 8 names the Rolldown input here; rollupOptions is a deprecated alias */
    rolldownOptions: {
      input: mode === 'production'
        ? 'index.html'
        : `${mode}.html`,
    },
    cssCodeSplit: false,
    assetsInlineLimit: 100000000,
    modulePreload: false,
    target: 'es2022',
  },
}))
