import './app.css'
import './lib/cards.css'
import { mount } from 'svelte'
import Root from './lib/components/Root.svelte'
import { detectHost } from './lib/host'
import { applyTheme, savedTheme } from './lib/monism.svelte'

applyTheme(savedTheme()) // before the first paint: no flash of the other theme
// The theme chosen in another tab applies here too.
window.addEventListener('storage', (e) => {
  if (e.key === 'monism.theme') applyTheme(savedTheme())
})

const host = await detectHost()
host.setTheme?.(savedTheme())
// The panel's window is see-through around its rounded corners.
if (host.desktop) {
  document.documentElement.classList.add('desktop')
  document.body.classList.add('desktop')
}
// The island's window is see-through but for the island; it has a look of its own.
if (host.island) document.documentElement.classList.add('island')
const target = document.getElementById('app')
if (!target) throw new Error('missing #app')
mount(Root, { target, props: { host } })
