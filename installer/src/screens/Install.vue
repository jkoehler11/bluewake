<script setup lang="ts">
import { computed } from 'vue'
import Chart from '../components/Chart.vue'
import Icon from '../components/Icon.vue'
import { install, setup, stop } from '../setup'

const NAMES: Record<string, string> = {
  disc: 'Looking at your disc', code: 'Reading the game’s code from it', program: 'Bringing BlueWake aboard', look: 'Setting the look', links: 'Making the shortcuts',
}
const now = computed(() => (setup.sailed >= 1 ? setup.steps.length : setup.steps.indexOf(setup.step)))
const head = computed(() => (setup.problem ? 'Run aground' : setup.sailed >= 1 ? 'Land ahead!' : 'Under way'))
</script>

<template>
  <section>
    <Chart :share="setup.sailed" class="chart" />
    <div>
      <div class="head"><h2>{{ head }}</h2></div>
      <ol>
        <li v-for="(s, n) in setup.steps" :key="s" :class="{ past: n < now, now: n === now, stuck: n === now && setup.problem }"><i><Icon v-if="n < now" name="check" /><Icon v-else-if="n === now && setup.problem" name="cross" /></i>{{ NAMES[s] }}</li>
      </ol>
      <div v-if="setup.problem" class="trouble">
        <p class="bad"><Icon name="warn" />{{ setup.problem }}</p>
        <div class="row">
          <button type="button" class="btn primary" @click="install">Try again</button>
          <button type="button" class="btn" @click="setup.problem = ''; setup.screen = 'disc'">Choose another disc or folder</button>
        </div>
      </div>
      <template v-else>
        <p class="share" role="progressbar" :aria-valuenow="Math.round(setup.sailed * 100)" aria-valuemin="0" aria-valuemax="100">{{ Math.floor(setup.sailed * 100) }}<small>%</small></p>
        <button v-if="setup.working" type="button" class="btn ghost" :disabled="setup.working === 'stopping'" @click="stop">{{ setup.working === 'stopping' ? 'Stopping' : 'Stop' }}</button>
      </template>
    </div>
  </section>
</template>

<style scoped>
section { display: grid; grid-template-columns: min(64vh, 50vw) minmax(0, 1fr); gap: clamp(36px, 5vw, 76px); align-items: center; }
.chart { max-width: 560px; }
ol { display: grid; gap: 13px; margin: 0 0 24px; padding: 0; list-style: none; font-size: 17px; font-weight: 650; }
li { display: flex; align-items: center; gap: 14px; color: var(--muted-2); transition: color .3s; }
li.past, li.now { color: var(--foam); }
li i { display: grid; place-content: center; width: 28px; height: 28px; border-radius: 50%; box-shadow: inset 0 0 0 2px var(--line-strong); }
li.past i { background: var(--green); color: #0a3320; box-shadow: none; }
li.now i { box-shadow: inset 0 0 0 7px var(--gold); animation: beat 1.1s ease-in-out infinite alternate; }
li.stuck i { background: var(--red); color: #4a1509; box-shadow: none; animation: none; }
@keyframes beat { to { box-shadow: inset 0 0 0 11px var(--gold); } }
.share { font: 400 92px/1 var(--head); font-variant-numeric: tabular-nums; }
.share small { font-size: 40px; margin-left: 4px; color: var(--muted); }
.trouble { display: grid; gap: 18px; }
@media (prefers-reduced-motion: reduce) { li.now i { animation: none; } }
</style>
