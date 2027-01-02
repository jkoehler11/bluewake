<script setup lang="ts">
/** How the game looks. The picture shows each choice against the GameCube's. */
import Compare from '../components/Compare.vue'
import Icon from '../components/Icon.vue'
import Tick from '../components/Tick.vue'
import { setup, type Look, type Motion, type Shape } from '../setup'

const LOOKS: { id: Look; title: string; text: string }[] = [
  { id: 'original', title: 'GameCube', text: 'The picture of 2003: 480 lines, 4:3.' },
  { id: 'sharp', title: 'Sharp & wide', text: 'As fine as your screen, and it fills it.' },
  { id: 'hd', title: 'HD look', text: 'Also soft shading, bright edges and glow, after the Wii U version. Wants a better graphics card.' },
]
const SHAPES: Shape[] = ['16:9', '16:10', '21:9']
const MOTIONS: { id: Motion; title: string }[] = [{ id: '30', title: '30, as made' }, { id: '60', title: '60' }, { id: '120', title: '120' }]
</script>

<template>
  <section>
    <div class="head"><h2>How it looks</h2><p v-if="setup.keep">The game stays as you have set it. F1 changes it while you play.</p><p v-else>Drag across the picture to compare. All of this can be changed in the game with F1.</p></div>
    <div class="sides" :class="{ kept: setup.keep }">
      <Compare :look="setup.look" />
      <div class="options">
        <Tick v-if="setup.tuned" v-model="setup.keep" class="keep" title="Keep the settings I have" text="You have played before. Turn this off to choose anew." />
        <template v-if="!setup.keep">
        <fieldset>
          <legend class="away">Look</legend>
          <label v-for="l in LOOKS" :key="l.id" class="look" :class="{ on: setup.look === l.id }"><input v-model="setup.look" type="radio" name="look" :value="l.id" /><b>{{ l.title }}</b><small>{{ l.text }}</small></label>
        </fieldset>
        <fieldset :disabled="setup.look === 'original'" class="chips">
          <legend>Shape of your screen</legend>
          <label v-for="s in SHAPES" :key="s" :class="{ on: setup.shape === s && setup.look !== 'original' }"><input v-model="setup.shape" type="radio" name="shape" :value="s" />{{ s }}</label>
        </fieldset>
        <fieldset class="chips">
          <legend>Frames a second <small v-if="setup.motion !== '30'">still experimental</small></legend>
          <label v-for="m in MOTIONS" :key="m.id" :class="{ on: setup.motion === m.id }"><input v-model="setup.motion" type="radio" name="motion" :value="m.id" />{{ m.title }}</label>
        </fieldset>
        </template>
      </div>
    </div>
    <div class="row end">
      <button type="button" class="btn ghost left" @click="setup.screen = 'disc'"><Icon name="back" />Back</button>
      <button type="button" class="btn primary" @click="setup.screen = 'extras'">Next<Icon name="next" /></button>
    </div>
  </section>
</template>

<style scoped>
.sides { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(310px, 1fr); gap: 30px; align-items: center; }
.options { display: grid; gap: 14px; }
fieldset { min-width: 0; margin: 0; padding: 0; border: 0; display: grid; gap: 8px; transition: opacity .2s; }
fieldset:disabled { opacity: .42; }
legend { padding: 0; margin-bottom: 6px; font-weight: 750; font-size: 14.5px; }
legend small { margin-left: 6px; color: var(--gold); }
.away { position: absolute; clip-path: inset(50%); }
label { position: relative; cursor: pointer; }
fieldset:disabled label { cursor: default; }
input { position: absolute; opacity: 0; }
.look { display: grid; padding: 10px 18px; border-radius: 16px; background: var(--panel); box-shadow: inset 0 0 0 2px transparent; transition: box-shadow .15s, background .15s; }
.look b { font-size: 16.5px; } .look small { font-size: 13.5px; line-height: 1.38; color: var(--muted); }
.look:hover { background: rgba(14, 62, 100, .92); }
.look.on { background: var(--paper); color: var(--ink); box-shadow: inset 0 0 0 3px var(--gold); } .look.on small { color: #66512c; }
.chips { display: flex; flex-wrap: wrap; }
.chips label { padding: 6px 17px; border-radius: 18px; background: var(--panel); font-weight: 750; }
.chips label.on { background: var(--gold); color: var(--ink); }
@media (max-height: 745px) { .options { gap: 9px; } .look { padding: 7px 16px; } .head { margin-bottom: 10px; } .row.end { margin-top: 10px; } }
label:has(:focus-visible) { outline: 3px solid var(--gold); outline-offset: 3px; }
</style>
