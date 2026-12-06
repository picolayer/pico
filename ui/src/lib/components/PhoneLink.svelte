<script lang="ts">
  import { AlarmClock, Bell, BellOff, Check, Copy, QrCode, Smartphone } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { type Api, describe } from '../api/client'
  import type { Alerts } from '../api/types/Alerts'
  import type { Devices } from '../api/types/Devices'
  import type { LinkOffer } from '../api/types/LinkOffer'
  import { ago } from '../format'

  // Settings → Phone: link an iPhone by scanning a code. The phone reaches this Mac over
  // Tailscale with a token of its own; unlinking it ends that at once.
  let { api }: { api: Api } = $props()

  let devices = $state<Devices | null>(null)
  let offer = $state<LinkOffer | null>(null)
  let expired = $state(false)
  let linking = $state(false)
  let linked = $state<string | null>(null)
  let copied = $state(false)
  let error = $state<string | null>(null)
  let now = $state(Date.now())
  /** What the last test notification did, by phone. */
  let tested = $state<{ id: string; sent: boolean; text: string } | null>(null)
  let testing = $state<string | null>(null)

  async function refresh() {
    try {
      const d = await api.devices()
      // A phone that wasn't there before scanned the code: say so, and put the code away.
      if (offer && devices) {
        const known = new Set(devices.devices.map((p) => p.id))
        const fresh = d.devices.find((p) => !known.has(p.id))
        if (fresh) {
          linked = fresh.name
          offer = null
        }
      }
      devices = d
    } catch (e) {
      error = `Can't reach pico: ${describe(e)}`
    }
  }

  onMount(() => {
    void refresh()
    const tick = setInterval(() => {
      now = Date.now()
      if (offer && Date.parse(offer.expires_at) <= now) {
        offer = null
        expired = true
      }
    }, 1000)
    // While a code is out the phone shows up within a moment of scanning it.
    const look = setInterval(() => void refresh(), 2000)
    return () => {
      clearInterval(tick)
      clearInterval(look)
    }
  })

  async function link() {
    linking = true
    error = null
    linked = null
    expired = false
    try {
      offer = await api.linkPhone()
    } catch (e) {
      error = describe(e)
      void refresh()
    } finally {
      linking = false
    }
  }

  async function unlink(id: string) {
    error = null
    try {
      devices = await api.unlinkPhone(id)
      void refresh()
    } catch (e) {
      error = `Couldn't unlink it: ${describe(e)}`
    }
  }

  async function test(id: string, name: string) {
    testing = id
    tested = null
    try {
      const r = await api.testPush(id)
      tested = r.sent
        ? { id, sent: true, text: `Sent: it should be on ${name} now.` }
        : { id, sent: false, text: `Not sent: ${r.problem ?? 'no reason given'}` }
    } catch (e) {
      tested = { id, sent: false, text: `Couldn't send it: ${describe(e)}` }
    } finally {
      testing = null
    }
  }

  async function copy(url: string) {
    try {
      await navigator.clipboard.writeText(url)
      copied = true
      setTimeout(() => (copied = false), 2000)
    } catch (e) {
      error = `Couldn't copy the link: ${describe(e)}`
    }
  }

  function left(iso: string): string {
    const s = Math.max(0, Math.round((Date.parse(iso) - now) / 1000))
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
  }

  const tailnet = $derived(devices?.tailnet ?? null)
  /** Phones whose notifications have no key here to be signed with. */
  /** What rings on a phone (an alarm, through silent mode and Focus), as it said. */
  function rings(a: Alerts): string {
    return a.ring.length ? `Rings for ${a.ring.join(', ')}` : "Doesn't ring"
  }

  function ringsHow(a: Alerts): string {
    const alarms = a.alarms ? 'as an alarm' : 'as a notification (alarms not allowed on the phone)'
    const critical = a.critical ? 'critical alerts on: sounds even on silent' : 'critical alerts off'
    return a.ring.length ? `Until stopped, ${alarms}; ${critical}. Changed in pico's Settings on the phone.` : "Turned off in pico's Settings on the phone"
  }

  const keyless = $derived(devices?.devices.filter((p) => p.push && !devices!.push_keys.includes(p.push)) ?? [])
</script>

