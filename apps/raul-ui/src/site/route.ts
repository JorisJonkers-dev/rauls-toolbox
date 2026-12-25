// SPDX-License-Identifier: GPL-3.0-only
/* The address of a page is what stands after the `#`, such as `#/progress/raul/play`. So the site is one file that works under
   any address, and the pages that tally writes keep theirs (progress/raul/play/). */
import type { Ref } from 'vue'
import { onScopeDispose, readonly, ref } from 'vue'

/* the parts of an address: `#/progress/raul` is ['progress', 'raul'] */
export function parts(hash: string): string[] {
  return hash.replace(/^#/, '').split('/').filter(Boolean).map((part) => {
    try {
      return decodeURIComponent(part)
    } catch {
      return part
    }
  })
}

/* the address of a page */
export function to(...path: string[]): string {
  return `#/${path.map(encodeURIComponent).join('/')}`
}

/* the address that is open now, and whatever comes after it */
export function useRoute(changed: () => void): Readonly<Ref<readonly string[]>> {
  const route = ref(parts(location.hash))
  function read(): void {
    route.value = parts(location.hash)
    changed()
  }
  addEventListener('hashchange', read)
  onScopeDispose(() => removeEventListener('hashchange', read))
  return readonly(route)
}
