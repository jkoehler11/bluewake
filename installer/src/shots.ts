/** The pictures behind the window, all taken in BlueWake itself. */
export const SHOTS = [
  { file: 'outset.webp', title: 'Outset Island', at: '0% 50%' },
  { file: 'sail.webp', title: 'The Great Sea', at: '0% 50%' },
  { file: 'tower.webp', title: 'Tower of the Gods', at: '0% 50%' },
  { file: 'hyrule.webp', title: 'Hyrule Castle', at: '0% 50%' },
  { file: 'night.webp', title: 'Dragon Roost Island', at: '0% 50%' },
]
export const at = (file: string) => `/shots/${file}`
