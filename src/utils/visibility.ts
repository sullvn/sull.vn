import type { Attachment } from 'svelte/attachments'
import { minVisible } from '#src/config/visibility.ts'

/**
 * Calls `callback` whenever too little of an element is on screen to use it, as
 * an attachment
 */
export function whenHidden(callback: VoidFunction): Attachment {
  function onChange(entries: IntersectionObserverEntry[]): void {
    if (isHidden(entries)) {
      callback()
    }
  }

  return (element) => {
    const observer = new IntersectionObserver(onChange, { threshold: minVisible })
    observer.observe(element)

    return () => observer.disconnect()
  }
}

/**
 * Whether too little of an element is on screen, going by the latest of its
 * `entries`
 */
function isHidden(entries: IntersectionObserverEntry[]): boolean {
  const latest = entries.at(-1)
  return latest !== undefined && latest.intersectionRatio < minVisible
}
