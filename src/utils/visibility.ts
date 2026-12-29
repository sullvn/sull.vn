import type { Attachment } from 'svelte/attachments'
import { minVisible } from '#src/config/visibility.ts'

/**
 * Calls `callback` whenever too little of an element is on screen to use it, as
 * an attachment
 */
export function whenHidden(callback: VoidFunction): Attachment {
  return (element) => {
    const visibility = new IntersectionObserver(
      (entries) => {
        const latest = entries.at(-1)
        if (latest && latest.intersectionRatio < minVisible) {
          callback()
        }
      },
      { threshold: minVisible },
    )
    visibility.observe(element)

    return () => visibility.disconnect()
  }
}
