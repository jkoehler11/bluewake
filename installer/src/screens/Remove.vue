<script setup lang="ts">
/** Takes BlueWake away. The saves stay: whoever wants them gone finds their folder here. */
import { onMounted, ref } from 'vue'
import Icon from '../components/Icon.vue'
import { setup } from '../setup'
import { pane, remove, show, weight } from '../shell'

const gb = ref<number | null>(null)
const gone = ref(false)
const others = ref(false)
onMounted(async () => { if (setup.home) gb.value = await weight(setup.home.path).catch(() => null) })

async function go(): Promise<void> {
  if (!setup.home) return
  Object.assign(setup, { working: 'removing', problem: '' })
  try {
    others.value = await remove(setup.home.path)
    gone.value = true
  } catch (e) {
    setup.problem = String(e)
  } finally {
    setup.working = ''
  }
}
function back(): void {
  setup.problem = ''
  setup.screen = 'welcome'
}
</script>

<template>
  <section>
    <div class="head">
      <h2>{{ gone ? 'BlueWake is gone' : 'Remove BlueWake?' }}</h2>
      <p v-if="gone">Your saves and settings are still there, and so is your disc image. {{ others ? 'The folder stays too, as it holds other things.' : '' }}</p>
      <p v-else>The program and its shortcuts go{{ gb ? `, and ${gb.toFixed(1)} GB come free` : '' }}. Your saves, your settings and your disc image stay.</p>
    </div>
    <div class="panel"><Icon name="save" /><p><b>Your saves</b><span>{{ setup.data }}</span></p><button type="button" class="btn ghost" @click="show().catch((e) => { setup.problem = String(e) })">Show</button></div>
    <p v-if="setup.problem" class="bad"><Icon name="warn" />{{ setup.problem }}</p>
    <div class="row end">
      <button v-if="gone" type="button" class="btn primary" @click="pane()?.close()">Close</button>
      <template v-else>
        <button type="button" class="btn ghost left" :disabled="setup.working === 'removing'" @click="back"><Icon name="back" />Back</button>
        <button type="button" class="btn" :disabled="setup.working === 'removing'" @click="go"><Icon name="trash" />{{ setup.working === 'removing' ? 'Removing' : 'Remove' }}</button>
      </template>
    </div>
  </section>
</template>

<style scoped>
section { width: min(720px, 100%); margin: 0 auto; display: grid; gap: 4px; }
.panel { display: flex; align-items: center; gap: 16px; padding: 24px 32px; margin-bottom: 14px; }
.panel svg { color: var(--gold); } .panel p { flex: 1; display: grid; min-width: 0; } .panel span { color: var(--muted); overflow-wrap: anywhere; }
</style>
