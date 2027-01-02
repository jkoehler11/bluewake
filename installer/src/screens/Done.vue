<script setup lang="ts">
import Icon from '../components/Icon.vue'
import { play, setup } from '../setup'
import { show } from '../shell'

const open = (what?: string) => show(what).catch((e) => { setup.problem = String(e) })
</script>

<template>
  <section>
    <h1>The wind is with you</h1>
    <p class="lead">BlueWake is ready. {{ setup.menu ? (setup.windows ? 'You find it in the Start menu from now on.' : 'You find it in your applications menu from now on.') : 'Start it from its folder any time.' }} F1 opens its settings while you play.</p>
    <p v-if="setup.lacks || setup.problem" class="bad"><Icon name="warn" />{{ setup.problem || setup.lacks }}</p>
    <div class="row">
      <button type="button" class="btn primary big" @click="play"><Icon name="play" />Play</button>
      <button type="button" class="btn" @click="open(setup.home?.path)"><Icon name="folder" />Show folder</button>
    </div>
    <p class="small">{{ setup.disc?.packed ? 'The game plays from the copy it unpacked. Your .ciso is free to move.' : 'Leave your disc image where it is: the game reads it while you play.' }}</p>
  </section>
</template>

<style scoped>
section { max-width: 590px; display: grid; gap: 22px; }
h1 { font-size: clamp(54px, 6.6vw, 82px); text-shadow: 0 3px 0 rgba(3, 30, 56, .55), 0 10px 40px rgba(3, 20, 38, .6); }
.lead { font-size: 18px; font-weight: 600; max-width: 50ch; text-shadow: 0 1px 10px rgba(3, 20, 38, .8); }
.small { font-size: 14.5px; text-shadow: 0 1px 8px rgba(3, 20, 38, .9); }
</style>
