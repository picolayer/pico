import './app.css'
import './lib/cards.css'
import { mount } from 'svelte'
import Root from './lib/components/Root.svelte'
import { detectHost, readingFromHash } from './lib/host'
import { applyAccent, applyTheme, savedAccent, savedTheme } from './lib/monism.svelte'

applyTheme(savedTheme()) // before the first paint: no flash of the other theme
applyAccent(savedAccent())
// The theme and accent chosen in another tab (or window) apply here too.
window.addEventListener('storage', (e) => {
  if (e.key === 'monism.theme') applyTheme(savedTheme())
  if (e.key === 'monism.accent') applyAccent(savedAccent())
})

// A window of its own for something to read (before the host tidies the address).
const reading = readingFromHash(location.hash)
const host = await detectHost()
host.setTheme?.(savedTheme())
host.setAccent?.(savedAccent())
// The panel's window is see-through around its rounded corners (a reading window is plain).
if (reading) document.documentElement.classList.add('reading')
else if (host.desktop) {
  document.documentElement.classList.add('desktop')
  document.body.classList.add('desktop')
}
// The island's window is see-through but for the island; it has a look of its own.
if (host.island) document.documentElement.classList.add('island')
const target = document.getElementById('app')
if (!target) throw new Error('missing #app')
mount(Root, { target, props: { host, reading } })
