import './app.css'
import './lib/cards.css'
import { mount } from 'svelte'
import Root from './lib/components/Root.svelte'
import { detectHost } from './lib/host'
import { applyTheme, savedTheme } from './lib/monism.svelte'

applyTheme(savedTheme()) // before the first paint: no flash of the other theme

const host = await detectHost()
host.setTheme?.(savedTheme())
if (host.desktop) {
  document.documentElement.classList.add('desktop')
  document.body.classList.add('desktop')
}
const target = document.getElementById('app')
if (!target) throw new Error('missing #app')
mount(Root, { target, props: { host } })
