// Pico: only what Segments uses: a row of toggles `spacing` apart (in Tailwind's spacing units),
// each drawn as shadcn's default toggle at its default size (shadcn's toggle.tsx folded in here,
// its other variants and sizes, the vertical group and the joined, spacing-0 one left out).

import type * as React from 'react'
import { Toggle as TogglePrimitive } from '@base-ui/react/toggle'
import { ToggleGroup as ToggleGroupPrimitive } from '@base-ui/react/toggle-group'
import { cn } from '@/lib/utils'

function ToggleGroup<Value extends string>({
  className,
  spacing = 2,
  children,
  ...props
}: ToggleGroupPrimitive.Props<Value> & { spacing?: number }) {
  return (
    <ToggleGroupPrimitive
      data-slot="toggle-group"
      style={{ '--gap': spacing } as React.CSSProperties}
      className={cn(
        'group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] rounded-md',
        className,
      )}
      {...props}
    >
      {children}
    </ToggleGroupPrimitive>
  )
}

function ToggleGroupItem({ className, children, ...props }: TogglePrimitive.Props) {
  return (
    <TogglePrimitive
      data-slot="toggle-group-item"
      className={cn(
        "group/toggle inline-flex h-7 min-w-7 shrink-0 items-center justify-center gap-1 rounded-md bg-transparent px-2 text-xs font-medium whitespace-nowrap transition-all outline-none hover:bg-muted hover:text-foreground focus:z-10 focus-visible:z-10 focus-visible:ring-2 focus-visible:ring-ring/30 disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 aria-pressed:bg-muted dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
        className,
      )}
      {...props}
    >
      {children}
    </TogglePrimitive>
  )
}

export { ToggleGroup, ToggleGroupItem }
