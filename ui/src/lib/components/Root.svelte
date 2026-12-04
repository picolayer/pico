<script lang="ts">
  import { HttpApi } from '../api/client'
  import type { Host } from '../host'
  import { Monism } from '../monism.svelte'
  import Connect from './Connect.svelte'
  import Island from './Island.svelte'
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
    const client = host.desktop ? 'desktop' : 'browser'
    const m = new Monism(new HttpApi(conn, client), host, { client })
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
    // Errors nobody caught end up in the daemon's log, with what you were doing around them.
    const onError = (e: ErrorEvent) => monism?.track('js_error', { message: e.message, source: e.filename, line: e.lineno })
    const onRejection = (e: PromiseRejectionEvent) => monism?.track('js_error', { message: String(e.reason) })
    const onHide = () => {
      if (document.visibilityState === 'hidden') void monism?.report()
    }
    window.addEventListener('error', onError)
    window.addEventListener('unhandledrejection', onRejection)
    document.addEventListener('visibilitychange', onHide)
    return () => {
      following?.abort()
      window.removeEventListener('error', onError)
      window.removeEventListener('unhandledrejection', onRejection)
      document.removeEventListener('visibilitychange', onHide)
    }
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
{:else if monism && host.island}
  <Island
    {monism}
    island={host.island}
    openUrl={(url) => host.openUrl(url)}
    onShown={(f) => host.onShown(f)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{:else if monism}
  <Panel
    {monism}
    desktop={host.desktop}
    openUrl={(url) => host.openUrl(url)}
    onShown={(f) => host.onShown(f)}
    fit={(h) => host.fit(h)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{/if}
