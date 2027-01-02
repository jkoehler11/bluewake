<script setup lang="ts">
const PATHS = {
  play: 'M7 4.5v15l12-7.5z', check: 'M5 12.5l4.5 4.5L19 7.5', cross: 'M6 6l12 12M18 6L6 18', min: 'M5 12h14', max: 'M6 6h12v12H6z', next: 'M9 5l7 7-7 7', back: 'M15 5l-7 7 7 7',
  folder: 'M3 6.5h6l2 2.5h10v9.5H3z', disc: 'M12 3.5a8.5 8.5 0 1 0 0 17 8.5 8.5 0 0 0 0-17zM12 9.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4z', warn: 'M12 4l9 16H3zM12 10v4.5M12 17.3v.01',
  trash: 'M5 7h14M9 7V4.5h6V7M7 7l1 12.5h8L17 7M10.5 10.5v6M13.5 10.5v6', wide: 'M7 8l-4 4 4 4M17 8l4 4-4 4M3 12h18', save: 'M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6',
}
defineProps<{ name: keyof typeof PATHS }>()
</script>

<template>
  <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path :d="PATHS[name]" :fill="name === 'play' ? 'currentColor' : 'none'" />
  </svg>
</template>

<style scoped>svg { flex: none; display: block; }</style>
