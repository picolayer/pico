// How you look at the inbox, as Linear's inbox offers it: Show unread only; filters, added from an
// "Add filter…" menu (⇧⌘F) of fields, each a list of checkboxes, and shown as chips (a click on
// one changes it, × takes it off, + adds another); display options (ordering, grouping, unread
// first, ⌘G); and Find in inbox (⌘F). Every popup gives the keyboard back to the prompt as it
// closes.

import { type ReactNode, type RefObject } from 'react'
import { type CardLook, iconOf } from '../../shared/cards'
import { ListFilter, Plus, Search, Shapes, SlidersHorizontal, X } from 'lucide-react'
import type { Messages } from '../../shared/i18n'
import {
  type Grouping,
  LENS,
  LEVELS,
  type Lens,
  type Level,
  type Ordering,
  type RowType,
  TYPES,
} from '../../shared/panel'
import { Segments } from '@/components/segments'
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuEmpty,
  DropdownMenuFilter,
  DropdownMenuInput,
  DropdownMenuList,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { Switch } from '@/components/ui/switch'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip'
import { useT } from '../i18n'
import { PriorityIcon, TypeIcon, UnreadIcon } from './icons'
import { Prompt } from './Prompt'

/** The popup open over the inbox, if one is: the filters, the display options, a card's snooze
 * menu, Custom snooze, or (developer mode) a card's feedback. */
export type Popup = 'filter' | 'display' | 'snooze' | 'custom' | 'feedback' | 'person' | null

type SetLens = (lens: Partial<Lens>) => void

/** A field the inbox can be filtered by: what it's called, and its values. */
interface Field<V extends string> {
  /** Its own name, the same in every language. */
  id: 'types' | 'priorities'
  name: string
  /** How a chip names several: "2 priorities". */
  several: (n: number) => string
  icon: ReactNode
  values: V[]
  label: (v: V) => string
  iconOf: (v: V) => ReactNode
}

/** The Type field, its icons as cards show them. */
const typeField = (t: Messages, cards: CardLook): Field<RowType> => ({
  id: 'types',
  name: t.lens.fields.types.name,
  several: t.lens.fields.types.several,
  icon: <Shapes size={14} />,
  values: TYPES,
  label: (type) => t.types[type],
  iconOf: (type) =>
    type === 'request' ? <span className="dot kept" /> : <TypeIcon icon={iconOf(cards, type)} size={14} />,
})

const priorityField = (t: Messages): Field<Level> => ({
  id: 'priorities',
  name: t.lens.fields.levels.name,
  several: t.lens.fields.levels.several,
  icon: <PriorityIcon level="p1" />,
  values: LEVELS,
  label: (l) => t.levels[l],
  iconOf: (l) => <PriorityIcon level={l} />,
})

/** A field's values as checkboxes: ticking one adds it to what's shown. */
function Checks<V extends string>(props: { field: Field<V>; on: V[]; set: (on: V[]) => void }) {
  const { field, on } = props
  return field.values.map((v) => (
    <DropdownMenuCheckboxItem
      key={v}
      checked={on.includes(v)}
      data-testid={`check-${v}`}
      onCheckedChange={(checked) => props.set(field.values.filter((x) => (x === v ? checked : on.includes(x))))}
    >
      <span className="menu-icon">{field.iconOf(v)}</span>
      {field.label(v)}
    </DropdownMenuCheckboxItem>
  ))
}

/** A field in the "Add filter…" menu: its values in a submenu of their own, with its own filter. */
function FieldMenu<V extends string>(props: { field: Field<V>; on: V[]; set: (on: V[]) => void }) {
  const t = useT()
  return (
    <DropdownMenuFilter>
      <DropdownMenuSub>
        <DropdownMenuSubTrigger data-testid={`field-${props.field.id}`}>
          <span className="menu-icon">{props.field.icon}</span>
          {props.field.name}
        </DropdownMenuSubTrigger>
        <DropdownMenuSubContent className="w-48">
          <div className="menu-search">
            <DropdownMenuInput placeholder={t.lens.filterField} aria-label={t.lens.filterValues(props.field.name)} />
          </div>
          <DropdownMenuEmpty>{t.lens.nothingMatches}</DropdownMenuEmpty>
          <DropdownMenuList>
            <Checks {...props} />
          </DropdownMenuList>
        </DropdownMenuSubContent>
      </DropdownMenuSub>
    </DropdownMenuFilter>
  )
}

