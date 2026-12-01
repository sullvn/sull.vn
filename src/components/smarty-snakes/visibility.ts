import { minVisible } from './config.ts'

/**
 * Blurs the board once too little of it is on screen to steer safely, as an
 * attachment
 */
export function blurWhenHidden(board: HTMLElement): () => void {
  const visibility = new IntersectionObserver(
    (entries) => {
      const latest = entries.at(-1)
      if (latest && latest.intersectionRatio < minVisible) {
        board.blur()
      }
    },
    { threshold: minVisible },
  )
  visibility.observe(board)

  return () => visibility.disconnect()
}
