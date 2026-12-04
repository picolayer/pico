<script lang="ts">
  import { AppWindow, Check, Copy, ExternalLink, Monitor, Moon, Sun, TabletSmartphone } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { describe } from '../api/client'
  import type { SlackStatus } from '../api/types/SlackStatus'
  import type { WritingStyle } from '../api/types/WritingStyle'
  import type { LifeContext } from '../api/types/LifeContext'
  import { type Monism, THEMES } from '../monism.svelte'

  // Settings: a tab in the panel (the gear, ⌘, or the menu bar's Settings…). Slack, step by
  // step; how monism looks.
  let { monism, onopen }: { monism: Monism; onopen: (url: string) => void } = $props()
  const api = $derived(monism.api)

  let slack = $state<SlackStatus | null>(null)
  let userToken = $state('')
  let appToken = $state('')
  let connecting = $state(false)
  let error = $state<string | null>(null)
  let copied = $state(false)
  let channels = $state('')
  let channelsSaved = $state(false)
  let style = $state<WritingStyle | null>(null)
  let contexts = $state<LifeContext[]>([])
  let contextsSaved = $state(false)
  let learning = $state(false)

  const SLACK_APPS = 'https://api.slack.com/apps?new_app=1'

  async function refresh() {
    try {
      const s = await api.slack()
      if (slack === null || slack.channels.join(',') !== s.channels.join(',')) channels = s.channels.join(', ')
      slack = s
    } catch (e) {
      error = `Can't reach monism: ${describe(e)}`
    }
  }

  // Connecting takes a moment after the tokens are in: keep looking while Settings is open.
  onMount(() => void monism.loadLook())
  onMount(() => {
    void refresh()
    void api.contexts().then(
      (c) => (contexts = c.length > 0 ? c : [{ name: 'work', about: '' }, { name: 'personal', about: '' }]),
      () => {},
    )
    void api.slackStyle().then(
      (s) => (style = s),
      () => {},
    )
    const t = setInterval(() => void refresh(), 2000)
    return () => clearInterval(t)
  })

  async function copyManifest() {
    try {
      const manifest = await api.slackManifest()
      await navigator.clipboard.writeText(JSON.stringify(manifest, null, 2))
      copied = true
      setTimeout(() => (copied = false), 2000)
    } catch (e) {
      error = `Couldn't copy the manifest: ${describe(e)}`
    }
  }

  async function connect(e: SubmitEvent) {
    e.preventDefault()
    connecting = true
    error = null
    try {
      slack = await api.slackConnect(userToken.trim(), appToken.trim())
      userToken = ''
      appToken = ''
    } catch (err) {
      error = describe(err)
    } finally {
      connecting = false
    }
  }

  async function saveContexts(e: SubmitEvent) {
    e.preventDefault()
    error = null
    try {
      contexts = await api.setContexts(contexts)
      contextsSaved = true
      setTimeout(() => (contextsSaved = false), 2000)
    } catch (err) {
      error = `Couldn't save the contexts: ${describe(err)}`
    }
  }

  async function learn() {
    learning = true
    error = null
    try {
      style = await api.learnSlackStyle()
    } catch (e) {
      error = `Couldn't learn how you write: ${describe(e)}`
    } finally {
      learning = false
    }
  }

  async function disconnect() {
    error = null
    try {
      slack = await api.slackDisconnect()
    } catch (e) {
      error = describe(e)
    }
  }

  async function saveChannels(e: SubmitEvent) {
    e.preventDefault()
    const list = channels
      .split(/[\s,]+/)
      .map((c) => c.trim())
      .filter(Boolean)
    try {
      slack = await api.slackChannels(list)
      channels = slack.channels.join(', ')
      channelsSaved = true
      setTimeout(() => (channelsSaved = false), 2000)
    } catch (err) {
      error = describe(err)
    }
  }

  const status = $derived(
    slack === null
      ? 'Checking…'
      : slack.connected
        ? `Connected as ${slack.user ?? '?'} in ${slack.team ?? '?'}`
        : slack.configured
          ? (slack.error ?? 'Connecting…')
          : 'Not connected',
  )
  const icons = { dark: Moon, light: Sun, system: Monitor }
  /** How monism shows itself on the desktop. */
  const LOOKS = [
    { look: 'panel', label: 'Panel', icon: AppWindow, about: 'in the middle of the screen, with the hotkey' },
    { look: 'island', label: 'Island', icon: TabletSmartphone, about: 'in the notch: point at it to open' },
  ] as const
