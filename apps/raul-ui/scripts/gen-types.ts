// SPDX-License-Identifier: GPL-3.0-only
/* Writes src/service/jobs.gen.ts from src/service/jobs.json; with --check, fails when the two do not fit. The JSON is what
   `raul schema` prints: `cargo xtask ui-schema` copies it here and checks that it is up to date. */
import { readFileSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import { typesOf } from './schema-types.ts'

const SOURCE = new URL('../src/service/jobs.json', import.meta.url)
const TARGET = new URL('../src/service/jobs.gen.ts', import.meta.url)

const wanted = typesOf(JSON.parse(readFileSync(SOURCE, 'utf8')))
if (process.argv.includes('--check')) {
  if (readFileSync(TARGET, 'utf8') !== wanted) {
    console.error('src/service/jobs.gen.ts does not fit src/service/jobs.json. Run `pnpm types` and commit the file.')
    process.exit(1)
  }
  process.stdout.write('types: src/service/jobs.gen.ts fits the job descriptions\n')
} else {
  writeFileSync(TARGET, wanted)
}
