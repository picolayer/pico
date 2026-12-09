<script lang="ts">
  import { onMount } from 'svelte'
  import Button from './ui/Button.svelte'
  import Field from './ui/Field.svelte'
  import Group from './ui/Group.svelte'
  import Names from './ui/Names.svelte'
  import ProjectLookPicker from './ProjectLookPicker.svelte'
  import Row from './ui/Row.svelte'
  import Select from './ui/Select.svelte'
  import Switch from './ui/Switch.svelte'
  import type { Landing } from '../api/types/Landing'
  import type { ProjectSetup } from '../api/types/ProjectSetup'
  import type { TaskId } from '../api/types/TaskId'
  import type { WorktreeInfo } from '../api/types/WorktreeInfo'
  import type { Pico } from '../pico.svelte'

  // Settings → Projects: how work in each project gets its own git worktree (a script that
  // readies it, files to copy from your checkout, or none at all), and the worktrees there are.
  let { pico, projects }: { pico: Pico; projects: string[] } = $props()

  /** Each project's setup as you're editing it; saved with its Save. */
  let drafts = $state<ProjectSetup[]>([])
  /** The one saved last, to say so. */
  let saved = $state<string | null>(null)
  $effect(() => {
    drafts = (pico.projectSetups ?? []).map((s) => ({ ...s, copy: [...s.copy] }))
  })
  let adding = $state('')

  /** How finished work lands, each with what it means. */
  const LANDINGS: { value: Landing; label: string; detail: string }[] = [
    { value: 'auto', label: 'Automatic', detail: 'A pull request on GitHub, else Merge' },
    { value: 'pr', label: 'Pull request', detail: 'The worker pushes its branch and opens one' },
    { value: 'merge', label: 'Merge', detail: 'Its card offers Merge into main' },
    { value: 'merge_push', label: 'Merge and push', detail: 'Merge into main, then push it' },
    { value: 'keep', label: 'Keep the branch', detail: 'For you to merge yourself' },
  ]

  function add(e: SubmitEvent) {
    e.preventDefault()
    const project = adding.trim()
    if (!project) return
    adding = ''
    if (drafts.some((d) => d.project.toLowerCase() === project.toLowerCase())) return
    drafts = [...drafts, { project, worktrees: true, copy: [], script: '', landing: 'auto' }]
  }

  async function save(d: ProjectSetup) {
    if (await pico.setProjectSetup($state.snapshot(d), 'mouse')) saved = d.project
  }

  /** The worktree whose removal waits for a second click (it has work not committed). */
  let confirming = $state<TaskId | null>(null)

  async function remove(w: WorktreeInfo) {
    if (w.uncommitted > 0 && confirming !== w.task_id) {
      confirming = w.task_id
      return
    }
    confirming = null
    await pico.removeWorktree(w.task_id, w.uncommitted > 0, 'mouse')
  }

  function plural(n: number, one: string, many = `${one}s`): string {
    return `${n} ${n === 1 ? one : many}`
  }

  /** How far a worktree has come, in a line. */
  function progress(w: WorktreeInfo): string {
    const parts = [w.worktree.branch]
    if (!w.exists) parts.push('made again when its work continues')
    else {
      parts.push(w.ahead > 0 ? `${plural(w.ahead, 'commit')} ahead of ${w.worktree.base}` : `nothing beyond ${w.worktree.base}`)
      if (w.uncommitted > 0) parts.push(`${plural(w.uncommitted, 'file')} not committed`)
    }
    return parts.join(' · ')
  }

  /** Every project there's a card or a look for, A to Z. */
  const named = $derived(
    [...new Set([...projects, ...(pico.projectLooks ?? []).map((l) => l.project)])].sort((a, b) => a.localeCompare(b)),
  )

  onMount(() => void pico.loadWorktrees())
</script>

