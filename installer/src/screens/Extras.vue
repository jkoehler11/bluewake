<script setup lang="ts">
import Icon from '../components/Icon.vue'
import Tick from '../components/Tick.vue'
import { install, setup } from '../setup'
</script>

<template>
  <section>
    <div class="head"><h2>Before you sail</h2><p v-if="setup.keep">Your settings stay as they are. Only the shortcuts are left to choose.</p><p v-else>A few comforts the GameCube did not have. Leave them as they are if you are not sure.</p></div>
    <div class="panel all">
      <div>
        <Tick v-model="setup.camera" :disabled="setup.keep" title="Camera on the right stick" text="Turns at once, as in newer games." />
        <Tick v-model="setup.nintendo" :disabled="setup.keep" title="Nintendo button layout" text="For Switch controllers: A and B sit where their letters are." />
        <Tick v-model="setup.fullscreen" :disabled="setup.keep" title="Full screen" />
      </div>
      <div>
        <Tick v-model="setup.better" :disabled="setup.keep" title="Better Wind Waker" text="Faster sailing, text and climbing, after the HD version." />
        <Tick v-model="setup.jump" :disabled="setup.keep" title="Jump and sprint" text="Two moves Link never had. Not how the game was meant to be." />
      </div>
    </div>
    <div class="panel links">
      <Tick v-model="setup.menu" :title="setup.windows ? 'In the Start menu' : 'In the applications menu'" />
      <Tick v-model="setup.desktop" title="On the desktop" />
    </div>
    <div class="row end">
      <button type="button" class="btn ghost left" @click="setup.screen = 'look'"><Icon name="back" />Back</button>
      <button type="button" class="btn primary big" @click="install">{{ setup.home?.version ? 'Set up again' : 'Install' }}</button>
    </div>
  </section>
</template>

<style scoped>
section { width: min(900px, 100%); margin: 0 auto; }
.all { display: grid; grid-template-columns: 1fr 1fr; gap: 20px 40px; padding: 30px 34px; }
.all > div { display: grid; gap: 20px; align-content: start; }
.links { display: flex; gap: 20px 48px; flex-wrap: wrap; margin-top: 18px; padding: 24px 34px; }
</style>
