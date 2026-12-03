import './app.css'
import { mount } from 'svelte'
import Root from './lib/components/Root.svelte'
import { detectHost } from './lib/host'

const host = await detectHost()
if (host.desktop) document.body.classList.add('desktop')
const target = document.getElementById('app')
if (!target) throw new Error('missing #app')
mount(Root, { target, props: { host } })
