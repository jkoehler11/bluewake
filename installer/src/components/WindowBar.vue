<script setup lang="ts">
/** The window has no frame of the system: this bar moves it, its edges size it, and closing asks while BlueWake is being put in place. */
import { nextTick, onMounted, ref, watch } from 'vue'
import { setup, stop } from '../setup'
import { pane } from '../shell'
import Icon from './Icon.vue'

const EDGES = [['n', 'North'], ['s', 'South'], ['e', 'East'], ['w', 'West'], ['ne', 'NorthEast'], ['nw', 'NorthWest'], ['se', 'SouthEast'], ['sw', 'SouthWest']] as const
const w = pane()
const asking = ref(false)
const leaving = ref(false)
const stay = ref<HTMLButtonElement | null>(null)

function drag(e: PointerEvent): void {
  if (e.button === 0 && !(e.target as Element).closest('button')) void w?.startDragging()
}
function grow(e: MouseEvent): void {
  if (!(e.target as Element).closest('button')) void w?.toggleMaximize()
}
async function leave(): Promise<void> {
  leaving.value = true
  await stop()
}
// It is closed when the work has really ended.
watch(() => setup.working, (is) => {
  if (!is) asking.value = false
  if (!is && leaving.value) void w?.destroy()
})
onMounted(() => w?.onCloseRequested(async (e) => {
  if (!setup.working) return
  e.preventDefault()
  if (setup.working === 'removing') return
  asking.value = true
  await nextTick()
  stay.value?.focus()
}))
</script>

<template>
  <header @pointerdown="drag" @dblclick="grow">
    <p class="brand"><img src="/icon.png" alt="" width="26" height="26" /><span>BlueWake</span><small>{{ setup.version }}</small></p>
    <div class="controls">
      <button type="button" aria-label="Minimize" @click="w?.minimize()"><Icon name="min" /></button>
      <button type="button" aria-label="Maximize" @click="w?.toggleMaximize()"><Icon name="max" /></button>
      <button type="button" class="close" aria-label="Close" @click="w?.close()"><Icon name="cross" /></button>
    </div>
  </header>
  <template v-if="w"><i v-for="[at, way] in EDGES" :key="at" class="edge" :class="at" @pointerdown.prevent="w?.startResizeDragging(way)" /></template>
  <div v-if="asking" class="veil" @keydown.esc="asking = false">
    <div class="panel ask" role="alertdialog" aria-labelledby="ask-head">
      <h2 id="ask-head">Turn back?</h2>
      <p>BlueWake is not in place yet. Your saves are safe either way.</p>
      <div class="row end">
        <button type="button" class="btn" :disabled="leaving" @click="leave">{{ leaving ? 'Stopping' : 'Stop and close' }}</button>
        <button ref="stay" type="button" class="btn primary" :disabled="leaving" @click="asking = false">Sail on</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
header { position: relative; z-index: 5; display: flex; align-items: center; justify-content: space-between; height: 58px; padding: 0 10px 0 22px; flex: none; }
.brand { display: flex; align-items: center; gap: 11px; font: 400 23px var(--head); text-shadow: 0 1px 8px rgba(3, 20, 38, .7); }
.brand small { font: 700 12.5px var(--font); color: var(--muted); }
.controls { display: flex; gap: 2px; }
.controls button { display: grid; place-items: center; width: 44px; height: 36px; border: 0; border-radius: 8px; background: none; color: var(--foam); cursor: pointer; }
.controls button:hover { background: rgba(190, 228, 250, .2); color: var(--foam); }
.controls .close:hover { background: #d3364a; }
.controls svg { width: 16px; height: 16px; }
.edge { position: fixed; z-index: 90; }
.n, .s { left: 8px; right: 8px; height: 4px; cursor: ns-resize; } .n { top: 0; } .s { bottom: 0; }
.e, .w { top: 8px; bottom: 8px; width: 4px; cursor: ew-resize; } .e { right: 0; } .w { left: 0; }
.ne, .nw, .se, .sw { width: 8px; height: 8px; }
.ne { top: 0; right: 0; cursor: nesw-resize; } .nw { top: 0; left: 0; cursor: nwse-resize; } .se { bottom: 0; right: 0; cursor: nwse-resize; } .sw { bottom: 0; left: 0; cursor: nesw-resize; }
.veil { position: fixed; inset: 0; z-index: 50; display: grid; place-content: center; background: rgba(3, 20, 38, .7); }
.ask { width: 460px; padding: 30px; background: #0a3557; }
.ask h2 { margin-bottom: 8px; font-size: 30px; }
.ask p { color: var(--muted); }
</style>
