// SPDX-License-Identifier: GPL-3.0-only
/* What is still made up. The jobs behind most screens do not exist yet, so these screens read and change an invented state that
   lives in the browser (bridge.ts and mock.ts) and reaches no program. A file that imports from here shows something that is not
   real; it stops importing from here when its jobs exist, and reads them through src/service instead. When nothing imports
   this module any more, it goes, with bridge.ts, mock.ts and legacy.ts. */
export { act, G, inp, tick } from './bridge'
