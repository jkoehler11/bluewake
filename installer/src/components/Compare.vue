<script setup lang="ts">
/** The same moment twice: on the left as on the GameCube, on the right as chosen. The line between them can be moved. */
import { computed, ref } from 'vue'
import { at } from '../shots'
import type { Look } from '../setup'

const props = defineProps<{ look: Look }>()
const LABEL: Record<Look, string> = { original: 'As on the GameCube', sharp: 'Sharp & wide', hd: 'HD look' }
const part = ref(38)
const box = ref<HTMLElement | null>(null)
const line = computed(() => (props.look === 'original' ? 100 : part.value))
function move(e: PointerEvent): void {
  const r = box.value?.getBoundingClientRect()
  if (r && (e.buttons & 1)) part.value = Math.min(Math.max(((e.clientX - r.left) / r.width) * 100, 0), 100)
}
function grab(e: PointerEvent): void {
  box.value?.setPointerCapture(e.pointerId)
  move(e)
}
</script>

<template>
  <div ref="box" class="compare" @pointerdown="grab" @pointermove="move">
    <img v-for="l in (['sharp', 'hd'] as const)" v-show="look === l || (look === 'original' && l === 'sharp')" :key="l" :src="at(`look-${l}.webp`)" alt="" draggable="false" />
    <img class="before" :src="at('look-original.webp')" alt="" draggable="false" :style="{ clipPath: `inset(0 ${100 - line}% 0 0)` }" />
    <template v-if="look !== 'original'">
      <i :style="{ left: `${part}%` }" />
      <input v-model.number="part" type="range" min="0" max="100" aria-label="How much of the GameCube picture is shown" />
      <span class="tag right">{{ LABEL[look] }}</span>
    </template>
    <span class="tag">GameCube</span>
  </div>
</template>

<style scoped>
.compare { position: relative; aspect-ratio: 16 / 9; border-radius: 18px; overflow: hidden; cursor: ew-resize; touch-action: none; box-shadow: 0 0 0 4px #f4ead0, 0 20px 50px rgba(2, 18, 34, .5); background: #000; }
img { position: absolute; inset: 0; width: 100%; height: 100%; display: block; }
.before { transition: clip-path .08s linear; }
i { position: absolute; top: 0; bottom: 0; width: 4px; margin-left: -2px; background: var(--gold); pointer-events: none; }
i::after { content: '⟷'; position: absolute; top: 50%; left: 50%; width: 42px; height: 42px; margin: -21px; display: grid; place-content: center; border-radius: 50%; background: var(--gold); color: var(--ink); font-size: 20px; font-weight: 800; }
input { position: absolute; left: 0; bottom: 0; width: 100%; opacity: 0; pointer-events: none; }
input:focus-visible { opacity: 1; }
.tag { position: absolute; left: 14px; bottom: 14px; padding: 4px 12px; border-radius: 14px; background: rgba(6, 34, 59, .84); font-size: 13px; font-weight: 750; }
.tag.right { left: auto; right: 14px; }
</style>
