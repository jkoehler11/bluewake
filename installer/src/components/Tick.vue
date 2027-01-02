<script setup lang="ts">
/** A switch with a name and a line that says what it does. */
defineProps<{ title: string; text?: string; disabled?: boolean }>()
const on = defineModel<boolean>({ required: true })
</script>

<template>
  <label :class="{ on, off: disabled }">
    <input v-model="on" type="checkbox" role="switch" :disabled="disabled" />
    <i aria-hidden="true" />
    <span><b>{{ title }}</b><small v-if="text">{{ text }}</small></span>
  </label>
</template>

<style scoped>
label { position: relative; display: flex; gap: 14px; align-items: flex-start; cursor: pointer; }
label.off { opacity: .45; cursor: default; }
input { position: absolute; opacity: 0; width: 44px; height: 26px; margin: 0; cursor: inherit; }
i { position: relative; flex: none; width: 44px; height: 26px; border-radius: 13px; background: rgba(190, 228, 250, .18); box-shadow: inset 0 0 0 2px var(--line-strong); transition: background .2s; }
i::after { content: ''; position: absolute; left: 4px; top: 4px; width: 18px; height: 18px; border-radius: 50%; background: var(--foam); transition: transform .2s; }
.on i { background: var(--gold); box-shadow: inset 0 0 0 2px #ffe08a; }
.on i::after { transform: translateX(18px); background: var(--ink); }
input:focus-visible + i { outline: 3px solid var(--gold); outline-offset: 3px; }
span { display: grid; }
b { font-weight: 750; line-height: 26px; }
small { font-size: 13.5px; line-height: 1.4; color: var(--muted); }
</style>
