// How you look at the inbox, as Linear's inbox offers it: Show unread only; filters, added from an
// "Add filter…" menu (⇧⌘F) of fields, each a list of checkboxes, and shown as chips (a click on
// one changes it, × takes it off, + adds another); display options (ordering, grouping, unread
// first, ⌘G); and Find in inbox (⌘F). Every popup gives the keyboard back to the prompt as it
// closes.

import { type ReactNode, type RefObject } from 'react'
import { type CardLook, iconOf } from '../../shared/cards'
import { ListFilter, Plus, Search, Shapes, SlidersHorizontal, X } from 'lucide-react'
import {
  type Grouping,
  LEVELS,
  LEVEL_NAMES,
  type Lens,
  type Level,
  type Ordering,
  type RowType,
  TYPES,
  TYPE_NAMES,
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
import { PriorityIcon, TypeIcon, UnreadIcon } from './icons'
import { Prompt } from './Prompt'

/** The popup open over the inbox, if one is. */
export type Popup = 'filter' | 'display' | null

type SetLens = (lens: Partial<Lens>) => void

/** A field the inbox can be filtered by: what it's called, and its values. */
interface Field<V extends string> {
  name: string
  /** How a chip names several: "2 priorities". */
  plural: string
  icon: ReactNode
  values: V[]
  label: (v: V) => string
  iconOf: (v: V) => ReactNode
}

/** The Type field, its icons as cards show them. */
const typeField = (cards: CardLook): Field<RowType> => ({
  name: 'Type',
  plural: 'types',
  icon: <Shapes size={14} />,
  values: TYPES,
  label: (t) => TYPE_NAMES[t],
  iconOf: (t) => (t === 'request' ? <span className="dot kept" /> : <TypeIcon icon={iconOf(cards, t)} size={14} />),
})

const PRIORITY: Field<Level> = {
  name: 'Priority',
  plural: 'priorities',
  icon: <PriorityIcon level="p1" />,
  values: LEVELS,
  label: (l) => LEVEL_NAMES[l],
  iconOf: (l) => <PriorityIcon level={l} />,
}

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
  return (
    <DropdownMenuFilter>
      <DropdownMenuSub>
        <DropdownMenuSubTrigger data-testid={`field-${props.field.plural}`}>
          <span className="menu-icon">{props.field.icon}</span>
          {props.field.name}
        </DropdownMenuSubTrigger>
        <DropdownMenuSubContent className="w-48">
          <div className="menu-search">
            <DropdownMenuInput placeholder="Filter…" aria-label={`Filter ${props.field.plural}`} />
          </div>
          <DropdownMenuEmpty>Nothing matches</DropdownMenuEmpty>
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
              aria-label="Show unread only"
              onClick={() => set({ unreadOnly: !lens.unreadOnly })}
            />
          }
        >
          <UnreadIcon />
        </TooltipTrigger>
        <TooltipContent side="bottom">{lens.unreadOnly ? 'Show all' : 'Show unread only'}</TooltipContent>
      </Tooltip>
      <DropdownMenuFilter>
        <DropdownMenu open={props.popup === 'filter'} onOpenChange={opened('filter')}>
          <DropdownMenuTrigger
            render={<button type="button" className="icon" data-testid="filter" aria-label="Filter" title="Filter" />}
          >
            <ListFilter size={16} />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-52" finalFocus={props.prompt}>
            <div className="menu-search">
              <DropdownMenuInput placeholder="Add filter…" aria-label="Add filter" />
              <kbd>⇧⌘F</kbd>
            </div>
            <DropdownMenuEmpty>No such filter</DropdownMenuEmpty>
            <DropdownMenuList>
              <FieldMenu field={typeField(props.cards)} on={lens.types} set={(types) => set({ types })} />
              <FieldMenu field={PRIORITY} on={lens.levels} set={(levels) => set({ levels })} />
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
              aria-label="Display options"
              title="Display options (⌘G)"
            />
          }
        >
          <SlidersHorizontal size={16} />
        </PopoverTrigger>
        <PopoverContent
          align="end"
          className="display-options w-80"
          finalFocus={props.prompt}
          aria-label="Display options"
        >
          <label>
            <span>Ordering</span>
            <Segments<Ordering>
              id="ordering"
              values={['priority', 'newest', 'oldest']}
              labels={{ priority: 'Priority', newest: 'Newest', oldest: 'Oldest' }}
              value={lens.ordering}
              onChange={(ordering) => set({ ordering })}
            />
          </label>
          <label>
            <span>Grouping</span>
            <Segments<Grouping>
              id="grouping"
              values={['none', 'priority', 'type']}
              labels={{ none: 'None', priority: 'Priority', type: 'Type' }}
              value={lens.grouping}
              onChange={(grouping) => set({ grouping })}
            />
          </label>
          <hr />
          <label>
            <span>Show unread first</span>
            <Switch
              data-testid="unread-first"
              checked={lens.unreadFirst}
              onCheckedChange={(unreadFirst) => set({ unreadFirst })}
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
  return (
    <div className="chip" data-testid={`chip-${field.plural}`}>
      <span>{field.name}</span>
      <span className="verb">{on.length === 1 ? 'is' : 'is any of'}</span>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<button type="button" className="value" data-testid={`chip-${field.plural}-value`} />}
        >
          {on.slice(0, 3).map((v) => (
            <span key={v} className="menu-icon">
              {field.iconOf(v)}
            </span>
          ))}
          {on.length === 1 ? field.label(on[0]) : `${on.length} ${field.plural}`}
        </DropdownMenuTrigger>
        <DropdownMenuContent className="w-48" finalFocus={props.prompt}>
          <Checks {...props} />
        </DropdownMenuContent>
      </DropdownMenu>
      <button
        type="button"
        className="clear"
        aria-label={`No ${field.name.toLowerCase()} filter`}
        data-testid={`chip-${field.plural}-clear`}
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
  if (lens.types.length === 0 && lens.levels.length === 0) return null
  return (
    <div className="chips" data-testid="filters">
      {lens.types.length > 0 && (
        <Chip field={typeField(props.cards)} on={lens.types} set={(types) => set({ types })} prompt={props.prompt} />
      )}
      {lens.levels.length > 0 && (
        <Chip field={PRIORITY} on={lens.levels} set={(levels) => set({ levels })} prompt={props.prompt} />
      )}
      <button type="button" className="icon add" aria-label="Add filter" onClick={props.onAdd}>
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
  return (
    <div className="find" data-testid="find-bar">
      <Search size={14} />
      <Prompt
        ref={props.field}
        className="find-field"
        data-testid="find"
        aria-label="Find in inbox"
        placeholder="Find in inbox…"
        value={props.value}
        onChange={(e) => props.onChange(e.target.value)}
      />
      <button type="button" className="icon" aria-label="Close find" onClick={props.onClose}>
        <X size={14} />
      </button>
    </div>
  )
}
