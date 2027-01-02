<script setup lang="ts">
/** The game's pictures behind everything, and before them the wind: white lines that now and then curl once, as it blows in the game. */
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { at, SHOTS } from '../shots'

const props = defineProps<{ /** 0 to 1: how deep the water lies over the picture, for the screens with much to read. */ deep: number }>()
const emit = defineEmits<{ shot: [index: number] }>()
const EVERY = 12000
const now = ref(0)
const still = matchMedia('(prefers-reduced-motion: reduce)').matches
const air = ref<HTMLCanvasElement | null>(null)
let turn = 0
let frame = 0

function next(): void {
  const n = (now.value + 1) % SHOTS.length
  const image = new Image()
  image.src = at(SHOTS[n].file)
  // Shown only when it is read, or the change would begin with nothing.
  image.decode().catch(() => {}).then(() => { now.value = n })
}
watch(now, (n) => emit('shot', n))

interface Gust { points: [number, number][]; born: number; takes: number; wide: number }

/** A line from left to right; with a curl its heading turns once all the way round. */
function gust(w: number, h: number, born: number): Gust {
  const points: [number, number][] = []
  const long = w * (0.35 + Math.random() * 0.4)
  const step = 6
  const count = Math.round(long / step)
  const curl = Math.random() < 0.55 ? 0.35 + Math.random() * 0.35 : 2
  const size = 0.13 + Math.random() * 0.07
  const up = Math.random() < 0.7 ? -1 : 1
  const wave = Math.random() * 7
  let [x, y] = [Math.random() * w * 0.8 - w * 0.1, h * (0.06 + Math.random() * 0.62)]
  for (let n = 0; n < count; n++) {
    const s = Math.min(Math.max((n / count - curl) / size, 0), 1)
    const heading = up * Math.PI * 2 * (s * s * (3 - 2 * s)) + 0.16 * Math.sin(n * 0.03 + wave)
    x += Math.cos(heading) * step
    y += Math.sin(heading) * step
    points.push([x, y])
  }
  return { points, born, takes: 2600 + Math.random() * 1800, wide: 1.2 + Math.random() * 1.6 }
}

function blow(): void {
  const c = air.value
  const g = c?.getContext('2d')
  if (!c || !g || still) return
  let gusts: Gust[] = []
  let due = 0
  let last = 0
  const draw = (t: number) => {
    frame = requestAnimationFrame(draw)
    if (t - last < 30 || document.hidden) return
    last = t
    if (c.width !== c.clientWidth || c.height !== c.clientHeight) [c.width, c.height] = [c.clientWidth, c.clientHeight]
    if (t > due) {
      gusts.push(gust(c.width, c.height, t))
      due = t + 500 + Math.random() * 1300
    }
    gusts = gusts.filter((x) => t - x.born < x.takes)
    g.clearRect(0, 0, c.width, c.height)
    g.strokeStyle = '#fff'
    g.lineCap = 'butt'
    for (const x of gusts) {
      const life = (t - x.born) / x.takes
      const n = x.points.length
      const front = Math.min(life * 1.5, 1) * n
      const back = Math.max(life * 1.5 - 0.5, 0) * n
      // In pieces, each a little wider and brighter than the one behind it.
      const pieces = 14
      for (let p = 0; p < pieces; p++) {
        const [from, to] = [back + ((front - back) * p) / pieces, back + ((front - back) * (p + 1)) / pieces].map(Math.floor)
        if (to <= from) continue
        g.globalAlpha = 0.75 * ((p + 1) / pieces) * Math.min(1, (1 - life) * 4)
        g.lineWidth = x.wide * (0.4 + p / pieces)
        g.beginPath()
        g.moveTo(...x.points[from])
        for (let k = from + 1; k <= Math.min(to, n - 1); k++) g.lineTo(...x.points[k])
        g.stroke()
      }
    }
  }
  frame = requestAnimationFrame(draw)
}

onMounted(() => {
  turn = window.setInterval(() => { if (!document.hidden) next() }, EVERY)
  blow()
})
onBeforeUnmount(() => {
  clearInterval(turn)
  cancelAnimationFrame(frame)
})
defineExpose({ go: (n: number) => { now.value = n } })
</script>

<template>
  <div class="backdrop" aria-hidden="true">
    <TransitionGroup name="fade">
      <div v-for="(shot, n) in SHOTS" v-show="n === now" :key="shot.file" class="shot" :class="{ still, back: n % 2 }" :style="{ backgroundPosition: shot.at, backgroundImage: n === now || n === (now + SHOTS.length - 1) % SHOTS.length ? `url(${at(shot.file)})` : undefined }" />
    </TransitionGroup>
    <div class="shade" />
    <div class="water" :style="{ opacity: props.deep }" />
    <canvas ref="air" />
  </div>
</template>

<style scoped>
.backdrop, .backdrop > *, .shot { position: absolute; inset: 0; }
.backdrop { overflow: hidden; background: var(--deep); }
.shot { background-size: cover; animation: drift 26s ease-out both; will-change: transform; }
.shot.back { animation-name: drift-back; }
.shot.still { animation: none; }
canvas { width: 100%; height: 100%; }
.shade { background: linear-gradient(90deg, rgba(4, 30, 54, .84) 0%, rgba(4, 30, 54, .5) 36%, transparent 66%), linear-gradient(0deg, rgba(4, 30, 54, .8) 0%, transparent 30%, transparent 84%, rgba(4, 30, 54, .5) 100%); }
.water { background: linear-gradient(160deg, #0b4a7c, #062a48 60%, #05213a); transition: opacity .7s; }
@keyframes drift { from { transform: scale(1.02); } to { transform: scale(1.1) translate(-1.2%, -.8%); } }
@keyframes drift-back { from { transform: scale(1.1) translate(1.2%, 0); } to { transform: scale(1.02); } }
.fade-enter-active, .fade-leave-active { transition: opacity 1.6s ease; }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>