<section aria-labelledby="phone-title">
  <h2 id="phone-title">Phone</h2>
  <p class="lede">
    Cards, decisions and your tasks on your iPhone, wherever you are: it reaches this Mac over Tailscale, so both need
    Tailscale on, signed in to the same account. What needs you is notified there when you're away from this Mac (urgent
    things always).
  </p>
  <p class="status" data-testid="tailnet-status">
    <span class="dot" class:on={tailnet?.address} class:off={tailnet && !tailnet.address}></span>
    {#if !tailnet}
      Checking Tailscale…
    {:else if tailnet.address}
      Tailscale is on: phones reach this Mac at {tailnet.name ?? tailnet.address}
    {:else}
      {tailnet.problem ?? 'Tailscale isn’t connected on this Mac'}
    {/if}
  </p>

  {#if offer}
    <div class="offer" data-testid="link-offer">
      <img class="qr" src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(offer.qr)}`} alt="Code to scan with your iPhone" />
      <div class="how">
        <p>Scan it in pico on your iPhone, or with the Camera app.</p>
        <p class="hint">For one phone; good for {left(offer.expires_at)} more.</p>
        <span class="row">
          <button type="button" onclick={() => copy(offer!.url)}
            >{#if copied}<Check size={13} /> Copied{:else}<Copy size={13} /> Copy link{/if}</button
          >
          <button type="button" onclick={() => (offer = null)}>Cancel</button>
        </span>
      </div>
    </div>
  {:else}
    {#if linked}
      <p class="done" role="status"><Check size={14} /> {linked} is linked.</p>
    {:else if expired}
      <p class="hint">The code expired before a phone scanned it.</p>
    {/if}
    <button type="button" class="primary" onclick={link} disabled={linking || !tailnet?.address}
      ><QrCode size={13} /> {linking ? 'Making a code…' : devices?.devices.length ? 'Link another iPhone' : 'Link an iPhone'}</button
    >
    {#if !devices?.devices.length}
      <ol class="steps">
        <li>On the iPhone, install Tailscale and sign in with the same account as this Mac.</li>
        <li>Open pico on it, tap <b>Scan code</b>, and point it at the code that shows here.</li>
      </ol>
    {/if}
  {/if}

  {#if devices?.devices.length}
    <h3 class="sub">Linked</h3>
    <ul class="phones">
      {#each devices.devices as p (p.id)}
        <li>
          <Smartphone size={14} />
          <span class="name">{p.name}</span>
          <span class="seen">{p.last_seen ? `seen ${ago(p.last_seen, now) === 'now' ? 'just now' : `${ago(p.last_seen, now)} ago`}` : 'not seen yet'}</span>
          <span class="notes" data-testid="notifications-{p.id}" title={p.push ? `Through Apple's ${p.push} push service` : 'Turned on in pico on the phone'}
            >{#if p.push}<Bell size={12} /> Notifications on{:else}<BellOff size={12} /> Notifications off{/if}</span
          >
          {#if p.push && p.alerts}
            <span class="notes" data-testid="alerts-{p.id}" title={ringsHow(p.alerts)}><AlarmClock size={12} /> {rings(p.alerts)}</span>
          {/if}
          {#if p.push}
            <button type="button" onclick={() => test(p.id, p.name)} disabled={testing === p.id} aria-label="Send {p.name} a test notification"
              >{testing === p.id ? 'Sending…' : 'Send a test'}</button
            >
          {/if}
          <button type="button" onclick={() => unlink(p.id)} aria-label="Unlink {p.name}">Unlink</button>
        </li>
        {#if tested?.id === p.id}
          <li class="tested" class:sent={tested.sent} role="status">{tested.text}</li>
        {/if}
      {/each}
    </ul>
    {#if keyless.length}
      <p class="hint key" data-testid="push-key">
        Notifications need a push key on this Mac: <code>pico push key AuthKey_….p8 --team …</code>{#if keyless.some((p) => p.push === 'sandbox')}
          (with <code>--sandbox</code> for the app built from Xcode){/if}.
      </p>
    {/if}
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</section>

<style>
  section {
    padding: 12px 0;
  }
  /* The tab names the section; its heading stays for screen readers. */
  h2 {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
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
  .offer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 16px;
  }
  .qr {
    width: 176px;
    height: 176px;
    border-radius: 10px;
    /* The code stays dark on light in either theme: cameras read it that way. */
    background: #fff;
  }
  .how {
    flex: 1;
    min-width: 180px;
  }
  .how p {
    margin: 0 0 6px;
  }
  .done {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 10px;
  }
  .steps {
    display: grid;
    gap: 8px;
    margin: 12px 0 0;
    padding-left: 20px;
    color: var(--muted);
  }
  .steps b {
    color: var(--text);
    font-weight: 500;
  }
  h3.sub {
    margin: 16px 0 8px;
    color: var(--muted);
    font: 500 12px var(--sans);
  }
  .phones {
    display: grid;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .phones li {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--muted);
  }
  .name {
    color: var(--text);
  }
  .seen {
    flex: 1;
    color: var(--dim);
    font-size: 12px;
  }
  .notes {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--dim);
    font-size: 12px;
    white-space: nowrap;
  }
  .phones li.tested {
    padding-left: 22px;
    color: var(--red);
    font-size: 12px;
  }
  .phones li.tested.sent {
    color: var(--muted);
  }
  .key {
    margin-top: 10px;
  }
  code {
    font: 11.5px var(--mono);
    color: var(--text);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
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
  button:disabled {
    opacity: 0.5;
  }
  button.primary {
    border-color: var(--text);
    background: var(--text);
    color: var(--panel);
    font-weight: 600;
  }
  button.primary:hover:not(:disabled) {
    background: color-mix(in srgb, var(--text) 82%, var(--panel));
  }
  .error {
    margin: 10px 0 0;
    color: var(--red);
  }
</style>
