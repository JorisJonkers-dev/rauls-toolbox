// SPDX-License-Identifier: GPL-3.0-only
/* `node scripts/check-site.ts <folder>`: reads a built site and stops when a browser that opens it would ask another host for
   something, or when a page of it names a file that is not there. A link that a visitor clicks may lead anywhere. */
import process from 'node:process'
import { problems } from './site-rules.ts'

const folder = process.argv[2]
if (!folder) {
  console.error('name the folder of the site')
  process.exit(2)
}
const found = problems(folder)
for (const problem of found) console.error(problem)
if (found.length) {
  console.error(`check-site: ${found.length} problem(s)`)
  process.exit(1)
}
