// The font picker: a button showing the font, opening a list below it with a search field on top.
// Each font's name is drawn in that font. Base UI's combobox, dressed like the other pickers: it
// scrolls the chosen font into view as it opens, and highlights the first match as you type.

import { Combobox } from '@base-ui/react/combobox'
import { CheckIcon, ChevronDownIcon, SearchIcon } from 'lucide-react'
import { selectItemClass, selectPopupClass, selectTriggerClass } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { SYSTEM_FONT } from '../../shared/config'

function label(font: string): string {
  return font === SYSTEM_FONT ? 'System' : font
}

function face(font: string): string {
  return font === SYSTEM_FONT ? 'system-ui' : `"${font}", system-ui`
}

export function FontPicker(props: {
  value: string
  fonts: string[]
  onChange: (font: string) => void
  className?: string
}) {
  return (
    <Combobox.Root
      items={props.fonts}
      value={props.value}
      onValueChange={(v: string | null) => v && props.onChange(v)}
      itemToStringLabel={label}
      autoHighlight
    >
      <Combobox.Trigger data-testid="font" data-size="default" className={cn(selectTriggerClass, props.className)}>
        <span className="flex-1 truncate text-left">
          <Combobox.Value>{(v: string) => label(v)}</Combobox.Value>
        </span>
        <ChevronDownIcon className="pointer-events-none size-3.5 text-muted-foreground" />
      </Combobox.Trigger>
      <Combobox.Portal>
        <Combobox.Positioner side="bottom" sideOffset={4} align="start" alignOffset={-3} className="isolate z-50">
          <Combobox.Popup
            className={cn(
              selectPopupClass,
              // A search field, then about a dozen fonts at a time.
              'flex max-h-[min(var(--available-height),20rem)] w-(--anchor-width) min-w-64 flex-col overflow-hidden p-0',
            )}
          >
            <div className="relative flex-none border-b border-border">
              <SearchIcon className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
              <Combobox.Input
                data-testid="font-search"
                placeholder="Search fonts"
                className="h-8 w-full bg-transparent pr-3 pl-8 text-xs outline-none placeholder:text-muted-foreground"
              />
            </div>
            <Combobox.Empty className="px-3 py-2 text-xs text-muted-foreground empty:p-0">
              No fonts match.
            </Combobox.Empty>
            {/* It scrolls without a scrollbar, like the other lists. */}
            <Combobox.List className="min-h-0 flex-1 scroll-py-1 overflow-y-auto p-1 [scrollbar-width:none] empty:p-0">
              {(font: string) => (
                <Combobox.Item
                  key={font}
                  value={font}
                  className={cn(selectItemClass, 'data-highlighted:bg-accent data-highlighted:text-accent-foreground')}
                  style={{ fontFamily: face(font) }}
                >
                  <span className="truncate">{label(font)}</span>
                  <Combobox.ItemIndicator
                    render={<span className="pointer-events-none absolute right-2 flex items-center justify-center" />}
                  >
                    <CheckIcon />
                  </Combobox.ItemIndicator>
                </Combobox.Item>
              )}
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  )
}
