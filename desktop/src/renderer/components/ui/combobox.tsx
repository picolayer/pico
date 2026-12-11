// Pico: the parts the font and icon pickers share, on Base UI's Combobox. A trigger drawn as a
// select's, a search field at the top of the popup, and what it says when nothing matches.

import type * as React from 'react'
import { Combobox } from '@base-ui/react/combobox'
import { ChevronDownIcon, SearchIcon } from 'lucide-react'
import { cn } from '@/lib/utils'
import { selectTriggerClass } from './select'

function ComboboxTrigger({ className, children, ...props }: Combobox.Trigger.Props) {
  return (
    <Combobox.Trigger data-size="default" className={cn(selectTriggerClass, className)} {...props}>
      {children}
      <ChevronDownIcon className="pointer-events-none size-3.5 text-muted-foreground" />
    </Combobox.Trigger>
  )
}

function ComboboxSearch(props: Combobox.Input.Props) {
  return (
    <div className="relative flex-none border-b border-border">
      <SearchIcon className="pointer-events-none absolute top-1/2 start-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
      <Combobox.Input
        className="h-8 w-full bg-transparent pe-3 ps-8 text-xs outline-none placeholder:text-muted-foreground"
        {...props}
      />
    </div>
  )
}

function ComboboxEmpty(props: { children: React.ReactNode }) {
  return <Combobox.Empty className="px-3 py-2 text-xs text-muted-foreground empty:p-0">{props.children}</Combobox.Empty>
}

export { ComboboxEmpty, ComboboxSearch, ComboboxTrigger }
