/** The way to the Rust side (src-tauri/src/main.rs). In a plain browser (npm run dev) pretend.ts answers, to work on the screens. */
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'

export interface Disc { path: string; ok: boolean; /** A .ciso, which is unpacked first. */ packed: boolean; problem: string | null }
export interface Home { path: string; version: string | null; free: number; problem: string | null }
export interface Begin {
  version: string; windows: boolean; home: Home; disc: Disc | null; data: string; saves: boolean; lost: string | null; tuned: boolean; lacks: string | null; steps: string[]
}
export interface Wish { home: string; disc: string; settings: Record<string, string>; menu: boolean; desktop: boolean }
export interface Said { step: string; share: number }

export const real = '__TAURI_INTERNALS__' in window
const pretend = real ? null : import('./pretend')

async function call<T>(name: string, args: Record<string, unknown> = {}): Promise<T> {
  return pretend ? ((await pretend).call(name, args) as T) : invoke<T>(name, args)
}

export async function hear(then: (said: Said) => void): Promise<void> {
  if (pretend) (await pretend).hear(then)
  else await listen<Said>('said', (e) => then(e.payload))
}

export const begin = () => call<Begin>('begin')
export const lookDisc = (path: string) => call<Disc>('look_disc', { path })
/** A folder that holds other things gets one for BlueWake in it. */
export const lookHome = (path: string) => call<Home>('look_home', { path })
export const install = (wish: Wish) => call<boolean>('install', { wish })
export const stop = () => call<void>('stop')
export const play = (home: string) => call<void>('play', { home })
export const weight = (home: string) => call<number>('weight', { home })
/** Answers whether its folder holds other things and so stays. */
export const remove = (home: string) => call<boolean>('remove', { home })
/** The program's folder, or without a word the one with the saves. */
export const show = (home?: string) => call<void>('show', { home: home ?? null })

export async function chooseDisc(): Promise<string | null> {
  return real ? open({ title: 'Your disc image of The Wind Waker', filters: [{ name: 'GameCube disc images', extensions: ['iso', 'gcm', 'ciso', 'ISO', 'GCM', 'CISO'] }, { name: 'All files', extensions: ['*'] }] }) : '/home/player/Games/The Wind Waker.iso'
}
export async function chooseFolder(defaultPath: string): Promise<string | null> {
  return real ? open({ directory: true, title: 'Where BlueWake goes', defaultPath }) : '/home/player/Chosen/BlueWake'
}
/** A file let go over the window. */
export async function dropped(then: (path: string) => void, over: (yes: boolean) => void): Promise<() => void> {
  if (!real) return () => {}
  return getCurrentWebview().onDragDropEvent((e) => {
    over(e.payload.type === 'enter' || e.payload.type === 'over')
    if (e.payload.type === 'drop' && e.payload.paths[0]) then(e.payload.paths[0])
  })
}
export const pane = () => (real ? getCurrentWindow() : null)
