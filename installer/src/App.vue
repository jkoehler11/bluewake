<script setup lang="ts">
/** The window: the game's pictures behind, the bar on top, one screen in the middle. */
import { computed, onMounted, ref } from 'vue'
import Backdrop from './components/Backdrop.vue'
import WindowBar from './components/WindowBar.vue'
import Disc from './screens/Disc.vue'
import Done from './screens/Done.vue'
import Extras from './screens/Extras.vue'
import Install from './screens/Install.vue'
import Look from './screens/Look.vue'
import Remove from './screens/Remove.vue'
import Welcome from './screens/Welcome.vue'
import { install, load, SCREENS, setup, type Screen } from './setup'
import { real } from './shell'
import { SHOTS } from './shots'

const screens = { welcome: Welcome, disc: Disc, look: Look, extras: Extras, install: Install, done: Done, remove: Remove }
const shot = ref(0)
const backdrop = ref<InstanceType<typeof Backdrop> | null>(null)
const at = computed(() => SCREENS.indexOf(setup.screen))
const deep = computed(() => ({ welcome: 0, disc: 0.8, look: 0.86, extras: 0.8, install: 0.74, done: 0.1, remove: 0.8 })[setup.screen])
const shown = computed(() => setup.screen === 'welcome' || setup.screen === 'done')

onMounted(async () => {
  await load()
  const begin = new URLSearchParams(location.search).get('at')
  if (real || !begin) return
  if (begin === 'install') void install()
  else setup.screen = begin as Screen
})
</script>

<template>
  <Backdrop ref="backdrop" :deep="deep" @shot="shot = $event" />
  <WindowBar />
  <main>
    <Transition name="slide" mode="out-in">
      <component :is="screens[setup.screen]" v-if="setup.loaded" :key="setup.screen" />
    </Transition>
  </main>
  <footer>
    <ol v-if="at >= 0" class="dots" :aria-label="`Step ${at + 1} of ${SCREENS.length}`"><li v-for="(s, n) in SCREENS" :key="s" :class="{ on: n === at, past: n < at }" /></ol>
    <div v-if="shown" class="picks">
      <button v-for="(s, n) in SHOTS" :key="s.file" type="button" :class="{ on: n === shot }" @click="backdrop?.go(n)"><span>{{ s.title }}</span></button>
    </div>
  </footer>
</template>

<style scoped>
main { position: relative; flex: 1; min-height: 0; display: grid; padding: 0 clamp(28px, 5vw, 72px); overflow: hidden auto; }
main > :deep(*) { align-self: center; min-width: 0; }
footer { position: relative; display: flex; align-items: center; gap: 22px; height: 56px; padding: 0 clamp(28px, 5vw, 72px); flex: none; }
.dots { display: flex; align-items: center; gap: 9px; margin: 0 auto 0 0; padding: 0; list-style: none; }
.dots li { width: 9px; height: 9px; border-radius: 50%; background: rgba(242, 250, 255, .32); transition: background .3s, transform .3s; }
.dots li.past { background: var(--foam); }
.dots li.on { background: var(--gold); transform: rotate(45deg) scale(1.35); border-radius: 2px; }
.picks { display: flex; gap: 4px; }
.picks button { padding: 5px 11px; border: 0; border-radius: 14px; background: none; font-size: 13px; font-weight: 700; color: rgba(242, 250, 255, .82); text-shadow: 0 1px 5px rgba(3, 20, 38, .9); cursor: pointer; }
.picks button:hover { color: #fff; }
.picks button.on { background: rgba(6, 34, 59, .7); color: #fff; text-shadow: none; }
@media (max-width: 1040px) { .picks { display: none; } }
</style>
