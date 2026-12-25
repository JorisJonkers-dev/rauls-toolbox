// SPDX-License-Identifier: GPL-3.0-only
/* What is still made up: Benchmarks, Stability and Side by side are a design, for no job answers them yet. They read an invented state
   that lives in the browser (bridge.ts and mock.ts) and reaches no program. No other page imports from here; the shell does, for the
   page that is open. When the three have their jobs, this goes, with bridge.ts, mock.ts and legacy.ts. */
export { act, G, inp, tick } from './bridge'
