<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The newest release of each product for each system, Raul first, with the files a person downloads; without a release the page says so and offers
     nothing. The names of the files are those packaging-names.js makes: <product>-<version>-<system>-<arch>.<format>. -->
<script setup lang="ts">
import { computed } from 'vue'
import { UiEmpty, UiTag } from '../../ui'
import { useSite } from '../data'
import { MarkdownText } from '../parts/MarkdownText'
import { to } from '../route'
import { day, size } from '../words'

const site = useSite()

/* The system a file name names, read from its end, where no version can be taken for it. The names are made in one place
   (.github/scripts/packaging-names.js): <product>-<version>-<system>-<arch>.<format>, and SHA256SUMS-<system>. */
function systemOf(name: string): 'linux' | 'windows' | 'macos' | null {
  const pack = /-(linux|windows|macos)-(?:x86_64|universal)\.(?:tar\.gz|zip|exe)$/.exec(name)
  const list = /^SHA256SUMS-(linux|windows|macos)$/.exec(name)
  const system = (pack ?? list)?.[1]
  return system === 'linux' || system === 'windows' || system === 'macos'
    ? system
    : null
}

/* Whether a file is the checksum list of its system, shown beside the files with how to check them. */
function isChecksumList(name: string): boolean {
  return /^SHA256SUMS-(?:linux|windows|macos)$/.test(name)
}

/* How a person checks a downloaded file against the checksum list of its system. */
const CHECK_HINT: Record<string, string> = {
  linux: 'sha256sum --check --ignore-missing SHA256SUMS-linux',
  windows: 'Get-FileHash .\\file.zip -Algorithm SHA256; compare with SHA256SUMS-windows',
  macos: 'shasum -a 256 --check --ignore-missing SHA256SUMS-macos',
}

const SYSTEMS = [
  { id: 'linux', title: 'Linux' },
  { id: 'windows', title: 'Windows' },
  { id: 'macos', title: 'macOS' },
] as const

/* Each product has releases of its own: Raul first, then the engine (the ids of xtask/src/site_data/version.rs). */
const PRODUCTS = [
  { id: 'raul', title: 'Raul' },
  { id: 'engine', title: 'Engine' },
] as const

/* For each product and system, the newest release of the product that has a file for it, with those files. The releases
   come newest first. A product without any file is left out. */
const products = computed(() =>
  PRODUCTS.map((product) => ({
    ...product,
    systems: SYSTEMS.map((system) => {
      const has = (f: { name: string }): boolean => systemOf(f.name) === system.id
      const release = site.releases.find((r) => r.product === product.id && r.files.some(has))
      return { ...system, release, files: release?.files.filter(has) ?? [] }
    }),
  })).filter((product) => product.systems.some((system) => system.release)),
)

/* The releases that are not shown above, folded under them. */
const older = computed(() => {
  const shown = new Set(products.value.flatMap((product) => product.systems.map((system) => system.release?.tag)))
  return site.releases.filter((r) => !shown.has(r.tag))
})
</script>

<template>
  <h1>Download</h1>
  <template v-if="!site.releases.length">
    <UiEmpty text="There is no release yet." detail="When there is one, its files and its notes are on this page." />
    <p>Until then, <a :href="to('progress')">the progress</a> shows what works and <a :href="to('roadmap')">the roadmap</a> what comes next.</p>
  </template>
  <template v-else>
    <p class="s-lead">The newest release of each product for each system. You need your own copy of the game.</p>
    <p class="s-quiet">The packages are not signed yet: Windows may show a warning, and macOS may ask before the first run.</p>
    <p class="s-quiet">
      Each file has a build attestation. It says that the release workflow, started on the main branch, published these
      bytes; it does not say which step compiled them, and the commit it names is not that of the release.
    </p>

    <template v-for="product in products" :key="product.id">
      <h2>{{ product.title }}</h2>
      <section v-for="system in product.systems" :key="system.id" class="s-panel s-release">
        <h3>{{ system.title }}</h3>
        <template v-if="system.release">
          <p>
            <strong>{{ system.release.title }}</strong>
            <UiTag v-if="system.release.prerelease" label="Test version" tone="warn" />
            <span class="s-quiet">{{ day(system.release.date) }}</span>
          </p>
          <ul class="s-files">
            <li v-for="file in system.files.filter((f) => !isChecksumList(f.name))" :key="file.url">
              <a :href="file.url">{{ file.name }}</a> <span class="s-quiet">{{ size(file.bytes) }}</span>
              <p v-if="file.digest"><code>{{ file.digest }}</code></p>
            </li>
          </ul>
          <p v-for="file in system.files.filter((f) => isChecksumList(f.name))" :key="file.url" class="s-quiet">
            Check a download against <a :href="file.url">{{ file.name }}</a>:
            <code>{{ CHECK_HINT[system.id] }}</code>
          </p>
          <details v-if="system.release.notes.length">
            <summary>What is new</summary>
            <MarkdownText :text="system.release.notes" :shift="3" />
          </details>
        </template>
        <p v-else class="s-quiet">No release has a file for {{ system.title }} yet.</p>
      </section>
    </template>

    <details v-if="older.length" class="s-panel">
      <summary><h2>Older releases</h2></summary>
      <details v-for="release in older" :key="release.tag" class="s-release">
        <summary>
          <h3>{{ release.title }}</h3>
          <UiTag v-if="release.prerelease" label="Test version" tone="warn" />
          <span class="s-quiet">{{ day(release.date) }}</span>
        </summary>
        <p v-if="!release.files.length" class="s-quiet">This release has no file to download.</p>
        <ul v-else class="s-files">
          <li v-for="file in release.files" :key="file.url">
            <a :href="file.url">{{ file.name }}</a> <span class="s-quiet">{{ size(file.bytes) }}</span>
            <p v-if="file.digest"><code>{{ file.digest }}</code></p>
          </li>
        </ul>
        <h4>What is new</h4>
        <p v-if="!release.notes.length" class="s-quiet">Nothing is written down about it.</p>
        <MarkdownText v-else :text="release.notes" :shift="4" />
      </details>
    </details>
  </template>
</template>
