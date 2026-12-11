// Pico: a whole number between `min` and `max`, typed or stepped with − and + (or ↑ ↓), drawn as
// an input is.

import { NumberField as NumberFieldPrimitive } from '@base-ui/react/number-field'
import { Minus, Plus } from 'lucide-react'
import { cn } from '@/lib/utils'

const step =
  'flex h-full w-7 items-center justify-center text-muted-foreground outline-none select-none hover:text-foreground data-disabled:opacity-40'

function NumberField({
  className,
  label,
  less,
  more,
  ...props
}: NumberFieldPrimitive.Root.Props & {
  /** Its name, for a screen reader; and its buttons'. */
  label?: string
  less: string
  more: string
}) {
  return (
    <NumberFieldPrimitive.Root data-slot="number-field" {...props}>
      <NumberFieldPrimitive.Group
        className={cn(
          'flex h-7 items-center rounded-md border border-input bg-input/20 text-xs/relaxed focus-within:border-ring focus-within:ring-2 focus-within:ring-ring/30 dark:bg-input/30',
          className,
        )}
      >
        <NumberFieldPrimitive.Decrement className={step} aria-label={less} tabIndex={-1}>
          <Minus size={12} />
        </NumberFieldPrimitive.Decrement>
        <NumberFieldPrimitive.Input
          aria-label={label}
          className="h-full w-[4ch] min-w-0 flex-1 bg-transparent text-center tabular-nums outline-none"
        />
        <NumberFieldPrimitive.Increment className={step} aria-label={more} tabIndex={-1}>
          <Plus size={12} />
        </NumberFieldPrimitive.Increment>
      </NumberFieldPrimitive.Group>
    </NumberFieldPrimitive.Root>
  )
}

export { NumberField }
