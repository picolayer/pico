<script lang="ts">
  import { HttpApi } from '../api/client'
  import type { Host } from '../host'
  import { isPromptKey } from '../drafts'
  import { Monism } from '../monism.svelte'
  import Connect from './Connect.svelte'
  import Island from './Island.svelte'
  import Panel from './Panel.svelte'
  import ReadWindow from './ReadWindow.svelte'

  let { host, reading = null }: { host: Host; reading?: { cardId: number; index: number } | null } = $props()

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
    void m.loadSettings()
    void m.loadEditors()
    // A window for reading one thing: it doesn't follow what's happening.
    if (reading) return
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
    // Typed in the other window (the panel and the island are two): this one, not in use, follows.
    const onStorage = (e: StorageEvent) => {
      if (isPromptKey(e.key) && !document.hasFocus()) monism?.restoreDraft()
    }
    window.addEventListener('error', onError)
    window.addEventListener('unhandledrejection', onRejection)
    document.addEventListener('visibilitychange', onHide)
    window.addEventListener('storage', onStorage)
    return () => {
      following?.abort()
      window.removeEventListener('error', onError)
      window.removeEventListener('unhandledrejection', onRejection)
      document.removeEventListener('visibilitychange', onHide)
      window.removeEventListener('storage', onStorage)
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
{:else if monism && reading}
  <ReadWindow {monism} cardId={reading.cardId} index={reading.index} />
{:else if monism && host.island}
  <Island
    {monism}
    island={host.island}
    openUrl={(url) => void monism?.openLink(url)}
    onShown={(f) => host.onShown(f)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{:else if monism}
  <Panel
    {monism}
    desktop={host.desktop}
    openUrl={(url) => void monism?.openLink(url)}
    onShown={(f) => host.onShown(f)}
    fit={(h) => host.fit(h)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{/if}
