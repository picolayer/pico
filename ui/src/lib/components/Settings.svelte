<script lang="ts">
  import {
    AppWindow,
    Check,
    Copy,
    Dock,
    ExternalLink,
    LogOut,
    Monitor,
    Moon,
    PanelTop,
    Sun,
    TabletSmartphone,
  } from '@lucide/svelte'
  import { Tabs } from 'bits-ui'
  import { onMount } from 'svelte'
  import { describe } from '../api/client'
  import PhoneLink from './PhoneLink.svelte'
  import Usage from './Usage.svelte'
  import type { Learned } from '../api/types/Learned'
  import type { SlackGroup } from '../api/types/SlackGroup'
  import type { SlackStatus } from '../api/types/SlackStatus'
  import type { WritingStyle } from '../api/types/WritingStyle'
  import type { LifeContext } from '../api/types/LifeContext'
  import { ACCENTS, type Accent, editorName, type Pico, THEMES } from '../pico.svelte'

  // Settings: a tab in the panel (the gear, ⌘, or the menu bar's Settings…). Slack, step by
  // step; how Pico looks.
  let { pico, onopen }: { pico: Pico; onopen: (url: string) => void } = $props()
  const api = $derived(pico.api)

  let slack = $state<SlackStatus | null>(null)
  let userToken = $state('')
  let appToken = $state('')
  let connecting = $state(false)
  let error = $state<string | null>(null)
  let copied = $state(false)
  let channels = $state('')
  let channelsSaved = $state(false)
  /** Slack's user groups, once asked (Slack connected); or why they can't be listed. */
  let groups = $state<SlackGroup[] | null>(null)
  let groupsError = $state<string | null>(null)
  /** Yours, and any you follow that you've since left. */
  const shownGroups = $derived((groups ?? []).filter((g) => g.mine || g.followed))
  let style = $state<WritingStyle | null>(null)
  let contexts = $state<LifeContext[]>([])
  let contextsSaved = $state(false)
  /** What Pico learned (null until it's loaded), and whether your changes are saved. */
  let rules = $state<Learned[] | null>(null)
  let rulesSaved = $state(false)
  let rulesError = $state<string | null>(null)
  let learning = $state(false)

  const SLACK_APPS = 'https://api.slack.com/apps?new_app=1'

  async function refresh() {
    try {
      const s = await api.slack()
      if (slack === null || slack.channels.join(',') !== s.channels.join(',')) channels = s.channels.join(', ')
      slack = s
      if (s.configured && groups === null && groupsError === null) void loadGroups()
    } catch (e) {
      error = `Can't reach pico: ${describe(e)}`
    }
  }

  async function loadGroups() {
    try {
      groups = await api.slackGroups()
    } catch (e) {
      groupsError = describe(e)
    }
  }

  /** Follow `group`'s mentions, or stop: saved at once. */
  async function follow(group: SlackGroup, on: boolean) {
    const ids = (groups ?? []).filter((g) => (g.id === group.id ? on : g.followed)).map((g) => g.id)
    try {
      groups = await api.followSlackGroups(ids)
    } catch (e) {
      error = describe(e)
    }
  }

  // Connecting takes a moment after the tokens are in: keep looking while Settings is open.
  onMount(() => void pico.loadLook())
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
    void pico.loadSettings()
    void pico.loadEditors()
    void pico.loadAdversaries()
    void api.learned().then(
      (r) => (rules = r),
      (e) => (rulesError = describe(e)),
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

  function addRule(team: boolean) {
    rules = [...(rules ?? []), { id: 0, rule: '', team, learned_at: new Date().toISOString() }]
  }

  async function saveRules(e: SubmitEvent) {
    e.preventDefault()
    rulesError = null
    try {
      rules = await api.setLearned(rules ?? [])
      rulesSaved = true
      setTimeout(() => (rulesSaved = false), 2000)
    } catch (err) {
      rulesError = `Couldn't save: ${describe(err)}`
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
  /** How Pico shows itself on the desktop. */
  const LOOKS = [
    { look: 'panel', label: 'Panel', icon: AppWindow, about: 'in the middle of the screen, with the hotkey' },
    { look: 'island', label: 'Island', icon: TabletSmartphone, about: 'in the notch: point at it to open' },
  ] as const
  /** Settings' tabs: related settings together. */
  const TABS = [
    { value: 'appearance', label: 'Appearance' },
    { value: 'slack', label: 'Slack' },
    { value: 'contexts', label: 'Contexts' },
    { value: 'learned', label: 'Learned' },
    { value: 'usage', label: 'Usage' },
    { value: 'phone', label: 'Phone' },
    { value: 'developer', label: 'Developer' },
  ] as const
  type Tab = (typeof TABS)[number]['value']
  const TAB_KEY = 'pico.settings.tab'
  function savedTab(): Tab {
    try {
      const t = localStorage.getItem(TAB_KEY)
      return TABS.some((x) => x.value === t) ? (t as Tab) : 'appearance'
    } catch {
      return 'appearance'
    }
  }
  let tab = $state<Tab>(savedTab())
  function pick(t: Tab) {
    tab = t
    try {
      localStorage.setItem(TAB_KEY, t)
    } catch {
      // No storage: it opens on Appearance next time.
    }
  }

  /** Where Pico's icon shows. */
  const ICONS = [
    { icon: 'both', label: 'Dock and menu bar', glyph: Dock, about: 'an icon in the Dock and the menu bar' },
    { icon: 'dock', label: 'Dock only', glyph: Dock, about: 'an icon in the Dock and the app switcher' },
    { icon: 'menubar', label: 'Menu bar only', glyph: PanelTop, about: 'a menu bar app: no Dock icon' },
  ] as const
</script>

<div class="settings">
  <h1>Settings</h1>
  <!-- Related settings together, a tab each; it opens on the one you were last on. -->
  <Tabs.Root value={tab} onValueChange={(v) => pick(v as Tab)}>
    <Tabs.List class="tabs" aria-label="Settings">
      {#each TABS as t (t.value)}
        <Tabs.Trigger value={t.value} class="tab">{t.label}</Tabs.Trigger>
      {/each}
    </Tabs.List>
    <Tabs.Content value="appearance">
      <section aria-labelledby="look-title">
        <h2 id="look-title">Appearance</h2>
        {#if pico.look}
          <div class="themes looks" role="radiogroup" aria-label="Look">
            {#each LOOKS as l (l.look)}
              <button
                type="button"
                role="radio"
                aria-checked={pico.look === l.look}
                class:on={pico.look === l.look}
                title={l.about}
                onclick={() => pico.setLook(l.look, 'mouse')}><l.icon size={13} /> {l.label}</button
              >
            {/each}
          </div>
        {/if}
        {#if pico.icon}
          <!-- With the island, Pico is in the menu bar itself: the choice is the Dock too, or not. -->
          {@const icon = pico.look === 'island' && pico.icon === 'dock' ? 'both' : pico.icon}
          <div class="themes looks" role="radiogroup" aria-label="App icon">
            {#each ICONS.filter((i) => pico.look !== 'island' || i.icon !== 'dock') as i (i.icon)}
              <button
                type="button"
                role="radio"
                aria-checked={icon === i.icon}
                class:on={icon === i.icon}
                title={i.about}
                onclick={() => pico.setIcon(i.icon, 'mouse')}><i.glyph size={13} /> {i.label}</button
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
              aria-checked={pico.theme === t}
              class:on={pico.theme === t}
              onclick={() => pico.setTheme(t, 'mouse')}
              ><Icon size={13} /> {t}</button
            >
          {/each}
        </div>
        <div class="themes accents" role="radiogroup" aria-label="Accent">
          {#each Object.entries(ACCENTS) as [name, shade] (name)}
            <button
              type="button"
              role="radio"
              class="accent"
              aria-checked={pico.accent === name}
              aria-label={name}
              title={name}
              class:on={pico.accent === name}
              onclick={() => pico.setAccent(name as Accent, 'mouse')}
              ><span class="swatch" style:--swatch="light-dark({shade.light}, {shade.dark})"></span></button
            >
          {/each}
        </div>
        {#if pico.host.desktop || pico.host.dictate || pico.look === 'island'}
          <h3 class="sub">Opening</h3>
          {#if pico.host.desktop}
            <label class="check">
              <input
                type="checkbox"
                checked={pico.focusOnOpen}
                onchange={(e) => pico.setFocusOnOpen(e.currentTarget.checked, 'mouse')}
              />
              <span>
                <span class="name">Focus prompt when opening</span>
                <span class="hint">However Pico opens (⌥Space, the menu bar, pointing at the island), you can type at once.</span>
              </span>
            </label>
          {/if}
          {#if pico.look === 'island'}
            <div class="themes looks" role="radiogroup" aria-label="The island opens">
              {#each [['hover', 'When you point at it'], ['click', 'When you click it']] as const as [how, label] (how)}
                <button
                  type="button"
                  role="radio"
                  aria-checked={pico.islandOpens === how}
                  class:on={pico.islandOpens === how}
                  onclick={() => pico.setIslandOpens(how, 'mouse')}>{label}</button
                >
              {/each}
            </div>
          {/if}
          {#if pico.host.dictate}
            <div class="themes looks" role="radiogroup" aria-label="⌥Space">
              {#each [[false, '⌥Space: type'], [true, '⌥Space: dictate']] as const as [on, label] (label)}
                <button
                  type="button"
                  role="radio"
                  aria-checked={pico.dictateOnHotkey === on}
                  class:on={pico.dictateOnHotkey === on}
                  title={on ? 'Start listening as soon as ⌥Space opens it' : 'Open ready to type'}
                  onclick={() => pico.setDictateOnHotkey(on, 'mouse')}>{label}</button
                >
              {/each}
            </div>
          {/if}
        {/if}
        {#if pico.host.openInEditor && pico.editors.length > 0}
          <h3 class="sub">Files</h3>
          <div class="themes looks" role="radiogroup" aria-label="Open files in">
            {#each pico.editors as app (app)}
              <button
                type="button"
                role="radio"
                aria-checked={pico.editor === app}
                class:on={pico.editor === app}
                onclick={() => pico.setEditor(app, 'mouse')}>{editorName(app)}</button
              >
            {/each}
          </div>
        {/if}
        {#if pico.look && !pico.inMenuBar}
          <!-- No menu bar icon to quit from: it's here. -->
          <p class="quit">
            <button type="button" class="quit-button" onclick={() => pico.quit('mouse')}
              ><LogOut size={13} /> Quit Pico</button
            >
          </p>
        {/if}
      </section>
    </Tabs.Content>
    <Tabs.Content value="slack">
      <section aria-labelledby="slack-title">
        <h2 id="slack-title">Slack</h2>
        <p class="lede">
          Your DMs, @mentions and threads you're in come to Pico; it drafts replies, and sends one only when you say
          so.
        </p>
        <p class="hint">
          Ask Pico from Slack, only you see it: <b>Ask Pico</b> in a message's ⋯ menu (it knows the thread), in the
          <code>/</code> menu, or <code>/pico …</code> in a channel. Slack links open in the Slack app when it's installed,
          else in your browser.
        </p>
        <p class="status" data-testid="slack-status">
          <span class="dot" class:on={slack?.connected} class:off={slack?.configured && !slack?.connected}></span>
          {status}
        </p>

        {#if slack && !slack.configured}
          <ol class="steps">
            <li>
              Create Pico's Slack app: open Slack's apps page, choose <b>From a manifest</b>, pick your workspace, and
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
            To ask Pico from Slack privately ("Ask Pico" on any message, or <code>/pico</code> in a channel), draft DMs
            to anyone, and learn how you write, update the app once: copy the manifest, paste it on your app's App Manifest
            page in Slack, save, and reinstall when Slack asks.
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
              <p class="hint">Pico reads your recent messages and writes drafts the way you do.</p>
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
        {#if slack?.configured}
          <fieldset class="groups">
            <legend>And mentions of these groups you're in, as mentions of you</legend>
            {#if groupsError}
              <p class="hint">{groupsError}</p>
            {:else if groups && shownGroups.length === 0}
              <p class="hint">You're not in any Slack groups.</p>
            {:else}
              {#each shownGroups as g (g.id)}
                <label class="group">
                  <input type="checkbox" checked={g.followed} onchange={(e) => follow(g, e.currentTarget.checked)} />
                  <span>@{g.handle}</span>{#if g.name && g.name !== g.handle}<span class="dim">{g.name}</span>{/if}
                </label>
              {/each}
            {/if}
          </fieldset>
        {/if}
        {#if pico.adversaries.length > 0}
          <div class="adversaries">
            <h3 class="sub">Treated as adversarial</h3>
            <p class="hint">Everything from them goes to quarantine, never read by Pico or acted on.</p>
            <ul>
              {#each pico.adversaries as a (`${a.kind}:${a.id}`)}
                <li>
                  <span>{a.name}</span>
                  <button type="button" aria-label="Stop treating {a.name} as adversarial" onclick={() => void pico.stopTreatingAsAdversarial(a, 'mouse')}
                    >Stop</button
                  >
                </li>
              {/each}
            </ul>
          </div>
        {/if}
        {#if error}<p class="error" role="alert">{error}</p>{/if}
      </section>
    </Tabs.Content>
    <Tabs.Content value="phone">
      <PhoneLink {api} />
    </Tabs.Content>
    <Tabs.Content value="contexts">
      <section aria-labelledby="contexts-title">
        <h2 id="contexts-title">Contexts</h2>
        <p class="lede">
          Keep work and personal apart: say what belongs to each, and which tools and accounts it uses ("Notion
          through the ntn CLI"). Pico puts every ask in one and keeps to its tools.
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
    </Tabs.Content>
    <Tabs.Content value="developer">
      <section aria-labelledby="developer-title">
        <h2 id="developer-title">Developer</h2>
        <p class="lede">For working on Pico itself.</p>
        <label class="developer">
          <input
            type="checkbox"
            checked={pico.developer === true}
            onchange={(e) => void pico.setDeveloper(e.currentTarget.checked, 'mouse')}
          />
          <span>
            <span class="name">Developer mode</span>
            <span class="hint"
              >Ids on cards, decisions, tasks, requests and history (c95, d12, t58), so a screenshot says which one it is;
              and the detailed logs: each lead step's whole context, the panel's own events, every change made through the
              API. Off, Pico logs what it needs and what went wrong.</span
            >
          </span>
        </label>
      </section>
    </Tabs.Content>
    <Tabs.Content value="usage">
      <section aria-labelledby="usage-title">
        <h2 id="usage-title">Usage</h2>
        <Usage {api} />
      </section>
    </Tabs.Content>
    <Tabs.Content value="learned">
      <section aria-labelledby="learned-title">
        <h2 id="learned-title">Learned</h2>
        <p class="lede">
          How you want things, and how your team works. Pico learns these when you tell it or correct it (or put a
          card away saying why), and follows them, and so do its workers. Change, delete or add your own.
        </p>
        {#if rules}
          <form class="rules" onsubmit={saveRules}>
            {#each [false, true] as team (team)}
              <h3 class="sub">{team ? 'Your team' : 'You'}</h3>
              {#each rules as r, i (i)}
                {#if r.team === team}
                  <div class="rule">
                    <textarea
                      bind:value={r.rule}
                      aria-label={team ? 'A rule of your team' : 'A rule of yours'}
                      rows="2"
                      placeholder={team ? 'PR posts in #pull-request-platform name their issue as GH-n' : 'Several things one search finds: a card each'}
                    ></textarea>
                    <button type="button" aria-label="Delete “{r.rule}”" onclick={() => (rules = (rules ?? []).filter((_, k) => k !== i))}
                      >Delete</button
                    >
                    {#if r.from}<span class="from">{r.from}</span>{/if}
                  </div>
                {/if}
              {/each}
              {#if !rules.some((r) => r.team === team)}<p class="hint">Nothing yet.</p>{/if}
            {/each}
            <span class="row">
              <button type="button" onclick={() => addRule(false)}>Add a rule for you</button>
              <button type="button" onclick={() => addRule(true)}>Add a team rule</button>
              <button type="submit" class="primary">{rulesSaved ? 'Saved' : 'Save rules'}</button>
            </span>
          </form>
        {/if}
        {#if rulesError}<p class="error" role="alert">{rulesError}</p>{/if}
      </section>
    </Tabs.Content>
  </Tabs.Root>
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
  .settings :global(.tabs) {
    display: flex;
    gap: 2px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border);
  }
  .settings :global(.tab) {
    padding: 3px 9px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--dim);
    font: 12px var(--sans);
  }
  .settings :global(.tab:hover) {
    color: var(--muted);
  }
  .settings :global(.tab[data-state='active']) {
    background: var(--hover);
    color: var(--text);
  }
  section {
    padding: 12px 0;
  }
  section + section {
    border-top: 1px solid var(--border);
  }
  /* The tab names the section; its heading stays for screen readers. */
  section > h2:first-child {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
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
  .groups {
    display: grid;
    gap: 4px;
    margin: 10px 0 0;
    padding: 0;
    border: 0;
  }
  .groups legend {
    margin-bottom: 4px;
    padding: 0;
    color: var(--muted);
  }
  .group {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .group input {
    margin: 0;
    accent-color: var(--accent);
  }
  .group .dim {
    color: var(--dim);
  }
  input:not([type='checkbox']) {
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
  .contexts,
  .rules {
    display: grid;
    gap: 8px;
  }
  .rule {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 2px 8px;
    align-items: start;
  }
  .rule .from {
    grid-column: 1;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .rules .hint {
    margin: 0;
  }
  .adversaries ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 4px;
  }
  .adversaries li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .developer,
  .check {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .developer input,
  .check input {
    margin: 3px 0 0;
    accent-color: var(--accent);
  }
  .developer > span,
  .check > span {
    display: grid;
    gap: 2px;
  }
  .developer .name,
  .check .name {
    color: var(--text);
    font-weight: 500;
  }
  .developer .hint,
  .check .hint {
    margin: 0;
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
  }  h3.sub {
    margin: 14px 0 8px;
    color: var(--muted);
    font: 500 12px var(--sans);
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
  .quit {
    margin: 14px 0 0;
  }
  .quit-button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .themes button.on {
    border-color: var(--text);
  }
  .accents {
    margin-top: 8px;
  }
  .accent {
    display: inline-flex;
    padding: 5px;
  }
  .swatch {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--swatch);
  }
</style>
