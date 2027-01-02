<script setup lang="ts">
import Icon from '../components/Icon.vue'
import { play, setup, there } from '../setup'
</script>

<template>
  <section>
    <h1>BlueWake</h1>
    <p class="lead">The Wind Waker, running on your computer as a program of its own. Bring your GameCube disc image, and the wind does the rest.</p>
    <p v-if="setup.lacks" class="bad"><Icon name="warn" />{{ setup.lacks }}</p>
    <p v-if="setup.problem" class="bad"><Icon name="warn" />{{ setup.problem }}</p>
    <div class="row">
      <template v-if="there">
        <button type="button" class="btn primary big" @click="play"><Icon name="play" />Play</button>
        <button type="button" class="btn big" @click="setup.screen = 'disc'">Set up again</button>
      </template>
      <button v-else type="button" class="btn primary big" @click="setup.screen = 'disc'">Set sail<Icon name="next" /></button>
    </div>
    <p v-if="there" class="small"><button type="button" class="link" @click="setup.screen = 'remove'">Remove BlueWake</button></p>
    <p v-else-if="setup.saves" class="small"><Icon name="save" />Your saves from before are found, and go on where you left them.</p>
  </section>
</template>

<style scoped>
section { max-width: 540px; display: grid; gap: 22px; }
h1 { font-size: clamp(76px, 10.5vw, 124px); letter-spacing: -.01em; text-shadow: 0 4px 0 rgba(3, 30, 56, .55), 0 10px 40px rgba(3, 20, 38, .6); }
.lead { font-size: 19px; font-weight: 600; text-shadow: 0 1px 10px rgba(3, 20, 38, .8); text-wrap: pretty; }
.small { display: flex; align-items: center; gap: 9px; font-size: 14.5px; text-shadow: 0 1px 8px rgba(3, 20, 38, .9); }
</style>
