/** Answers in place of the Rust side when the page is open in a plain browser. ?new starts without a disc; ?fail lets the install fail. */
import type { Begin, Disc, Said } from './shell'

const q = new URLSearchParams(location.search)
let tell: (s: Said) => void = () => {}
let stopped = false
export const hear = (then: (s: Said) => void) => { tell = then }
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms))
const disc: Disc = { path: '/home/player/Downloads/The Legend of Zelda - The Wind Waker (USA).iso', ok: true, packed: false, problem: null }
const begin: Begin = {
  version: '0.14.0', windows: false, home: { path: '/home/player/Games/BlueWake', version: q.has('there') ? '0.14.0' : null, free: 212, problem: null }, disc: q.has('new') ? null : disc,
  data: '/home/player/.local/share/BlueWake', saves: !q.has('new'), lost: q.has('lost') ? '/mnt/games/ww' : null, tuned: q.has('tuned'), lacks: q.has('lacks') ? 'This Linux is too old for BlueWake: it has glibc 2.35, and 2.38 is needed.' : null,
  steps: ['disc', 'code', 'program', 'look', 'links'],
}

export async function call(name: string, args: Record<string, unknown>): Promise<unknown> {
  switch (name) {
    case 'begin': return begin
    case 'look_disc': return { ...disc, path: args.path }
    case 'look_home': return { ...begin.home, path: args.path }
    case 'weight': return 0.27
    case 'stop': stopped = true; return null
    case 'install': {
      stopped = false
      const ends = [0.1, 0.4, 0.9, 0.95, 1]
      for (let n = 0; n < 60 && !stopped; n++) {
        const share = n / 59
        tell({ step: begin.steps[ends.findIndex((e) => share <= e)], share })
        if (q.has('fail') && share > 0.3) throw 'This GZLE01 disc is not the revision BlueWake supports (USA revision 0), or the image is damaged.'
        await wait(q.has('slow') ? 400 : 60)
      }
      return !stopped
    }
    default: return false
  }
}
