// Pico: the thumb sits 2 points inside the track all round (0.125rem), its corners the track's
// minus that (rounded-sm against rounded-md, both from the Controls corner setting), so the two
// shapes are concentric from square to pill. Sizes in rem follow the text size. Right to left,
// the thumb moves the other way. One size, the default.

import { Switch as SwitchPrimitive } from '@base-ui/react/switch'
import { cn } from '@/lib/utils'

function Switch({ className, ...props }: SwitchPrimitive.Root.Props) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      className={cn(
        'peer relative inline-flex shrink-0 items-center rounded-md p-[0.125rem] transition-colors outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:ring-2 focus-visible:ring-ring/30 aria-invalid:ring-2 aria-invalid:ring-destructive/20 h-[1.125rem] w-[1.875rem] data-checked:bg-primary data-unchecked:bg-input dark:data-unchecked:bg-input/80 data-disabled:cursor-not-allowed data-disabled:opacity-50',
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block rounded-sm bg-background shadow-xs ring-0 transition-transform size-[0.875rem] data-checked:translate-x-[0.75rem] rtl:data-checked:-translate-x-[0.75rem] data-unchecked:translate-x-0 dark:data-checked:bg-primary-foreground dark:data-unchecked:bg-foreground"
      />
    </SwitchPrimitive.Root>
  )
}

export { Switch }