/** The buttons over the inbox: Show unread only, Filter, Display options. */
export function LensButtons(props: {
  lens: Lens
  set: SetLens
  popup: Popup
  onPopup: (p: Popup) => void
  /** Where the keyboard goes back to as a popup closes. */
  prompt: RefObject<HTMLInputElement | null>
  cards: CardLook
}) {
  const { lens, set } = props
  const t = useT()
  const opened = (p: Exclude<Popup, null>) => (open: boolean) => props.onPopup(open ? p : null)
  return (
    <div className="lens-buttons">
      <Tooltip>
        <TooltipTrigger
          render={
            <button
              type="button"
              className="icon"
              data-testid="unread-only"
              aria-pressed={lens.unreadOnly}
              aria-label={t.lens.showUnreadOnly}
              onClick={() => set({ unreadOnly: !lens.unreadOnly })}
            />
          }
        >
          <UnreadIcon />
        </TooltipTrigger>
        <TooltipContent side="bottom">{lens.unreadOnly ? t.lens.showAll : t.lens.showUnreadOnly}</TooltipContent>
      </Tooltip>
      <DropdownMenuFilter>
        <DropdownMenu open={props.popup === 'filter'} onOpenChange={opened('filter')}>
          <DropdownMenuTrigger
            render={
              <button
                type="button"
                className="icon"
                data-testid="filter"
                aria-label={t.lens.filter}
                title={t.lens.filter}
              />
            }
          >
            <ListFilter size={16} />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-52" finalFocus={props.prompt}>
            <div className="menu-search">
              <DropdownMenuInput placeholder={t.lens.addFilterField} aria-label={t.lens.addFilter} />
              <kbd>⇧⌘F</kbd>
            </div>
            <DropdownMenuEmpty>{t.lens.noSuchFilter}</DropdownMenuEmpty>
            <DropdownMenuList>
              <FieldMenu field={typeField(t, props.cards)} on={lens.types} set={(types) => set({ types })} />
              <FieldMenu field={priorityField(t)} on={lens.levels} set={(levels) => set({ levels })} />
            </DropdownMenuList>
          </DropdownMenuContent>
        </DropdownMenu>
      </DropdownMenuFilter>
      <Popover open={props.popup === 'display'} onOpenChange={opened('display')}>
        <PopoverTrigger
          render={
            <button
              type="button"
              className="icon"
              data-testid="display"
              aria-label={t.lens.displayOptions}
              title={t.withKeys(t.lens.displayOptions, '⌘G')}
            />
          }
        >
          <SlidersHorizontal size={16} />
        </PopoverTrigger>
        <PopoverContent
          align="end"
          className="display-options w-80"
          finalFocus={props.prompt}
          aria-label={t.lens.displayOptions}
        >
          {/* Not labels: a click on the name would pick the first segment. */}
          <div className="option">
            <span id="ordering-label">{t.lens.ordering}</span>
            <Segments<Ordering>
              id="ordering"
              labelledBy="ordering-label"
              values={['priority', 'newest', 'oldest']}
              labels={t.lens.orderings}
              value={lens.ordering}
              onChange={(ordering) => set({ ordering })}
            />
          </div>
          <div className="option">
            <span id="grouping-label">{t.lens.grouping}</span>
            <Segments<Grouping>
              id="grouping"
              labelledBy="grouping-label"
              values={['none', 'priority', 'type']}
              labels={t.lens.groupings}
              value={lens.grouping}
              onChange={(grouping) => set({ grouping })}
            />
          </div>
          <hr />
          <label>
            <span>{t.lens.unreadFirst}</span>
            <Switch
              data-testid="unread-first"
              checked={lens.unreadFirst}
              onCheckedChange={(unreadFirst) => set({ unreadFirst })}
            />
          </label>
          <label>
            <span>{t.lens.showSnoozed}</span>
            <Switch
              data-testid="show-snoozed"
              checked={lens.showSnoozed}
              onCheckedChange={(showSnoozed) => set({ showSnoozed })}
            />
          </label>
        </PopoverContent>
      </Popover>
    </div>
  )
}

