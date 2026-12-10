<script lang="ts">
  import { DEFAULT_ICONS, LEVEL_NAMES, PRIORITY_ICONS, type LevelCount, type PriorityIcon as PriorityIconKind } from '../priorities'
  import PriorityIcon from './PriorityIcon.svelte'
  import {
    Bot,
    Brain,
    Check,
    CodeXml,
    Copy,
    Dock,
    ExternalLink,
    FolderGit2,
    Gauge,
    Layers,
    LogOut,
    Palette,
    PanelTop,
    Plug,
    Smartphone,
  } from '@lucide/svelte'
  import { RadioGroup, Tabs } from 'bits-ui'
  import { onMount } from 'svelte'
  import { describe } from '../api/client'
  import Markdown from './Markdown.svelte'
  import PhoneLink from './PhoneLink.svelte'
  import ProjectsSettings from './ProjectsSettings.svelte'
  import Usage from './Usage.svelte'
  import WhereItWent from './WhereItWent.svelte'
  import Button from './ui/Button.svelte'
  import Field from './ui/Field.svelte'
  import Group from './ui/Group.svelte'
  import Names from './ui/Names.svelte'
  import IconArt from './ui/IconArt.svelte'
  import LookArt from './ui/LookArt.svelte'
  import Row from './ui/Row.svelte'
  import Segmented from './ui/Segmented.svelte'
  import Select from './ui/Select.svelte'
  import SlackMark from './ui/SlackMark.svelte'
  import Switch from './ui/Switch.svelte'
  import ThemeArt from './ui/ThemeArt.svelte'
  import Tiles from './ui/Tiles.svelte'
  import type { Learned } from '../api/types/Learned'
  import type { SlackGroup } from '../api/types/SlackGroup'
  import type { SlackStatus } from '../api/types/SlackStatus'
  import type { WritingStyle } from '../api/types/WritingStyle'
  import type { LifeContext } from '../api/types/LifeContext'
  import type { DaemonInfo } from '../host'
  import { ACCENTS, type Accent, editorName, type Pico } from '../pico.svelte'
  import { coloursOf, ICON_STYLE_IDS, ICON_STYLES, iconColour, swatch, type IconChoice } from '../icons/art'
  import type { HoldKind } from '../api/types/HoldKind'
  import { MOD } from '../format'

  /** How long what you send or decide waits before it counts. */
  const WAITS = [
    { value: '0', label: 'Off' },
    { value: '3', label: '3 s' },
    { value: '5', label: '5 s' },
    { value: '10', label: '10 s' },
    { value: '30', label: '30 s' },
  ] as const
  /** How much of each agent's plan is kept back for critical work. */
  const RESERVES = [
    { value: '0', label: 'None' },
    { value: '10', label: '10%' },
    { value: '20', label: '20%' },
    { value: '30', label: '30%' },
    { value: '50', label: '50%' },
  ] as const
  /** How hard a model thinks. */
  const EFFORTS = [
    { value: '', label: 'Default' },
    { value: 'low', label: 'Low' },
    { value: 'medium', label: 'Medium' },
    { value: 'high', label: 'High' },
    { value: 'xhigh', label: 'Extra high' },
    { value: 'max', label: 'Max' },
  ] as const
  /** What the lead thinks through. */
  const LEAD_HARNESSES = [
    { value: '', label: 'Automatic' },
    { value: 'claude-code', label: 'Claude Code' },
    { value: 'api', label: 'Claude API' },
  ] as const
  /** Models each harness knows by these names. */
  const CLAUDE_CODE_MODELS = ['fable', 'opus', 'sonnet', 'haiku']
  const API_MODELS = ['claude-fable-5-2', 'claude-opus-5-5', 'claude-sonnet-5-5', 'claude-haiku-5-5']
  const CODEX_MODELS = ['gpt-5-codex']
  function modelsFor(harness: string | undefined, kind?: string): string[] {
    if (harness === 'api') return API_MODELS
    if (kind === 'codex') return CODEX_MODELS
    return CLAUDE_CODE_MODELS
  }
  const blank = (s: string) => (s.trim() === '' ? undefined : s.trim())
  const HARNESS_NAMES: Record<string, string> = { 'claude-code': 'Claude Code', api: 'Claude API', offline: 'offline' }
  /** A default, and what it is now (`now`), when that's known and it's what applies. */
  const withNow = (label: string, now: string | undefined | null, applies: boolean) => (applies && now ? `${label} (${now})` : label)
  const effortName = (e: string | undefined) => EFFORTS.find((o) => o.value === e)?.label
  /** Which situations are critical. */
  const CRITICAL = [
    { value: 'P0', label: 'P0' },
    { value: 'P1', label: 'P0 and P1' },
  ] as const
  /** What waits, to take back. */
  const HOLD_KINDS: { kind: HoldKind; label: string; detail: string }[] = [
    { kind: 'slack_reply', label: 'Slack replies', detail: 'What you send on Slack, as you' },
    { kind: 'permission', label: 'Letting work use a tool', detail: 'Allow or deny' },
    { kind: 'worker_question', label: 'Questions from work', detail: 'A worker asked you to choose' },
    { kind: 'lead_question', label: 'Pico’s questions', detail: 'The lead asked you to choose' },
    { kind: 'silent_worker', label: 'Work gone quiet', detail: 'Keep waiting or stop it' },
    { kind: 'prompt', label: 'What you tell Pico', detail: 'Sent from the prompt' },
  ]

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
  /** The whole of how you write, not just its first lines. */
  let styleOpen = $state(false)
  /** More than the few lines shown. */
  const long = (text: string) => text.length > 260 || text.split('\n').length > 3
  let contexts = $state<LifeContext[]>([])
  let contextsSaved = $state(false)
  /** The contexts to pick critical ones from. */
  const contextOptions = $derived([...new Set(contexts.map((c) => c.name.trim()).filter(Boolean))])
  /** The projects to pick from: those on what's showing, and those already picked. */
  const projectOptions = $derived(
    [
      ...new Set([
        ...pico.projects,
        ...(pico.reserve?.projects ?? []),
        ...(pico.agentProjects ?? []).flatMap((a) => a.projects),
      ]),
    ].sort((a, b) => a.localeCompare(b)),
  )
  /** What Pico learned (null until it's loaded), and whether your changes are saved. */
  let rules = $state<Learned[] | null>(null)
  let rulesSaved = $state(false)
  let rulesError = $state<string | null>(null)
  let learning = $state(false)

  const SLACK_APPS = 'https://api.slack.com/apps?new_app=1'

  /** How the app runs the daemon (null while it's setting it up, or not the desktop app), the
   * daemon's version, and what the last button here did. */
  let daemon = $state<DaemonInfo | null>(null)
  let daemonVersion = $state<string | null>(null)
  let daemonSaid = $state<string | null>(null)
  async function restartDaemon() {
    daemonSaid = 'Restarting…'
    const ok = await pico.host.restartDaemon?.()
    daemonSaid = ok ? 'Restarted' : "launchd couldn't restart it"
    pico.track('daemon_restarted', { ok: ok === true, via: 'mouse' })
  }
  async function installCli() {
    try {
      daemonSaid = (await pico.host.installCli?.()) ?? null
    } catch (e) {
      daemonSaid = String(e)
    }
  }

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

  /** Which Pico this is (the daemon's version, the app's too). */
  let version = $state<string | null>(null)
  onMount(() => {
    void api.version().then(
      (v) => (version = v),
      () => {},
    )
  })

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
    if (!pico.usage) void pico.loadUsage()
    void pico.host.daemon?.().then((d) => (daemon = d ?? daemon))
    const stopDaemon = pico.host.onDaemon?.((d) => (daemon = d))
    void api.version().then(
      (v) => (daemonVersion = v),
      () => {},
    )
    void pico.loadEditors()
    void pico.loadAdversaries()
    void api.learned().then(
      (r) => (rules = r),
      (e) => (rulesError = describe(e)),
    )
    const t = setInterval(() => void refresh(), 2000)
    return () => {
      clearInterval(t)
      stopDaemon?.()
    }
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
  /** The theme, as you see it. */
  const THEME_TILES = [
    { value: 'system', label: 'System', title: 'Light or dark, as macOS is' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
  ] as const
  /** The app icon's styles, as you see them. */
  const ICON_TILES = ICON_STYLE_IDS.map((value) => ({ value, label: ICON_STYLES[value].label, title: ICON_STYLES[value].title }))
  /** What the usage beside the gear says. */
  const USAGE_SHOWS = [
    { value: 'used', label: '% used', title: 'How much of the plan is used' },
    { value: 'left', label: '% left', title: 'How much of the plan is left' },
  ] as const
  /** How Pico shows itself on the desktop. */
  const LOOK_TILES = [
    { value: 'panel', label: 'Panel', title: 'In the middle of the screen, with the hotkey' },
    { value: 'island', label: 'Island', title: 'In the notch: point at it to open' },
  ] as const
  /** Settings' tabs: related settings together. */
  const TABS = [
    { value: 'appearance', label: 'Appearance', icon: Palette },
    { value: 'connectors', label: 'Connectors', icon: Plug },
    { value: 'contexts', label: 'Contexts', icon: Layers },
    { value: 'agents', label: 'Agents', icon: Bot },
    { value: 'projects', label: 'Projects', icon: FolderGit2 },
    { value: 'learned', label: 'Learned', icon: Brain },
    { value: 'usage', label: 'Usage', icon: Gauge },
    { value: 'phone', label: 'Phone', icon: Smartphone },
    { value: 'developer', label: 'Developer', icon: CodeXml },
  ] as const
  type Tab = (typeof TABS)[number]['value']
  const TAB_KEY = 'pico.settings.tab'
  function savedTab(): Tab {
    try {
      // Slack had a tab of its own; it's under Connectors now.
      const t = localStorage.getItem(TAB_KEY)?.replace(/^slack$/, 'connectors')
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
    { value: 'both', label: 'Dock and menu bar', icon: Dock, title: 'An icon in the Dock and the menu bar' },
    { value: 'dock', label: 'Dock', icon: Dock, title: 'An icon in the Dock and the app switcher' },
    { value: 'menubar', label: 'Menu bar', icon: PanelTop, title: 'A menu bar app: no Dock icon' },
  ] as const
  /** Every time zone this Mac knows, the one chosen among them; '' follows the Mac. */
  const zones = $derived.by(() => {
    let all: string[] = []
    try {
      all = Intl.supportedValuesOf('timeZone')
    } catch {
      // An engine without the list: the Mac's, and whatever was chosen.
    }
    const chosen = pico.timeZone
    if (chosen && !all.includes(chosen)) all = [chosen, ...all]
    const mac = pico.macTimeZone ? ` (${pico.macTimeZone.replaceAll('_', ' ')})` : ''
    return [{ value: '', label: `This Mac's${mac}` }, ...all.map((z) => ({ value: z, label: z.replaceAll('_', ' ') }))]
  })
  /** How the island opens. */
  const OPENS = [
    { value: 'hover', label: 'Point at it' },
    { value: 'click', label: 'Click it' },
  ] as const
</script>

<div class="settings">
  <div class="title">
    <h1>Settings</h1>
    <!-- Which Pico this is, and whether there's a newer one (not set up yet: #40). -->
    <span class="about">
      {#if version}<span class="version">Pico {version}</span>{/if}
      <Button variant="quiet" onclick={() => pico.checkForUpdates('mouse')}>Check for Updates…</Button>
    </span>
  </div>
  {#if pico.updates}<p class="updates" role="status">{pico.updates}</p>{/if}
  <!-- Related settings together, a tab each; it opens on the one you were last on. -->
  <Tabs.Root value={tab} onValueChange={(v) => pick(v as Tab)}>
    <Tabs.List class="tabs" aria-label="Settings">
      {#each TABS as t (t.value)}
        <Tabs.Trigger value={t.value} class="tab"><t.icon size={13} />{t.label}</Tabs.Trigger>
      {/each}
    </Tabs.List>
    <Tabs.Content value="appearance">
      <section aria-labelledby="look-title">
        <h2 id="look-title">Appearance</h2>
        <Group title="Appearance">
          <Row stacked>
            <div class="pickers">
              <div class="picker">
                <span class="picker-label">Theme</span>
                <Tiles label="Theme" tiles={THEME_TILES} value={pico.theme} onchange={(t) => pico.setTheme(t, 'mouse')}>
                  {#snippet art(t)}<ThemeArt theme={t} />{/snippet}
                </Tiles>
              </div>
              {#if pico.look}
                <span class="divider" aria-hidden="true"></span>
                <div class="picker">
                  <span class="picker-label">Look</span>
                  <Tiles label="Look" tiles={LOOK_TILES} value={pico.look} onchange={(l) => pico.setLook(l, 'mouse')}>
                    {#snippet art(l)}<LookArt look={l} />{/snippet}
                  </Tiles>
                </div>
              {/if}
            </div>
          </Row>
          {#if pico.host.setDockIcon}
            {@const chosen = pico.appIcon}
            <Row stacked label="App icon" detail="The Dock's, while Pico runs">
              <Tiles label="App icon" tiles={ICON_TILES} value={chosen.style} onchange={(style) => pico.setAppIcon({ style, colour: chosen.colour }, 'mouse')}>
                {#snippet art(s)}<IconArt style={s} colour={iconColour(s, chosen.colour, pico.accent)} />{/snippet}
              </Tiles>
            </Row>
            {#if coloursOf(chosen.style).length}
              <Row label="Icon colour" detail="The accent, or a colour of its own">
                <RadioGroup.Root
                  class="accents"
                  aria-label="Icon colour"
                  orientation="horizontal"
                  loop
                  value={chosen.colour}
                  onValueChange={(v) => v && pico.setAppIcon({ style: chosen.style, colour: v as IconChoice['colour'] }, 'mouse')}
                >
                  <RadioGroup.Item value="accent" class="accent follows" aria-label="The accent" title="The accent: follows it"
                    ><span class="swatch" style:--swatch="light-dark({ACCENTS[pico.accent].light}, {ACCENTS[pico.accent].dark})"></span></RadioGroup.Item
                  >
                  <span class="divider" aria-hidden="true"></span>
                  {#each coloursOf(chosen.style) as c (c)}
                    <RadioGroup.Item value={c} class="accent" aria-label={c} title={c}><span class="swatch" style:--swatch={swatch(c)}></span></RadioGroup.Item>
                  {/each}
                </RadioGroup.Root>
              </Row>
            {/if}
          {/if}
          <Row label="Layout" detail="Inbox, Tasks, History and Chat each on their own, or Now (what needs you, and the work going on) and Threads (everything about one thing together). On this device">
            <Segmented
              label="Layout"
              options={[
                { value: 'tabs', label: 'Tabs' },
                { value: 'threads', label: 'Now and Threads' },
              ]}
              value={pico.layout}
              onchange={(l) => pico.setLayout(l, 'mouse')}
            />
          </Row>
          <Row label="Accent" detail="The caret, what you pick, and the app icon's colour (unless it has its own)">
            <RadioGroup.Root
              class="accents"
              aria-label="Accent"
              orientation="horizontal"
              loop
              value={pico.accent}
              onValueChange={(v) => v && pico.setAccent(v as Accent, 'mouse')}
            >
              {#each Object.entries(ACCENTS) as [name, shade] (name)}
                <RadioGroup.Item value={name} class="accent" aria-label={name} title={name}
                  ><span class="swatch" style:--swatch="light-dark({shade.light}, {shade.dark})"></span></RadioGroup.Item
                >
              {/each}
            </RadioGroup.Root>
          </Row>
        </Group>

        <Group title="Priorities" hint="Pico weighs everything on four levels; with fewer, the lower ones show together.">
          <Row label="Levels">
            <Segmented
              label="Priority levels"
              options={[
                { value: '2', label: '2' },
                { value: '3', label: '3' },
                { value: '4', label: '4' },
              ]}
              value={String(pico.priorities.count) as '2' | '3' | '4'}
              onchange={(v) => {
                const count = Number(v) as LevelCount
                pico.setPriorities({ count, icons: [...DEFAULT_ICONS[count]] }, 'mouse')
              }}
            />
          </Row>
          {#each LEVEL_NAMES[pico.priorities.count] as name, i (name)}
            <Row label={name}>
              <RadioGroup.Root
                class="priority-icons"
                aria-label="{name}'s icon"
                orientation="horizontal"
                loop
                value={pico.priorities.icons[i]}
                onValueChange={(v) => {
                  if (!v) return
                  const icons = [...pico.priorities.icons]
                  icons[i] = v as PriorityIconKind
                  pico.setPriorities({ ...pico.priorities, icons }, 'mouse')
                }}
              >
                {#each PRIORITY_ICONS as o (o.value)}
                  <RadioGroup.Item value={o.value} class="priority-pick" aria-label={o.label} title={o.label}
                    >{#if o.value === 'none'}<span class="none">–</span>{:else}<PriorityIcon icon={o.value} />{/if}</RadioGroup.Item
                  >
                {/each}
              </RadioGroup.Root>
            </Row>
          {/each}
        </Group>

        {#if pico.icon || pico.look === 'island' || pico.host.dictate || pico.host.trayPose}
          <Group title="On your Mac">
            {#if pico.icon}
              <!-- With the island, Pico is in the menu bar itself: the choice is the Dock too, or not. -->
              {@const icon = pico.look === 'island' && pico.icon === 'dock' ? 'both' : pico.icon}
              <Row label="Show the icon in">
                <Segmented
                  label="Show the icon in"
                  options={ICONS.filter((i) => pico.look !== 'island' || i.value !== 'dock')}
                  value={icon}
                  onchange={(i) => pico.setIcon(i, 'mouse')}
                />
              </Row>
            {/if}
            {#if pico.look === 'island'}
              <Row label="Pico in the island" detail="Beside the notch, showing what's going on: working, needs you, blocked, done">
                <Switch label="Pico in the island" checked={pico.trayPico} onchange={(on) => pico.setTrayPico(on, 'mouse')} />
              </Row>
            {:else if pico.host.trayPose && pico.icon !== 'dock'}
              <Row label="Pico in the menu bar" detail="Shows what's going on: working, needs you, blocked, done; off, a plain ring">
                <Switch label="Pico in the menu bar" checked={pico.trayPico} onchange={(on) => pico.setTrayPico(on, 'mouse')} />
              </Row>
            {/if}
            {#if pico.look === 'island'}
              <Row label="The island opens">
                <Segmented label="The island opens" options={OPENS} value={pico.islandOpens} onchange={(h) => pico.setIslandOpens(h, 'mouse')} />
              </Row>
            {/if}
            {#if pico.host.dictate}
              <Row label="Dictate with ⌥Space" detail="Listens as soon as it opens; off, it opens ready to type">
                <Switch label="Dictate with ⌥Space" checked={pico.dictateOnHotkey} onchange={(on) => pico.setDictateOnHotkey(on, 'mouse')} />
              </Row>
            {/if}
          </Group>
        {/if}

        {#if pico.host.openInEditor && pico.editors.length > 0}
          <Group title="Files" hint="A file Pico can't show, or one you'd rather edit, opens here.">
            <Row label="Open files in" for="settings-editor">
              <Select
                id="settings-editor"
                label="Open files in"
                options={pico.editors.map((app) => ({ value: app, label: editorName(app) }))}
                value={pico.editor}
                onchange={(app) => pico.setEditor(app, 'mouse')}
              />
            </Row>
          </Group>
        {/if}

        {#if pico.look && !pico.inMenuBar}
          <!-- No menu bar icon to quit from: it's here. -->
          <Group label="Quit">
            <Row label="Quit Pico" detail="There's no menu bar icon to quit from">
              <Button variant="danger" aria-label="Quit Pico" onclick={() => pico.quit('mouse')}><LogOut size={13} /> Quit</Button>
            </Row>
          </Group>
        {/if}
      </section>
    </Tabs.Content>
    <Tabs.Content value="connectors">
      <section aria-labelledby="connectors-title">
        <h2 id="connectors-title">Connectors</h2>
        <p class="lede">Where Pico hears from and acts for you. Each keeps its tokens on this Mac.</p>
        <!-- One connector each, its mark and name over its groups. -->
        <h3 class="connector"><SlackMark size={14} /> Slack</h3>
        <Group
          title="Connection"
          hint="Your DMs, @mentions and threads you're in come to Pico; it drafts replies, and sends one only when you say so."
        >
          <Row label="Status">
            <span class="status" data-testid="slack-status">
              <span class="dot" class:on={slack?.connected} class:off={slack?.configured && !slack?.connected}></span>
              {status}
            </span>
          </Row>
          {#if slack && !slack.configured}
            <Row stacked>
              <ol class="steps">
                <li>
                  Create Pico's Slack app: open Slack's apps page, choose <b>From a manifest</b>, pick your workspace, and
                  paste the manifest.
                  <span class="actions">
                    <Button onclick={copyManifest}>{#if copied}<Check size={13} /> Copied{:else}<Copy size={13} /> Copy manifest{/if}</Button>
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
                    <Field type="password" bind:value={userToken} placeholder="User OAuth Token (xoxp-…)" aria-label="User OAuth Token" autocomplete="off" />
                    <Field type="password" bind:value={appToken} placeholder="App-Level Token (xapp-…)" aria-label="App-Level Token" autocomplete="off" />
                    <Button type="submit" variant="primary" disabled={connecting || !userToken.trim() || !appToken.trim()}
                      >{connecting ? 'Checking…' : 'Connect'}</Button
                    >
                  </form>
                </li>
              </ol>
            </Row>
          {:else if slack}
            <Row
              label="Pico's Slack app"
              detail="Update it once to ask Pico from Slack, draft DMs and learn how you write: paste the manifest on your app's App Manifest page, save, and reinstall when Slack asks."
            >
              <Button onclick={copyManifest}>{#if copied}<Check size={13} /> Copied{:else}<Copy size={13} /> Copy manifest{/if}</Button>
              <a
                href="https://api.slack.com/apps"
                onclick={(e) => {
                  e.preventDefault()
                  onopen('https://api.slack.com/apps')
                }}>Your Slack apps <ExternalLink size={12} /></a
              >
            </Row>
            <Row label="Disconnect" detail="Pico stops watching Slack and forgets its tokens">
              <Button variant="danger" onclick={disconnect}>Disconnect</Button>
            </Row>
          {/if}
        </Group>

        {#if slack?.configured}
          <Group title="How you write">
            {#if style}
              <Row
                label="Learned from {style.messages} of your messages"
                detail="{new Date(style.learned_at).toLocaleDateString(undefined, { month: 'short', day: 'numeric' })} · drafts follow it"
              >
                <Button onclick={learn} disabled={learning}>{learning ? 'Learning…' : 'Learn again'}</Button>
              </Row>
              <Row stacked>
                <!-- A few lines of it; the rest when you ask. -->
                <div class="learned" class:clamped={!styleOpen && long(style.text)} data-testid="writing-style">
                  <Markdown text={style.text} {onopen} compact />
                </div>
                {#if long(style.text)}
                  <button type="button" class="more" aria-expanded={styleOpen} onclick={() => (styleOpen = !styleOpen)}
                    >{styleOpen ? 'Show less' : 'Show all'}</button
                  >
                {/if}
              </Row>
            {:else}
              <Row label="Not learned yet" detail="Pico reads your recent messages and writes drafts the way you do">
                <Button onclick={learn} disabled={learning}>{learning ? 'Learning…' : 'Learn now'}</Button>
              </Row>
            {/if}
          </Group>
        {/if}

        <Group
          title="What comes to Pico"
          hint="Ask Pico from Slack, only you see it: Ask Pico in a message's ⋯ menu (it knows the thread), in the / menu, or /pico … in a channel."
        >
          <Row stacked label="Also bring every message from these channels" for="channels">
            <form class="inline" onsubmit={saveChannels}>
              <Field id="channels" bind:value={channels} placeholder="#incidents, #alerts" autocomplete="off" />
              <Button type="submit">{channelsSaved ? 'Saved' : 'Save'}</Button>
            </form>
          </Row>
          {#if slack?.configured}
            {#if groupsError}
              <Row detail={groupsError} />
            {:else if groups && shownGroups.length === 0}
              <Row detail="You're not in any Slack groups." />
            {:else}
              {#each shownGroups as g (g.id)}
                <Row label="@{g.handle}" detail={g.name && g.name !== g.handle ? `${g.name}: its mentions come to you` : 'Its mentions come to you'}>
                  <Switch label="@{g.handle}" checked={g.followed} onchange={(on) => follow(g, on)} />
                </Row>
              {/each}
            {/if}
          {/if}
        </Group>

        {#if pico.adversaries.length > 0}
          <Group title="Treated as adversarial" hint="Everything from them goes to quarantine, never read by Pico or acted on.">
            {#each pico.adversaries as a (`${a.kind}:${a.id}`)}
              <Row label={a.name}>
                <Button aria-label="Stop treating {a.name} as adversarial" onclick={() => void pico.stopTreatingAsAdversarial(a, 'mouse')}>Stop</Button>
              </Row>
            {/each}
          </Group>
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
        {#if pico.timeZone !== null}
          <Group title="Time" hint="Pico and its workers tell and read times on this clock. Following the Mac, it changes as you travel.">
            <Row label="Time zone" for="settings-time-zone">
              <Select id="settings-time-zone" label="Time zone" options={zones} value={pico.timeZone} onchange={(z) => void pico.setTimeZone(z, 'mouse')} />
            </Row>
          </Group>
        {/if}
        {#if pico.hold}
          {@const hold = pico.hold}
          <Group
            title="Take back"
            hint="What you send or decide waits before it counts, as a line where it was (or a chip in the prompt), so you can take it back ({MOD}Z takes back the last)."
          >
            <Row label="Wait">
              <Segmented
                label="Wait before it counts"
                options={WAITS}
                value={String(hold.secs)}
                onchange={(v) => void pico.setHold({ ...hold, secs: Number(v) }, 'mouse')}
              />
            </Row>
            {#each HOLD_KINDS as k (k.kind)}
              <Row label={k.label} detail={k.detail}>
                <Switch
                  label="Wait to take back: {k.label}"
                  checked={hold.kinds.includes(k.kind)}
                  disabled={hold.secs === 0}
                  onchange={(on) =>
                    void pico.setHold({ ...hold, kinds: on ? [...hold.kinds, k.kind] : hold.kinds.filter((x) => x !== k.kind) }, 'mouse')}
                />
              </Row>
            {/each}
          </Group>
        {/if}
        <form onsubmit={saveContexts}>
          <Group
            title="Contexts"
            hint="Keep work and personal apart: say what belongs to each, and which tools and accounts it uses (“Notion through the ntn CLI”). Pico puts every ask in one and keeps to its tools."
          >
            {#each contexts as c, i (i)}
              <Row stacked>
                <div class="context">
                  <Field bind:value={c.name} aria-label="Context name" placeholder="work" autocomplete="off" />
                  <Field
                    multiline
                    bind:value={c.about}
                    aria-label="What belongs to {c.name || 'it'}"
                    rows={2}
                    placeholder="Notion through the Notion MCP; Slack; the monorepo; the amplified AWS profile"
                  />
                  <Button variant="quiet" aria-label="Remove {c.name || 'context'}" onclick={() => (contexts = contexts.filter((_, k) => k !== i))}
                    >Remove</Button
                  >
                </div>
              </Row>
            {/each}
          </Group>
          <span class="actions">
            <Button onclick={() => (contexts = [...contexts, { name: '', about: '' }])}>Add a context</Button>
            <Button type="submit" variant="primary">{contextsSaved ? 'Saved' : 'Save contexts'}</Button>
          </span>
        </form>
      </section>
    </Tabs.Content>
    <Tabs.Content value="agents">
      <section aria-labelledby="agents-title">
        <h2 id="agents-title">Agents</h2>
        {#if pico.models}
          {@const lead = pico.models.lead}
          {@const workers = pico.models.workers}
          {@const agents = pico.usage?.agents ?? []}
          {@const workerKind = agents.find((a) => a.name === workers.harness)?.kind ?? agents[0]?.kind}
          {@const now = pico.modelsInUse}
          {@const leadNow = now?.lead.harness}
          {@const ownEffort = leadNow === 'claude-code' ? "Claude Code's own" : undefined}
          <Group
            title="Models"
            hint="What the lead thinks with, and what its workers run on. Automatic is the Claude API when an API key is set, else your Claude Code login. Left on the default, each goes by pico.toml, else the harness's own; in brackets, what that is now. More effort is slower and uses more."
          >
            <Row label="Lead" detail="Plans, decides and talks to you">
              <span class="model-choice">
                <Select
                  label="The lead's harness"
                  options={LEAD_HARNESSES.map((o) =>
                    o.value === '' ? { ...o, label: withNow(o.label, leadNow && HARNESS_NAMES[leadNow], !lead.harness) } : o,
                  )}
                  value={lead.harness ?? ''}
                  onchange={(h) => void pico.setModels('lead', { ...lead, harness: blank(h) }, 'mouse')}
                />
                <Field
                  aria-label="The lead's model"
                  placeholder={withNow('Default model', now?.lead.model, true)}
                  list="lead-models"
                  value={lead.model ?? ''}
                  onchange={(e: Event & { currentTarget: HTMLInputElement }) => void pico.setModels('lead', { ...lead, model: blank(e.currentTarget.value) }, 'text')}
                />
                <datalist id="lead-models">
                  {#each modelsFor(lead.harness ?? 'claude-code') as m (m)}<option value={m}></option>{/each}
                </datalist>
                <Select
                  label="The lead's effort"
                  options={EFFORTS.map((o) =>
                    o.value === '' ? { ...o, label: withNow(o.label, effortName(now?.lead.effort) ?? ownEffort, !lead.effort) } : o,
                  )}
                  value={lead.effort ?? ''}
                  onchange={(v) => void pico.setModels('lead', { ...lead, effort: v === '' ? undefined : v }, 'mouse')}
                />
              </span>
            </Row>
            <Row label="Workers" detail="Do the work: new work goes to this agent">
              <span class="model-choice">
                <Select
                  label="The workers' agent"
                  options={[
                    { value: '', label: withNow('Default agent', now?.workers.harness, !workers.harness) },
                    ...agents.map((a) => ({ value: a.name, label: a.name })),
                  ]}
                  value={workers.harness ?? ''}
                  onchange={(h) => void pico.setModels('workers', { ...workers, harness: blank(h) }, 'mouse')}
                />
                <Field
                  aria-label="The workers' model"
                  placeholder={withNow('Default model', now ? (now.workers.model ?? "the agent's own") : undefined, true)}
                  list="worker-models"
                  value={workers.model ?? ''}
                  onchange={(e: Event & { currentTarget: HTMLInputElement }) => void pico.setModels('workers', { ...workers, model: blank(e.currentTarget.value) }, 'text')}
                />
                <datalist id="worker-models">
                  {#each modelsFor(undefined, workerKind) as m (m)}<option value={m}></option>{/each}
                </datalist>
                <Select
                  label="The workers' effort"
                  options={EFFORTS.map((o) =>
                    o.value === '' ? { ...o, label: withNow(o.label, now ? (effortName(now.workers.effort) ?? "the agent's own") : undefined, !workers.effort) } : o,
                  )}
                  value={workers.effort ?? ''}
                  onchange={(v) => void pico.setModels('workers', { ...workers, effort: v === '' ? undefined : v }, 'mouse')}
                />
              </span>
            </Row>
          </Group>
        {/if}
        {#if pico.autoResume !== null}
          <Group title="When usage runs out" hint="Work on an agent that's out of usage waits instead of failing.">
            <Row
              label="Resume on its own"
              detail="When usage is back, what waited carries on by itself, most important first. Off, it waits for you to resume it, from its card."
            >
              <Switch label="Resume on its own" checked={pico.autoResume} onchange={(on) => void pico.setAutoResume(on, 'mouse')} />
            </Row>
          </Group>
        {:else}
          <p class="said">This daemon always resumes work when usage is back; update it to choose.</p>
        {/if}
        {#if pico.reserve}
          {@const r = pico.reserve}
          <Group
            title="Reserved usage"
            hint="Keep the last of each agent's plan for critical work. Once an agent is down to it, other work goes to an agent with more, or waits until its window resets."
          >
            <Row label="Keep back" detail="Of each window, 5-hour and weekly">
              <Segmented
                label="Usage kept back"
                options={RESERVES}
                value={String(r.percent)}
                onchange={(v) => void pico.setReserve({ ...r, percent: Number(v) }, 'mouse')}
              />
            </Row>
            {#if r.percent > 0}
              <Row label="Critical situations" detail="Work on situations this urgent may use the reserve">
                <Segmented
                  label="Critical situations"
                  options={CRITICAL}
                  value={r.priority === 'P0' ? 'P0' : 'P1'}
                  onchange={(v) => void pico.setReserve({ ...r, priority: v }, 'mouse')}
                />
              </Row>
              <Row label="Critical projects" detail="Any work in these may use it" stacked>
                <Names
                  label="Critical projects"
                  names={r.projects}
                  options={projectOptions}
                  placeholder="monorepo"
                  onchange={(projects) => void pico.setReserve({ ...r, projects }, 'mouse')}
                />
              </Row>
              <Row label="Critical contexts" detail="Any work in these may use it" stacked>
                <Names
                  label="Critical contexts"
                  names={r.contexts}
                  options={contextOptions}
                  placeholder="work"
                  onchange={(contexts) => void pico.setReserve({ ...r, contexts }, 'mouse')}
                />
              </Row>
            {/if}
          </Group>
        {/if}
        {#if pico.agentProjects && pico.usage && pico.usage.agents.length > 0}
          {@const kept = pico.agentProjects}
          <Group title="Projects" hint="Keep an agent to some projects: it takes no other work, and Pico gives that to another agent. With none, it takes any.">
            {#each pico.usage.agents as a (a.name)}
              <Row label={a.name} stacked>
                <Names
                  label="Projects for {a.name}"
                  names={kept.find((k) => k.agent === a.name)?.projects ?? []}
                  options={projectOptions}
                  placeholder="Any project"
                  onchange={(projects) => void pico.setAgentProjects(a.name, projects, 'mouse')}
                />
              </Row>
            {/each}
          </Group>
        {/if}
      </section>
    </Tabs.Content>
    <Tabs.Content value="projects">
      <ProjectsSettings {pico} projects={projectOptions} />
    </Tabs.Content>
    <Tabs.Content value="developer">
      <section aria-labelledby="developer-title">
        <h2 id="developer-title">Developer</h2>
        <Group title="Developer" hint="For working on Pico itself. Off, Pico logs what it needs and what went wrong.">
          <Row
            label="Developer mode"
            detail="Ids on cards, decisions, tasks, requests and history (c95, d12, t58), so a screenshot says which one it is; and the detailed logs: each lead step's whole context, the panel's own events, every change made through the API."
          >
            <Switch label="Developer mode" checked={pico.developer === true} onchange={(on) => void pico.setDeveloper(on, 'mouse')} />
          </Row>
        </Group>
        {#if pico.developer}
          <Group
            title="Feedback on cards"
            hint="What you said about cards with Feedback (on an open card), kept with the card as it was. Go over it with an agent (GET /v1/feedback), then mark what's dealt with."
          >
            {#each pico.feedback as f (f.id)}
              <Row
                label={f.said}
                detail="{f.about} · {f.title} · {new Date(f.at).toLocaleDateString()}{f.addressed_at ? ` · dealt with${f.addressed ? `: ${f.addressed}` : ''}` : ''}"
              >
                {#if f.addressed_at}
                  <Button onclick={() => void pico.addressFeedback(f.id, null, 'mouse')}>Open Again</Button>
                {:else}
                  <Button onclick={() => void pico.addressFeedback(f.id, '', 'mouse')}>Dealt With</Button>
                {/if}
              </Row>
            {:else}
              <Row label="Nothing yet" detail="Open a card and choose Feedback to say what's off about it; the card stays up." />
            {/each}
          </Group>
        {/if}
        {#if pico.host.daemon}
          <Group
            title="Daemon"
            hint="Pico's daemon watches Slack and runs the work. Installed, the app runs its own in the background (a login item: System Settings → General → Login Items): it starts at login, keeps going when you quit Pico, and restarts with each update."
          >
            <Row label="Status" detail={daemon?.status ?? 'Setting it up…'}>
              <span class="status" data-testid="daemon-status">
                <span class="dot" class:on={daemonVersion !== null} class:off={daemonVersion === null}></span>
                {daemonVersion ? `Running ${daemonVersion}` : 'Not reachable'}
              </span>
            </Row>
            {#if daemon?.needs_approval}
              <Row label="Allow it" detail="macOS asks before Pico runs in the background">
                <Button variant="primary" onclick={() => pico.host.openLoginItems?.()}>Open Login Items</Button>
              </Row>
            {/if}
            {#if daemon?.managed}
              <Row label="Restart" detail="Stops it and starts it again; work in progress carries on">
                <Button onclick={() => void restartDaemon()}>Restart</Button>
              </Row>
            {/if}
            <Row label="Logs" detail={daemon?.logs ?? 'logs/ in Pico\'s folder'}>
              <Button onclick={() => pico.host.showDaemonLogs?.()}>Show Logs</Button>
            </Row>
            {#if daemon?.program}
              <Row label="Command line" detail="pico in your terminal: the app's own, linked in ~/.local/bin">
                <Button onclick={() => void installCli()}>Install pico Command</Button>
              </Row>
            {/if}
            {#if daemonSaid}
              <Row stacked><span class="said" role="status">{daemonSaid}</span></Row>
            {/if}
          </Group>
        {/if}
      </section>
    </Tabs.Content>
    <Tabs.Content value="usage">
      <section aria-labelledby="usage-title">
        <h2 id="usage-title">Usage</h2>
        <Group title="Beside the gear">
          <Row label="Show" detail="How much of the plan is used, or how much is left; it turns red when little is left either way">
            <Segmented label="Usage shows" options={USAGE_SHOWS} value={pico.usageShows} onchange={(s) => pico.setUsageShows(s, 'mouse')} />
          </Row>
        </Group>
        <Usage {api} />
        <WhereItWent {api} />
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
          <form onsubmit={saveRules}>
            {#each [false, true] as team (team)}
              <Group title={team ? 'Your team' : 'You'}>
                {#each rules as r, i (i)}
                  {#if r.team === team}
                    <Row stacked>
                      <div class="rule">
                        <Field
                          multiline
                          bind:value={r.rule}
                          aria-label={team ? 'A rule of your team' : 'A rule of yours'}
                          rows={2}
                          placeholder={team ? 'PR posts in #pull-request-platform name their issue as GH-n' : 'Several things one search finds: a card each'}
                        />
                        <Button variant="quiet" aria-label="Delete “{r.rule}”" onclick={() => (rules = (rules ?? []).filter((_, k) => k !== i))}
                          >Delete</Button
                        >
                        {#if r.from}<span class="from">{r.from}</span>{/if}
                      </div>
                    </Row>
                  {/if}
                {/each}
                {#if !rules.some((r) => r.team === team)}<Row detail="Nothing yet." />{/if}
              </Group>
            {/each}
            <span class="actions">
              <Button onclick={() => addRule(false)}>Add a rule for you</Button>
              <Button onclick={() => addRule(true)}>Add a team rule</Button>
              <Button type="submit" variant="primary">{rulesSaved ? 'Saved' : 'Save rules'}</Button>
            </span>
          </form>
        {/if}
        {#if rulesError}<p class="error" role="alert">{rulesError}</p>{/if}
      </section>
    </Tabs.Content>
  </Tabs.Root>
</div>

<style>
  .said {
    color: var(--dim);
    font-size: 12px;
  }
  .settings {
    padding: 4px 16px 6px;
    color: var(--text);
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin: 2px 0 10px;
  }
  h1 {
    margin: 0;
    font: 600 15px var(--sans);
  }
  .about {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .version {
    color: var(--dim);
    font-size: 12px;
  }
  .updates {
    margin: -4px 2px 12px;
    color: var(--muted);
    font-size: 12px;
  }
  .settings :global(.tabs) {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    margin-bottom: 16px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border);
  }
  .settings :global(.tab) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: var(--dim);
    font: 12.5px var(--sans);
  }
  .settings :global(.tab:hover) {
    color: var(--muted);
  }
  .settings :global(.tab[data-state='active']) {
    background: var(--hover);
    color: var(--text);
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
  .connector {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 4px 2px 12px;
    color: var(--text);
    font: 600 14px var(--sans);
  }
  .lede {
    margin: 0 2px 14px;
    color: var(--muted);
    line-height: 1.45;
  }
  .pickers {
    display: flex;
    flex-wrap: wrap;
    gap: 20px;
  }
  .picker {
    display: grid;
    gap: 10px;
  }
  .picker-label {
    color: var(--muted);
    font-size: 12px;
  }
  .divider {
    width: 1px;
    align-self: stretch;
    background: var(--border);
  }
  .settings :global(.accents) {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .settings :global(.accent) {
    display: inline-flex;
    padding: 3px;
    border: 0;
    border-radius: 50%;
    background: none;
    outline: 2px solid transparent;
  }
  .settings :global(.accent[data-state='checked']) {
    outline-color: var(--text);
    outline-offset: -1px;
  }
  .settings :global(.accent:focus-visible) {
    outline-color: var(--dim);
  }
  .swatch {
    display: block;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--swatch);
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--muted);
    font-size: 12.5px;
  }
  .dot {
    flex: none;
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
    margin: 0;
    padding-left: 20px;
    color: var(--muted);
    line-height: 1.45;
  }
  .steps b {
    color: var(--text);
    font-weight: 500;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
  }
  form > .actions {
    margin: -6px 2px 0;
  }
  .connect {
    display: grid;
    gap: 8px;
    margin-top: 8px;
  }
  .connect :global(.btn) {
    justify-self: start;
  }
  .inline {
    display: flex;
    gap: 8px;
    width: 100%;
  }
  a {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
  }
  .learned {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.5;
  }
  /* The first few lines, fading out; Show all for the rest. */
  .learned.clamped {
    max-height: 4.6em;
    overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 55%, transparent);
  }
  .more {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: 12px var(--sans);
  }
  .more:hover {
    text-decoration: underline;
  }
  .context {
    display: grid;
    grid-template-columns: 110px 1fr auto;
    gap: 8px;
    align-items: start;
    width: 100%;
  }
  .rule {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 8px;
    align-items: start;
    width: 100%;
  }
  .rule .from {
    grid-column: 1;
    color: var(--dim);
    font: 11px var(--sans);
  }
  .error {
    margin: 10px 2px 0;
    color: var(--red);
  }
  .model-choice {
    display: grid;
    grid-template-columns: auto minmax(110px, 1fr) auto;
    gap: 6px;
    align-items: center;
  }
  .settings :global(.priority-icons) {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 2px;
  }
  .settings :global(.priority-pick) {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--muted);
  }
  .settings :global(.priority-pick:hover) {
    background: var(--hover);
  }
  .settings :global(.priority-pick[data-state='checked']) {
    border-color: var(--accent);
  }
  .settings :global(.priority-pick .none) {
    color: var(--dim);
  }
</style>
