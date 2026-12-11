// The font picker: a button showing the font, opening a list below it with a search field on top.
// Each font's name is drawn in that font. Base UI's combobox, dressed like the other pickers: it
// opens on the chosen font, and highlights the first match as you type.
//
// Only the fonts in sight are made (and their typefaces loaded), with a few either side: a Mac has
// hundreds, and making them all took a fifth of a second as the list opened. Base UI's virtualized
// combobox with TanStack Virtual, as its docs do it.

import { Combobox } from '@base-ui/react/combobox'
import { useVirtualizer } from '@tanstack/react-virtual'
import { CheckIcon, ChevronDownIcon, SearchIcon } from 'lucide-react'
import { type RefObject, useCallback, useImperativeHandle, useLayoutEffect, useRef, useState } from 'react'
import { selectItemClass, selectPopupClass, selectTriggerClass } from '@/components/ui/select'
import { cn } from '@/lib/utils'
import { SYSTEM_FONT } from '../../shared/config'
import type { Messages } from '../../shared/i18n'
import { useT } from '../i18n'

type Virtualizer = ReturnType<typeof useVirtualizer<HTMLDivElement, Element>>

function label(t: Messages, font: string): string {
  return font === SYSTEM_FONT ? t.settings.system : font
}

function face(font: string): string {
  return font === SYSTEM_FONT ? 'system-ui' : `"${font}", system-ui`
}

export function FontPicker(props: {
  /** What names it to a screen reader: its label's element. */
  labelledBy?: string
  value: string
  fonts: string[]
  onChange: (font: string) => void
  className?: string
}) {
  const t = useT()
  const [open, setOpen] = useState(false)
  const virtualizer = useRef<Virtualizer | null>(null)
  return (
    <Combobox.Root
      virtualized
      items={props.fonts}
      open={open}
      onOpenChange={setOpen}
      value={props.value}
      onValueChange={(v: string | null) => v && props.onChange(v)}
      itemToStringLabel={(font: string) => label(t, font)}
      autoHighlight
      // Highlighted past the fonts made (wrapping from the last to the first, say): bring it in.
      onItemHighlighted={(item, { reason, index }) => {
        const list = virtualizer.current
        if (!item || !list) return
        const isStart = index === 0
        const isEnd = index === list.options.count - 1
        if (reason === 'none' || (reason === 'keyboard' && (isStart || isEnd))) {
          queueMicrotask(() => list.scrollToIndex(index, { align: isEnd ? 'start' : 'end' }))
        }
      }}
    >
      <Combobox.Trigger
        data-testid="font"
        aria-labelledby={props.labelledBy}
        data-size="default"
        className={cn(selectTriggerClass, props.className)}
      >
        <span className="flex-1 truncate text-start">
          <Combobox.Value>
            {(v: string) => <span translate={v === SYSTEM_FONT ? undefined : 'no'}>{label(t, v)}</span>}
          </Combobox.Value>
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
              <SearchIcon className="pointer-events-none absolute top-1/2 start-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
              <Combobox.Input
                data-testid="font-search"
                placeholder={t.settings.searchFonts}
                className="h-8 w-full bg-transparent pe-3 ps-8 text-xs outline-none placeholder:text-muted-foreground"
              />
            </div>
            <Combobox.Empty className="px-3 py-2 text-xs text-muted-foreground empty:p-0">
              {t.settings.noFonts}
            </Combobox.Empty>
            <Combobox.List className="flex min-h-0 flex-1 flex-col">
              <Fonts open={open} chosen={props.value} all={props.fonts} virtualizer={virtualizer} />
            </Combobox.List>
          </Combobox.Popup>
        </Combobox.Positioner>
      </Combobox.Portal>
    </Combobox.Root>
  )
}

/** The fonts the search leaves, made only where they're in sight. */
function Fonts(props: { open: boolean; chosen: string; all: string[]; virtualizer: RefObject<Virtualizer | null> }) {
  const t = useT()
  const fonts = Combobox.useFilteredItems<string>()
  const scroller = useRef<HTMLDivElement | null>(null)
  // A row is 1.75rem, and a rem follows the text size.
  const [row] = useState(() => parseFloat(getComputedStyle(document.documentElement).fontSize) * 1.75)
  // It starts where the chosen font is in the middle (the list is about 18rem high): made once,
  // there, not first at the top and then again where it scrolls to.
  const at = Math.max(props.all.indexOf(props.chosen), 0)
  const list = useVirtualizer({
    enabled: props.open,
    count: fonts.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => row,
    initialOffset: () => Math.max(0, 4 + at * row - ((row / 1.75) * 18 - row) / 2),
    overscan: 4,
    paddingStart: 4,
    paddingEnd: 4,
    scrollPaddingStart: 4,
    scrollPaddingEnd: 4,
  })
  useImperativeHandle(props.virtualizer, () => list)
  const attach = useCallback(
    (element: HTMLDivElement | null) => {
      scroller.current = element
      if (element) list.measure()
    },
    [list],
  )
  // Opened on the chosen font, far down as it may be.
  const { open, chosen, all } = props
  useLayoutEffect(() => {
    if (open) list.scrollToIndex(Math.max(all.indexOf(chosen), 0), { align: 'center' })
  }, [open, chosen, all, list])

  if (fonts.length === 0) return null
  const total = list.getTotalSize()
  return (
    // It scrolls without a scrollbar, like the other lists.
    <div
      role="presentation"
      ref={attach}
      className="min-h-0 flex-[0_1_auto] overflow-y-auto overscroll-contain px-1 [scrollbar-width:none]"
    >
      <div role="presentation" className="relative w-full" style={{ height: total }}>
        {list.getVirtualItems().map((v) => {
          const font = fonts[v.index]
          return (
            <Combobox.Item
              key={v.key}
              index={v.index}
              data-index={v.index}
              value={font}
              aria-setsize={fonts.length}
              aria-posinset={v.index + 1}
              className={cn(selectItemClass, 'data-highlighted:bg-accent data-highlighted:text-accent-foreground')}
              style={{
                position: 'absolute',
                top: 0,
                left: 0,
                width: '100%',
                // Every row the same height, known: nothing to measure (measuring each as it's made
                // had the page lay itself out hundreds of times as the list opened).
                height: row,
                transform: `translateY(${v.start}px)`,
                fontFamily: face(font),
              }}
            >
              <span className="truncate" translate={font === SYSTEM_FONT ? undefined : 'no'}>
                {label(t, font)}
              </span>
              <Combobox.ItemIndicator
                render={<span className="pointer-events-none absolute end-2 flex items-center justify-center" />}
              >
                <CheckIcon />
              </Combobox.ItemIndicator>
            </Combobox.Item>
          )
        })}
      </div>
    </div>
  )
}
