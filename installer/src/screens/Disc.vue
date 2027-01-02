<script setup lang="ts">
/** The player's disc image, and the folder BlueWake goes to. */
import { onBeforeUnmount, onMounted, ref } from 'vue'
import Icon from '../components/Icon.vue'
import { setup } from '../setup'
import * as shell from '../shell'

const over = ref(false)
const looking = ref(false)
let off = () => {}

async function take(path: string | null): Promise<void> {
  if (!path) return
  looking.value = true
  try {
    setup.disc = await shell.lookDisc(path)
  } catch (e) {
    setup.disc = { path, ok: false, packed: false, problem: String(e) }
  } finally {
    looking.value = false
  }
}
async function move(): Promise<void> {
  const to = await shell.chooseFolder(setup.home?.path ?? '')
  if (to) setup.home = await shell.lookHome(to)
}
const name = (path: string) => path.split(/[\\/]/).pop()
onMounted(async () => { off = await shell.dropped((p) => void take(p), (yes) => { over.value = yes }) })
onBeforeUnmount(() => off())
</script>

<template>
  <section>
    <div class="head">
      <h2>Your disc</h2>
      <p>BlueWake plays from your own copy: the American GameCube disc (GZLE01), as an .iso, .gcm or .ciso. It only reads it.</p>
    </div>
    <button type="button" class="panel drop" :class="{ over, ok: setup.disc?.ok }" @click="shell.chooseDisc().then(take)">
      <span class="disc" :class="{ turning: looking }" aria-hidden="true"><i /></span>
      <span v-if="setup.disc" class="what">
        <b>{{ name(setup.disc.path) }}</b>
        <span v-if="setup.disc.ok" class="good"><Icon name="check" />{{ setup.disc.packed ? 'The right disc, packed. It is unpacked first, which takes 1.5 GB.' : 'The right disc, and it is complete.' }}</span>
        <span v-else class="bad"><Icon name="warn" />{{ setup.disc.problem }}</span>
        <small>{{ setup.disc.path }}</small>
      </span>
      <span v-else class="what"><b>Choose your disc image</b><small>or drop it on this window</small></span>
      <span class="btn" aria-hidden="true">{{ setup.disc ? 'Choose another' : 'Choose' }}</span>
    </button>

    <div v-if="setup.home" class="panel places">
      <div>
        <Icon name="folder" />
        <p><b>BlueWake goes to</b><span>{{ setup.home.path }}</span><span v-if="setup.home.problem" class="bad">{{ setup.home.problem }}</span></p>
        <button type="button" class="btn ghost" @click="move">Change</button>
      </div>
      <div>
        <Icon name="save" />
        <p>
          <b>{{ setup.saves ? 'Your saves stay in' : 'Saves are kept in' }}</b><span>{{ setup.data }}</span>
          <span v-if="setup.lost" class="note">BlueWake was last told to keep them in {{ setup.lost }}, which is not there now. If that is on a drive you can connect, do so and start the setup again.</span>
        </p>
      </div>
    </div>
    <div class="row end">
      <button type="button" class="btn ghost left" @click="setup.screen = 'welcome'"><Icon name="back" />Back</button>
      <button type="button" class="btn primary" :disabled="!setup.disc?.ok || looking || Boolean(setup.home?.problem)" @click="setup.screen = 'look'">Next<Icon name="next" /></button>
    </div>
  </section>
</template>

<style scoped>
section { width: min(900px, 100%); margin: 0 auto; }
.drop { display: flex; align-items: center; gap: 26px; width: 100%; padding: 28px 32px; border: 0; text-align: left; cursor: pointer; transition: transform .2s, background .2s; }
.drop:hover, .drop.over { background: rgba(14, 62, 100, .92); }
.drop.over { transform: scale(1.015); }
.what { flex: 1; min-width: 0; display: grid; gap: 3px; }
.what b { font-size: 19px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.what small { color: var(--muted-2); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.good { display: flex; gap: 8px; align-items: center; color: var(--green); font-weight: 700; }
.disc { flex: none; position: relative; width: 92px; height: 92px; border-radius: 50%; background: conic-gradient(from 20deg, #e8f4fb, #9fc6dd, #f7e9ff, #a9d9c6, #fff3cf, #9cc4e2, #e8f4fb); box-shadow: 0 6px 18px rgba(2, 18, 34, .5); opacity: .5; transition: opacity .4s; }
.ok .disc { opacity: 1; }
.disc i { position: absolute; inset: 32px; border-radius: 50%; background: #0b3c62; box-shadow: 0 0 0 7px rgba(255, 255, 255, .5); }
.turning { animation: turn .9s linear infinite; }
@keyframes turn { to { transform: rotate(1turn); } }
.places { display: grid; gap: 14px; margin-top: 18px; padding: 22px 32px; }
.places > div { display: flex; align-items: center; gap: 16px; min-height: 46px; }
.places svg { color: var(--gold); }
.places p { flex: 1; min-width: 0; display: grid; }
.places span { color: var(--muted); overflow-wrap: anywhere; }
.places .note { color: var(--gold); font-size: 14px; }
.places .bad { color: var(--red); }
</style>
