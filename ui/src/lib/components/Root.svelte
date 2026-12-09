<script lang="ts">
  import { closeMenus } from '../menus'
  import { HttpApi } from '../api/client'
  import type { Host } from '../host'
  import { isPromptKey } from '../drafts'
  import { ACCENT_KEY, Pico } from '../pico.svelte'
  import Connect from './Connect.svelte'
  import Island from './Island.svelte'
  import Panel from './Panel.svelte'
  import ReadWindow from './ReadWindow.svelte'

  let { host, reading = null }: { host: Host; reading?: { cardId: number; index: number } | null } = $props()

  let pico = $state<Pico | null>(null)
  let signedOut = $state(false)
  let following: AbortController | null = null
  /** The window is in front of you: what's open in it is being read. */
  let inFront = $state(document.visibilityState === 'visible' && document.hasFocus())

  // Your reading time: the card open (or read in its own window) while the window is in front.
  $effect(() => {
    const p = pico
    if (!p) return
    const target = reading ? { card_id: reading.cardId } : p.lookingAt
    p.attention.look(inFront ? target : null)
  })

  async function connect() {
    following?.abort()
    const conn = await host.connection()
    if (!conn) {
      signedOut = true
      return
    }
    signedOut = false
    const client = host.desktop ? 'desktop' : 'browser'
    const m = new Pico(new HttpApi(conn, client), host, { client })
    pico = m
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
    const onError = (e: ErrorEvent) => pico?.track('js_error', { message: e.message, source: e.filename, line: e.lineno })
    const onRejection = (e: PromiseRejectionEvent) => pico?.track('js_error', { message: String(e.reason) })
    const onHide = () => {
      if (document.visibilityState === 'hidden') void pico?.report()
      inFront = document.visibilityState === 'visible' && document.hasFocus()
    }
    // Your reading time counts while the window is in front of you.
    const onFocus = () => (inFront = document.visibilityState === 'visible' && document.hasFocus())
    // Typed in the other window (the panel and the island are two): this one, not in use, follows.
    const onStorage = (e: StorageEvent) => {
      if (isPromptKey(e.key)) pico?.followDraft(e.oldValue, document.hasFocus())
      if (e.key === ACCENT_KEY) pico?.followAccent()
    }
    // The menu bar's Check for Updates…: Settings, saying what it found.
    const offUpdates = host.onCheckUpdates?.(() => {
      pico?.showView('settings', 'menu')
      pico?.checkForUpdates('menu')
    })
    window.addEventListener('error', onError)
    window.addEventListener('unhandledrejection', onRejection)
    document.addEventListener('visibilitychange', onHide)
    window.addEventListener('storage', onStorage)
    window.addEventListener('focus', onFocus)
    window.addEventListener('blur', onFocus)
    // Pico lost focus (you went to another app): what opened out of the panel closes.
    window.addEventListener('blur', closeMenus)
    return () => {
      window.removeEventListener('blur', closeMenus)
      window.removeEventListener('focus', onFocus)
      window.removeEventListener('blur', onFocus)
      offUpdates?.()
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
{:else if pico && reading}
  <ReadWindow {pico} cardId={reading.cardId} index={reading.index} />
{:else if pico && host.island}
  <Island
    {pico}
    island={host.island}
    openUrl={(url) => void pico?.openLink(url)}
    onShown={(f) => host.onShown(f)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{:else if pico}
  <Panel
    {pico}
    desktop={host.desktop}
    openUrl={(url) => void pico?.openLink(url)}
    onShown={(f) => host.onShown(f)}
    fit={(h) => host.fit(h)}
    onSettings={(f) => host.onSettings?.(f) ?? (() => {})}
  />
{/if}
