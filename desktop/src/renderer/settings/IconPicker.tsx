// The icon picker: a button showing the icon and its name, opening a grid of every icon a card can
// have below it, with a search field on top. Base UI's combobox in its grid layout: arrows move
// across and down, Return picks, and typing narrows the grid by name.

import { Combobox } from '@base-ui/react/combobox'
import { ChevronDownIcon, SearchIcon } from 'lucide-react'
import { CARD_ICONS, type CardIcon } from '../../shared/cards'
import { selectPopupClass, selectTriggerClass } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { TypeIcon } from '../inbox/icons'

const COLUMNS = 8

/** "scroll-text" is "Scroll text". */
export function iconName(icon: CardIcon): string {
  const words = icon.replace(/-/g, ' ')
  return words.charAt(0).toUpperCase() + words.slice(1)
}

export function IconPicker(props: {
  id: string
  /** What names it to a screen reader: its label's element. */
  labelledBy: string
  value: CardIcon
  onChange: (icon: CardIcon) => void
}) {
  return (
    <Combobox.Root
      grid
      items={CARD_ICONS}
      value={props.value}
      onValueChange={(v: CardIcon | null) => v && props.onChange(v)}
      itemToStringLabel={iconName}
      autoHighlight
    >
      <Combobox.Trigger
        data-testid={props.id}
        aria-labelledby={props.labelledBy}
        data-size="default"
        className={cn(selectTriggerClass, 'w-[180px]')}
      >
        <span className="flex flex-1 items-center gap-2 truncate text-left">
          <Combobox.Value>
            {(v: CardIcon) => (
              <>
                <TypeIcon icon={v} />
                {iconName(v)}
              </>
            )}
          </Combobox.Value>
        </span>
        <ChevronDownIcon className="pointer-events-none size-3.5 text-muted-foreground" />
      </Combobox.Trigger>
      <Combobox.Portal>
        <Combobox.Positioner side="bottom" sideOffset={4} align="end" className="isolate z-50">
          <Combobox.Popup
            aria-label="Icons"
            className={cn(selectPopupClass, 'flex w-auto flex-col overflow-hidden p-0')}
          >
            <div className="relative flex-none border-b border-border">
              <SearchIcon className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
              <Combobox.Input
                data-testid={`${props.id}-search`}
                placeholder="Search icons"
                className="h-8 w-full bg-transparent pr-3 pl-8 text-xs outline-none placeholder:text-muted-foreground"
              />
            </div>
            <Combobox.Empty className="px-3 py-2 text-xs text-muted-foreground empty:p-0">
              No icons match.
            </Combobox.Empty>
            <Combobox.List className="overflow-y-auto overscroll-contain p-1 [scrollbar-width:none] empty:p-0">
              <Grid />
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  )
}

/** The icons the search leaves, a row of eight at a time. */
function Grid() {
  const icons = Combobox.useFilteredItems<CardIcon>()
  const rows: CardIcon[][] = []
  for (let i = 0; i < icons.length; i += COLUMNS) rows.push(icons.slice(i, i + COLUMNS))
  return rows.map((row) => (
    <Combobox.Row key={row[0]} className="grid grid-cols-8">
      {row.map((icon) => (
        <Combobox.Item
          key={icon}
          value={icon}
          aria-label={iconName(icon)}
          title={iconName(icon)}
          data-testid={`icon-${icon}`}
          className="flex size-8 cursor-default items-center justify-center rounded-md text-muted-foreground outline-none select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground data-selected:text-primary"
        >
          <TypeIcon icon={icon} size={16} />
        </Combobox.Item>
      ))}
    </Combobox.Row>
  ))
}
