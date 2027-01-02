/** Where the setup is, and what it knows: one object for all screens. */
import { computed, reactive } from 'vue'
import * as shell from './shell'
import type { Disc, Home } from './shell'

export type Screen = 'welcome' | 'disc' | 'look' | 'extras' | 'install' | 'done' | 'remove'
export const SCREENS: Screen[] = ['welcome', 'disc', 'look', 'extras', 'install', 'done']
export type Look = 'original' | 'sharp' | 'hd'
export type Shape = '16:9' | '16:10' | '21:9'
export type Motion = '30' | '60' | '120'

const ratio = Math.max(screen.width, screen.height) / Math.min(screen.width, screen.height)

export const setup = reactive({
  screen: 'welcome' as Screen,
  loaded: false,
  version: '',
  windows: false,
  home: null as Home | null,
  disc: null as Disc | null,
  data: '',
  saves: false,
  lost: null as string | null,
  lacks: null as string | null,
  /** There are settings from before, and whether they stay as they are. */
  tuned: false,
  keep: false,
  look: 'sharp' as Look,
  shape: (ratio > 2.1 ? '21:9' : ratio < 1.7 ? '16:10' : '16:9') as Shape,
  motion: '30' as Motion,
  fullscreen: true,
  nintendo: false,
  camera: true,
  jump: false,
  better: false,
  menu: true,
  desktop: false,
  steps: [] as string[],
  step: '',
  /** How far the install is, and how far the chart shows it: the boat sails, it does not jump. */
  share: 0,
  sailed: 0,
  working: '' as '' | 'install' | 'stopping' | 'removing',
  problem: '',
})

export const there = computed(() => Boolean(setup.home?.version))

/** The choices as lines of BlueWake's settings file (settings.rs lets only these through). */
export function chosen(): Record<string, string> {
  if (setup.keep) return {}
  const old = setup.look === 'original'
  return {
    BLUEWAKE_ASPECT: old ? '4:3' : setup.shape,
    BLUEWAKE_HD_LOOK: setup.look === 'hd' ? '1' : '0',
    // 0 is as fine as the window.
    DOL_AURORA_RENDER_SCALE: old ? '1' : '0',
    DOL_AURORA_FRAME_INTERP: setup.motion === '30' ? '0' : '1',
    DOL_AURORA_FRAME_INTERP_STEPS: setup.motion === '120' ? '3' : '1',
    DOL_AURORA_FULLSCREEN: setup.fullscreen ? '1' : '0',
    BLUEWAKE_PAD_SWAP_AB: setup.nintendo ? '1' : '0',
    BLUEWAKE_STICK_CAMERA: setup.camera ? '1' : '0',
    BLUEWAKE_JUMP_BUTTON: setup.jump ? '1' : '0',
    BLUEWAKE_SPRINT_SPEED: setup.jump ? '1.5' : '1',
    BLUEWAKE_MODS: setup.better ? 'betterww' : '',
  }
}

export async function load(): Promise<void> {
  await shell.hear((s) => Object.assign(setup, { step: s.step, share: s.share }))
  try {
    const b = await shell.begin()
    Object.assign(setup, b, { keep: b.tuned })
  } catch (e) {
    setup.problem = String(e)
  }
  setup.loaded = true
}

let frame = 0
function sail(): void {
  let last = performance.now()
  cancelAnimationFrame(frame)
  const go = (t: number) => {
    const passed = Math.min((t - last) / 1000, 0.1)
    last = t
    // The whole sea takes at least four seconds.
    setup.sailed = Math.min(setup.share, setup.sailed + passed * 0.25)
    if (setup.working === 'install' || setup.sailed < setup.share) frame = requestAnimationFrame(go)
    else if (setup.sailed >= 1 && !setup.problem) setTimeout(() => { setup.screen = 'done' }, 700)
  }
  frame = requestAnimationFrame(go)
}

export async function install(): Promise<void> {
  const { home, disc } = setup
  if (!home || !disc || setup.working) return
  Object.assign(setup, { problem: '', step: setup.steps[0], share: 0, sailed: 0, working: 'install', screen: 'install' })
  sail()
  try {
    const done = await shell.install({ home: home.path, disc: disc.path, settings: chosen(), menu: setup.menu, desktop: setup.desktop })
    if (done) {
      setup.share = 1
      setup.home = { ...home, version: setup.version }
      setup.keep = setup.tuned = true
    } else {
      setup.screen = 'extras'
    }
  } catch (e) {
    setup.problem = String(e)
    setup.share = setup.sailed
  } finally {
    setup.working = ''
  }
}

export async function stop(): Promise<void> {
  if (setup.working !== 'install') return
  setup.working = 'stopping'
  await shell.stop()
}

export async function play(): Promise<void> {
  try {
    if (setup.home) await shell.play(setup.home.path)
  } catch (e) {
    setup.problem = String(e)
  }
}
