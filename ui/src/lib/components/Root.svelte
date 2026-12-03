<script lang="ts">
  import { HttpApi } from '../api/client'
  import type { Host } from '../host'
  import { Monism } from '../monism.svelte'
  import Connect from './Connect.svelte'
  import Panel from './Panel.svelte'

  let { host }: { host: Host } = $props()

  let monism = $state<Monism | null>(null)
  let signedOut = $state(false)
  let following: AbortController | null = null

  async function connect() {
    following?.abort()
    const conn = await host.connection()
    if (!conn) {
      signedOut = true
      return
    }
    signedOut = false
    const m = new Monism(new HttpApi(conn), host)
    monism = m
    following = new AbortController()
    await m.follow(following.signal)
    if (m.status === 'unauthorized') {
      host.forgetToken()
      signedOut = true
    }
  }

  $effect(() => {
    void connect()
    return () => following?.abort()
  })
</script>

{#if signedOut}
  <Connect
    desktop={host.desktop}
    onconnect={(token) => {
      host.saveToken(token)
      void connect()
    }}
  />
{:else if monism}
  <Panel {monism} desktop={host.desktop} openUrl={(url) => host.openUrl(url)} onShown={(f) => host.onShown(f)} />
{/if}