/** One filter as a chip: what's filtered, how, by what (a click changes it), and × to take it off. */
function Chip<V extends string>(props: {
  field: Field<V>
  on: V[]
  set: (on: V[]) => void
  prompt: RefObject<HTMLInputElement | null>
}) {
  const { field, on } = props
  const t = useT()
  return (
    <div className="chip" data-testid={`chip-${field.id}`}>
      <span>{field.name}</span>
      <span className="verb">{on.length === 1 ? t.lens.is : t.lens.isAnyOf}</span>
      <DropdownMenu>
        <DropdownMenuTrigger render={<button type="button" data-testid={`chip-${field.id}-value`} />}>
          {on.slice(0, 3).map((v) => (
            <span key={v} className="menu-icon">
              {field.iconOf(v)}
            </span>
          ))}
          {on.length === 1 ? field.label(on[0]) : field.several(on.length)}
        </DropdownMenuTrigger>
        <DropdownMenuContent className="w-48" finalFocus={props.prompt}>
          <Checks {...props} />
        </DropdownMenuContent>
      </DropdownMenu>
      <button
        type="button"
        className="clear"
        aria-label={t.lens.noFilter(field.name)}
        data-testid={`chip-${field.id}-clear`}
        onClick={() => props.set([])}
      >
        <X size={12} />
      </button>
    </div>
  )
}

/** The filters on, as chips, and + to add another: nothing while none is. */
export function FilterChips(props: {
  lens: Lens
  set: SetLens
  onAdd: () => void
  prompt: RefObject<HTMLInputElement | null>
  cards: CardLook
}) {
  const { lens, set } = props
  const t = useT()
  if (lens.types.length === 0 && lens.levels.length === 0) return null
  return (
    <div className="chips" data-testid="filters">
      {lens.types.length > 0 && (
        <Chip field={typeField(t, props.cards)} on={lens.types} set={(types) => set({ types })} prompt={props.prompt} />
      )}
      {lens.levels.length > 0 && (
        <Chip field={priorityField(t)} on={lens.levels} set={(levels) => set({ levels })} prompt={props.prompt} />
      )}
      <button type="button" className="icon add" aria-label={t.lens.addFilter} onClick={props.onAdd}>
        <Plus size={14} />
      </button>
    </div>
  )
}

/** Find in inbox: every word typed narrows what's shown. Esc clears it, then closes it. */
export function FindBar(props: {
  value: string
  onChange: (v: string) => void
  onClose: () => void
  field: RefObject<HTMLInputElement | null>
}) {
  const t = useT()
  return (
    <div className="find" data-testid="find-bar">
      <Search size={14} />
      <Prompt
        ref={props.field}
        className="find-field"
        data-testid="find"
        aria-label={t.lens.find}
        placeholder={t.lens.findField}
        value={props.value}
        onChange={(e) => props.onChange(e.target.value)}
      />
      <button type="button" className="icon" aria-label={t.lens.closeFind} onClick={props.onClose}>
        <X size={14} />
      </button>
    </div>
  )
}

/** Where the lens is kept on this Mac (what you were finding isn't). */
const LENS_KEY = 'pico.inbox.lens'

/** The lens as you left it, with anything it doesn't know dropped. */
export function storedLens(): Lens {
  try {
    const kept = JSON.parse(localStorage.getItem(LENS_KEY) ?? '{}') as Partial<Record<keyof Lens, unknown>>
    const oneOf = <T extends string>(v: unknown, values: readonly T[], fallback: T): T =>
      values.find((x) => x === v) ?? fallback
    const some = <T extends string>(v: unknown, values: readonly T[]): T[] =>
      Array.isArray(v) ? values.filter((x) => v.includes(x)) : []
    return {
      find: '',
      unreadOnly: kept.unreadOnly === true,
      types: some(kept.types, TYPES),
      levels: some(kept.levels, LEVELS),
      ordering: oneOf(kept.ordering, ['priority', 'newest', 'oldest'] as const, LENS.ordering),
      grouping: oneOf(kept.grouping, ['none', 'priority', 'type'] as const, LENS.grouping),
      unreadFirst: kept.unreadFirst === true,
      showSnoozed: kept.showSnoozed === true,
    }
  } catch {
    return LENS
  }
}

/** Keep the lens as it is now (not what you were finding). */
export function storeLens(lens: Lens): void {
  try {
    localStorage.setItem(LENS_KEY, JSON.stringify({ ...lens, find: undefined }))
  } catch {
    // Not kept: it's as you left it until the window closes.
  }
}
