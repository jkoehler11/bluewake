<script setup lang="ts">
/** The Great Sea as a chart of 7 by 7 squares. Where the boat has been, the square is drawn in; the rest is blank paper. */
import { computed } from 'vue'

const props = defineProps<{ /** 0 to 1 */ share: number }>()
const N = 7
const S = 60
// The islands that players know, in the squares where the game has them.
const NAMES: Record<number, string> = { 1: 'Forsaken Fortress', 11: 'Windfall', 13: 'Dragon Roost', 23: 'Greatfish', 26: 'Tower of the Gods', 41: 'Forest Haven', 44: 'Outset' }

/** Always the same numbers, so that the sea is the same each time. */
function dice(seed: number): () => number {
  let a = seed * 7919 + 13
  return () => {
    a = (a * 48271) % 2147483647
    return a / 2147483647
  }
}
function blob(x: number, y: number, r: number, roll: () => number): string {
  const count = 9
  const p = Array.from({ length: count }, (_, n) => {
    const far = r * (0.68 + roll() * 0.5)
    const turn = (n / count) * Math.PI * 2
    return [x + Math.cos(turn) * far * 1.15, y + Math.sin(turn) * far * 0.85]
  })
  const mid = (a: number[], b: number[]) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
  const first = mid(p[count - 1], p[0])
  return `M${first.map((v) => v.toFixed(1))}` + p.map((a, n) => `Q${a.map((v) => v.toFixed(1))} ${mid(a, p[(n + 1) % count]).map((v) => v.toFixed(1))}`).join('') + 'Z'
}

const squares = Array.from({ length: N * N }, (_, i) => {
  const roll = dice(i + 1)
  const [col, row] = [i % N, Math.floor(i / N)]
  const named = NAMES[i + 1]
  const [x, y] = [(col + 0.5) * S + (named ? 0 : (roll() - 0.5) * 20), (row + 0.5) * S + (named ? -5 : (roll() - 0.5) * 20)]
  const r = named ? 14 : 5 + roll() * 7
  // The boat starts in the lowest row and goes to and fro, up to the first.
  const up = N - 1 - row
  const turn = up * N + (up % 2 ? N - 1 - col : col)
  const waves = Array.from({ length: 2 }, () => [(col + 0.15 + roll() * 0.55) * S, (row + 0.15 + roll() * 0.7) * S])
  return { i, col, row, turn, named, shore: blob(x, y, r + 4, dice(i + 1)), land: blob(x, y, r, dice(i + 1)), x, y, waves }
})

const way = Array.from({ length: N * N }, (_, n) => squares.find((s) => s.turn === n)!).map((s) => [(s.col + 0.5) * S, (s.row + 0.5) * S + 14])
const far = computed(() => Math.min(Math.max(props.share, 0), 1) * (way.length - 1))
const boat = computed(() => {
  const n = Math.min(Math.floor(far.value), way.length - 2)
  const part = far.value - n
  const [a, b] = [way[n], way[n + 1]]
  return { x: a[0] + (b[0] - a[0]) * part, y: a[1] + (b[1] - a[1]) * part, left: b[0] < a[0] || (b[0] === a[0] && Math.floor(way[n][1] / S) % 2 === 1) }
})
const wake = computed(() => [...way.slice(0, Math.floor(far.value) + 1), [boat.value.x, boat.value.y]].map((p) => p.join(',')).join(' '))
const seen = (turn: number) => props.share > 0 && turn <= far.value + 0.5
</script>

<template>
  <div class="paper">
    <svg :viewBox="`-3 -3 ${N * S + 6} ${N * S + 6}`" role="img" aria-label="A chart of the Great Sea that fills in as BlueWake is set up">
      <g v-for="s in squares" :key="s.i">
        <rect :x="s.col * S" :y="s.row * S" :width="S" :height="S" class="blank" />
        <path :d="`M${s.col * S + 24} ${s.row * S + 30}h12M${s.col * S + 30} ${s.row * S + 24}v12`" class="cross" />
        <g class="drawn" :class="{ seen: seen(s.turn) }">
          <rect :x="s.col * S" :y="s.row * S" :width="S" :height="S" class="sea" :class="{ odd: (s.col + s.row) % 2 }" />
          <path v-for="(w, k) in s.waves" :key="k" :d="`M${w[0]} ${w[1]}q3-4 6 0t6 0`" class="wave" />
          <path :d="s.shore" class="shore" /><path :d="s.land" class="land" />
          <text v-if="s.named" :x="s.col * S + S / 2" :y="s.row * S + S - 5" :textLength="s.named.length > 12 ? S - 6 : undefined" lengthAdjust="spacingAndGlyphs">{{ s.named }}</text>
        </g>
      </g>
      <path v-for="n in N + 1" :key="n" :d="`M${(n - 1) * S} 0v${N * S}M0 ${(n - 1) * S}h${N * S}`" class="grid" />
      <template v-if="share > 0">
        <polyline :points="wake" class="wake" />
        <g :transform="`translate(${boat.x} ${boat.y}) scale(${boat.left ? -1 : 1} 1)`" class="boat">
          <path d="M-2-27v24" class="mast" /><path d="M0-26Q17-20 13-5 6-9 0-6z" class="sail" /><path d="M3-16q4-5 7 0-3 4-7 0z" class="sign" />
          <path d="M-16-4H13q5-1 7-8 4 9-3 14-3 4-9 4H-9q-5 0-7-10z" class="hull" /><path d="M18-11l5-5M17-13l1-6" class="horn" />
        </g>
      </template>
    </svg>
  </div>
</template>

<style scoped>
.paper { position: relative; padding: 15px; border-radius: 6px; background: radial-gradient(circle at 30% 20%, #f8ecca, var(--paper) 55%, var(--paper-2)); box-shadow: 0 20px 50px rgba(2, 18, 34, .55), inset 0 0 34px rgba(140, 96, 34, .4); transform: rotate(-1.2deg); }
svg { display: block; width: 100%; height: 100%; overflow: visible; }
.blank { fill: none; }
.cross { stroke: #b99a5c; stroke-width: 1.4; opacity: .55; }
.grid { stroke: #8a6a33; stroke-width: 1.2; fill: none; }
.drawn { opacity: 0; transition: opacity .7s ease; }
.drawn.seen { opacity: 1; }
.sea { fill: #4fa7d8; } .sea.odd { fill: #459bce; }
.wave { fill: none; stroke: #e5f6ff; stroke-width: 1.5; stroke-linecap: round; opacity: .8; }
.shore { fill: #f4e6b4; } .land { fill: #5faa4b; stroke: #33682b; stroke-width: 1.2; }
text { font: 700 8.5px var(--font); text-anchor: middle; fill: #0b2e4c; paint-order: stroke; stroke: #bfe4f6; stroke-width: 2.4px; stroke-linejoin: round; }
.wake { fill: none; stroke: #fff; stroke-width: 2; stroke-dasharray: 2 5; stroke-linecap: round; }
.mast { stroke: #5b3413; stroke-width: 2.4; } .sail { fill: #fff8e6; stroke: #5b3413; stroke-width: 1.2; } .sign { fill: #2e86c9; }
.hull { fill: #d13a22; stroke: #57170c; stroke-width: 1.4; stroke-linejoin: round; } .horn { stroke: #f2b21c; stroke-width: 2.8; stroke-linecap: round; }
</style>