</script>

<div class="settings">
  <h1>Settings</h1>

  <section aria-labelledby="slack-title">
    <h2 id="slack-title">Slack</h2>
    <p class="lede">
      Your DMs, @mentions and threads you're in come to monism; it drafts replies, and sends one only when you say
      so.
    </p>
    <p class="status" data-testid="slack-status">
      <span class="dot" class:on={slack?.connected} class:off={slack?.configured && !slack?.connected}></span>
      {status}
    </p>

    {#if slack && !slack.configured}
      <ol class="steps">
        <li>
          Create monism's Slack app: open Slack's apps page, choose <b>From a manifest</b>, pick your workspace, and
          paste the manifest.
          <span class="row">
            <button type="button" onclick={copyManifest}
              >{#if copied}<Check size={13} /> Copied{:else}<Copy size={13} /> Copy manifest{/if}</button
            >
            <a
              href={SLACK_APPS}
              onclick={(e) => {
                e.preventDefault()
                onopen(SLACK_APPS)
              }}>Open Slack's apps page <ExternalLink size={12} /></a
            >
          </span>
        </li>
        <li>Install it to your workspace, then copy the <b>User OAuth Token</b> (xoxp-…) from OAuth &amp; Permissions.</li>
        <li>Under Basic Information → App-Level Tokens, generate one with <b>connections:write</b> (xapp-…).</li>
        <li>
          Paste both here. They stay on this Mac.
          <form class="connect" onsubmit={connect}>
            <input
              type="password"
              bind:value={userToken}
              placeholder="User OAuth Token (xoxp-…)"
              aria-label="User OAuth Token"
              autocomplete="off"
            />
            <input
              type="password"
              bind:value={appToken}
              placeholder="App-Level Token (xapp-…)"
              aria-label="App-Level Token"
              autocomplete="off"
            />
            <button type="submit" class="primary" disabled={connecting || !userToken.trim() || !appToken.trim()}
              >{connecting ? 'Checking…' : 'Connect'}</button
            >
          </form>
        </li>
      </ol>
    {:else if slack}
      <p class="hint">
        To let monism draft DMs to anyone and learn how you write, update the app once: copy the manifest, paste it on
        your app's App Manifest page in Slack, save, and reinstall when Slack asks.
      </p>
      <p class="row">
        <button type="button" onclick={copyManifest}
          >{#if copied}<Check size={13} /> Copied{:else}<Copy size={13} /> Copy manifest{/if}</button
        >
        <a
          href="https://api.slack.com/apps"
          onclick={(e) => {
            e.preventDefault()
            onopen('https://api.slack.com/apps')
          }}>Your Slack apps <ExternalLink size={12} /></a
        >
        <button type="button" onclick={disconnect}>Disconnect</button>
      </p>
    {/if}

    {#if slack?.configured}
      <div class="style" aria-labelledby="style-title">
        <h3 id="style-title">How you write</h3>
        {#if style}
          <p class="hint">
            Drafts follow this, learned from {style.messages} of your messages on {new Date(style.learned_at).toLocaleDateString()}.
          </p>
          <p class="learned" data-testid="writing-style">{style.text}</p>
        {:else}
          <p class="hint">monism reads your recent messages and writes drafts the way you do.</p>
        {/if}
        <button type="button" onclick={learn} disabled={learning}>{learning ? 'Learning…' : style ? 'Learn again' : 'Learn now'}</button>
      </div>
    {/if}

    <form class="channels" onsubmit={saveChannels}>
      <label for="channels">Also bring every message from these channels</label>
      <span class="row">
        <input id="channels" bind:value={channels} placeholder="#incidents, #alerts" autocomplete="off" />
        <button type="submit">{channelsSaved ? 'Saved' : 'Save'}</button>
      </span>
    </form>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </section>

  <section aria-labelledby="contexts-title">
    <h2 id="contexts-title">Contexts</h2>
    <p class="lede">
      Keep work and personal apart: say what belongs to each, and which tools and accounts it uses ("Notion
      through the ntn CLI"). monism puts every ask in one and keeps to its tools.
    </p>
    <form class="contexts" onsubmit={saveContexts}>
      {#each contexts as c, i (i)}
        <div class="context">
          <input bind:value={c.name} aria-label="Context name" placeholder="work" autocomplete="off" />
          <textarea
            bind:value={c.about}
            aria-label="What belongs to {c.name || 'it'}"
            rows="2"
            placeholder="Notion through the Notion MCP; Slack; the monorepo; the amplified AWS profile"
          ></textarea>
          <button type="button" aria-label="Remove {c.name || 'context'}" onclick={() => (contexts = contexts.filter((_, k) => k !== i))}
            >Remove</button
          >
        </div>
      {/each}
      <span class="row">
        <button type="button" onclick={() => (contexts = [...contexts, { name: '', about: '' }])}>Add a context</button>
        <button type="submit" class="primary">{contextsSaved ? 'Saved' : 'Save contexts'}</button>
      </span>
    </form>
  </section>

  <section aria-labelledby="look-title">
    <h2 id="look-title">Appearance</h2>
    {#if monism.look}
      <div class="themes looks" role="radiogroup" aria-label="Look">
        {#each LOOKS as l (l.look)}
          <button
            type="button"
            role="radio"
            aria-checked={monism.look === l.look}
            class:on={monism.look === l.look}
            title={l.about}
            onclick={() => monism.setLook(l.look, 'mouse')}><l.icon size={13} /> {l.label}</button
          >
        {/each}
      </div>
    {/if}
    <div class="themes" role="radiogroup" aria-label="Theme">
      {#each THEMES as t (t)}
        {@const Icon = icons[t]}
        <button
          type="button"
          role="radio"
          aria-checked={monism.theme === t}
          class:on={monism.theme === t}
          onclick={() => monism.setTheme(t, 'mouse')}
          ><Icon size={13} /> {t}</button
        >
      {/each}
    </div>
  </section>
</div>

<style>
  .settings {
    padding: 4px 16px 6px;
    color: var(--text);
  }
  h1 {
    margin: 2px 0 10px;
    font: 600 15px var(--sans);
  }
  section {
    padding: 12px 0;
    border-top: 1px solid var(--border);
  }
  h2 {
    margin: 0 0 6px;
    font: 600 14px var(--sans);
  }
  .lede,
  .hint {
    margin: 0 0 10px;
    color: var(--muted);
  }
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 12px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--dim);
  }
  .dot.on {
    background: var(--green);
  }
  .dot.off {
    background: var(--yellow);
  }
  .steps {
    display: grid;
    gap: 12px;
    margin: 0 0 14px;
    padding-left: 20px;
    color: var(--muted);
  }
  .steps b {
    color: var(--text);
    font-weight: 500;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
  }
  .connect {
    display: grid;
    gap: 8px;
    margin-top: 8px;
  }
  .channels {
    display: grid;
    gap: 2px;
    margin-top: 4px;
  }
  .channels label {
    color: var(--muted);
  }
  .channels .row input {
    flex: 1;
  }
  input {
    box-sizing: border-box;
    min-width: 0;
    padding: 7px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--raised);
    color: var(--text);
    font: 13px var(--sans);
    outline: none;
  }
  input:focus {
    border-color: var(--dim);
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--text);
    font: 12px var(--sans);
  }
  button:hover:not(:disabled) {
    border-color: var(--dim);
    background: var(--hover);
  }
  button.primary:hover:not(:disabled) {
    background: color-mix(in srgb, var(--text) 82%, var(--panel));
  }
  button:disabled {
    opacity: 0.5;
  }
  button.primary {
    justify-self: start;
    border-color: var(--text);
    background: var(--text);
    color: var(--panel);
    font-weight: 600;
  }
  a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .style {
    margin: 4px 0 14px;
  }
  .contexts {
    display: grid;
    gap: 8px;
  }
  .context {
    display: grid;
    grid-template-columns: 110px 1fr auto;
    gap: 8px;
    align-items: start;
  }
  textarea {
    box-sizing: border-box;
    min-width: 0;
    padding: 7px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--raised);
    color: var(--text);
    font: 13px var(--sans);
    resize: vertical;
    outline: none;
  }
  textarea:focus {
    border-color: var(--dim);
  }
  h3 {
    margin: 0 0 4px;
    font: 600 13px var(--sans);
  }
  .learned {
    margin: 0 0 10px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
    white-space: pre-wrap;
    color: var(--text);
  }
  .error {
    margin: 10px 0 0;
    color: var(--red);
  }
  .themes {
    display: flex;
    gap: 6px;
  }
  .looks {
    margin-bottom: 8px;
  }
  .themes button.on {
    border-color: var(--text);
  }
</style>