<section aria-labelledby="projects-title">
  <h2 id="projects-title">Projects</h2>
  {#if pico.projectLooks !== null && named.length > 0}
    <Group title="Colour and icon" hint="How each project shows on its cards and in the inbox's groups and filters, on your iPhone too.">
      {#each named as p (p)}
        <Row label={p}>
          <ProjectLookPicker {pico} project={p} />
        </Row>
      {/each}
    </Group>
  {/if}
  {#if pico.projectSetups !== null}
    <Group
      title="Worktrees"
      hint="Work in a git repo runs in a worktree of its own, on its own branch (pico/t84-…), so it can't collide with other work or with yours; the worker may change files only there. A project's setup readies each new one before its worker starts."
    >
      {#each drafts as d (d.project)}
        <Row label={d.project} detail={d.worktrees ? 'A worktree for each piece of work' : 'Work runs in your checkout'} stacked>
          <div class="setup">
            <span class="line">
              <span class="what">Worktrees</span>
              <Switch label="Worktrees for {d.project}" checked={d.worktrees} onchange={(on) => (d.worktrees = on)} />
            </span>
            {#if d.worktrees}
              <span class="what">Copy from your checkout</span>
              <Names
                label="Files to copy for {d.project}"
                names={d.copy}
                options={['.env', '.env.local', '.envrc']}
                placeholder=".env"
                onchange={(copy) => (d.copy = copy)}
              />
              <span class="what">Setup script</span>
              <Field
                multiline
                class="script"
                bind:value={d.script}
                aria-label="Setup script for {d.project}"
                rows={3}
                spellcheck="false"
                placeholder="bun install"
              />
              <span class="said">Runs in the new worktree with $PICO_REPO (your checkout), $PICO_WORKTREE and $PICO_BRANCH set.</span>
              <span class="line">
                <span class="what">When work is done</span>
                <Select
                  label="When work is done in {d.project}"
                  options={LANDINGS}
                  value={d.landing ?? 'auto'}
                  onchange={(l) => (d.landing = l)}
                />
              </span>
              <span class="said">{LANDINGS.find((l) => l.value === (d.landing ?? 'auto'))?.detail}</span>
            {/if}
            <span class="actions">
              <Button variant="primary" onclick={() => void save(d)}>{saved === d.project ? 'Saved' : 'Save'}</Button>
              <Button variant="quiet" onclick={() => void pico.removeProjectSetup(d.project, 'mouse')}>Remove</Button>
            </span>
          </div>
        </Row>
      {/each}
      <Row stacked>
        <form class="add" onsubmit={add}>
          <Field bind:value={adding} aria-label="Project to set up" placeholder="A project" list="setup-projects" autocomplete="off" />
          <datalist id="setup-projects">
            {#each projects.filter((p) => !drafts.some((d) => d.project.toLowerCase() === p.toLowerCase())) as p (p)}<option value={p}
              ></option>{/each}
          </datalist>
          <Button type="submit">Set up a project</Button>
        </form>
      </Row>
    </Group>
  {:else}
    <p class="said">This daemon doesn't make worktrees yet; update it to set them up.</p>
  {/if}
  {#if pico.worktrees !== null}
    <Group title="On disk" hint="Worktrees of finished work go on their own once nothing in them is left to keep. One with work not committed never does.">
      {#each pico.worktrees as w (w.task_id)}
        <Row label="t{w.task_id} {w.title}" detail="{w.project} · {progress(w)}">
          <span class="actions">
            {#if w.exists}
              <Button variant="quiet" onclick={() => void pico.openInEditor(w.worktree.dir, 'mouse')}>Open</Button>
            {/if}
            <Button
              variant="quiet"
              disabled={w.status !== 'done' && w.status !== 'failed' && w.status !== 'stopped'}
              title={w.status === 'done' || w.status === 'failed' || w.status === 'stopped' ? undefined : 'Its work is still going'}
              onclick={() => void remove(w)}
            >
              {confirming === w.task_id ? `Remove, losing ${plural(w.uncommitted, 'file')}` : 'Remove'}
            </Button>
          </span>
        </Row>
      {:else}
        <Row detail="None yet: they're made as work starts." />
      {/each}
    </Group>
  {/if}
</section>

<style>
  .setup {
    display: grid;
    gap: 6px;
    width: 100%;
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .what {
    color: var(--muted);
    font-size: 12px;
  }
  .setup :global(.script) {
    font-family: var(--mono, ui-monospace, monospace);
    font-size: 12px;
  }
  .said {
    color: var(--dim);
    font-size: 12px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .add {
    display: flex;
    gap: 8px;
    width: 100%;
  }
</style>
