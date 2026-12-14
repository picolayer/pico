// The icon picker: a button showing the icon and its name, opening a grid of every icon a card can
// have below it, with a search field on top. Base UI's combobox in its grid layout: arrows move
// across and down, Return picks, and typing narrows the grid by name (in Pico's language, or by
// its English one).

import { Combobox } from '@base-ui/react/combobox'
import { ComboboxEmpty, ComboboxSearch, ComboboxTrigger } from '@/components/ui/combobox'
import { CARD_ICONS, type CardIcon } from '../../shared/cards'
import { type Messages, messages } from '../../shared/i18n'
import { selectPopupClass } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { useT } from '../i18n'
import { TypeIcon } from '../inbox/icons'

const COLUMNS = 8

/** Whether `icon` is called something with every word of `query` in it, in `t`'s language or in
 * English. */
function named(t: Messages, icon: CardIcon, query: string): boolean {
  const names = `${t.icons[icon]} ${messages('en').icons[icon]}`.toLocaleLowerCase()
  return query
    .toLocaleLowerCase()
    .split(/\s+/)
    .every((w) => names.includes(w))
}

export function IconPicker(props: {
  id: string
  /** What names it to a screen reader: its label's element. */
  labelledBy: string
  value: CardIcon
  onChange: (icon: CardIcon) => void
}) {
  const t = useT()
  return (
    <Combobox.Root
      grid
      items={CARD_ICONS}
      value={props.value}
      onValueChange={(v: CardIcon | null) => v && props.onChange(v)}
      itemToStringLabel={(icon: CardIcon) => t.icons[icon]}
      filter={(icon: CardIcon, query: string) => named(t, icon, query)}
      autoHighlight
    >
      <ComboboxTrigger data-testid={props.id} aria-labelledby={props.labelledBy} className="w-45">
        <span className="flex flex-1 items-center gap-2 truncate text-start">
          <Combobox.Value>
            {(v: CardIcon) => (
              <>
                <TypeIcon icon={v} />
                {t.icons[v]}
              </>
            )}
          </Combobox.Value>
        </span>
      </ComboboxTrigger>
      <Combobox.Portal>
        <Combobox.Positioner side="bottom" sideOffset={4} align="end" className="isolate z-50">
          <Combobox.Popup
            aria-label={t.designer.icons}
            className={cn(selectPopupClass, 'flex w-auto flex-col overflow-hidden p-0')}
          >
            <ComboboxSearch
              data-testid={`${props.id}-search`}
              placeholder={t.designer.searchIcons}
              aria-label={t.designer.searchIcons}
            />
            <ComboboxEmpty>{t.designer.noIcons}</ComboboxEmpty>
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
  const t = useT()
  const icons = Combobox.useFilteredItems<CardIcon>()
  const rows: CardIcon[][] = []
  for (let i = 0; i < icons.length; i += COLUMNS) rows.push(icons.slice(i, i + COLUMNS))
  return rows.map((row) => (
    <Combobox.Row key={row[0]} className="grid grid-cols-8">
      {row.map((icon) => (
        <Combobox.Item
          key={icon}
          value={icon}
          aria-label={t.icons[icon]}
          title={t.icons[icon]}
          data-testid={`icon-${icon}`}
          className="flex size-8 cursor-default items-center justify-center rounded-md text-muted-foreground outline-none select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground data-selected:text-primary"
        >
          <TypeIcon icon={icon} size={16} />
        </Combobox.Item>
      ))}
    </Combobox.Row>
  ))
}
