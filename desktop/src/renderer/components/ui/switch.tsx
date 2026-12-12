import { Switch as SwitchPrimitive } from '@base-ui/react/switch'
import { cn } from '@/lib/utils'

// Pico: the thumb sits 2 points inside the track all round (0.125rem), its corners the track's
// minus that (rounded-sm against rounded-md, both from the Controls corner setting), so the two
// shapes are concentric from square to pill. Sizes in rem follow the text size. Right to left,
// the thumb moves the other way.
function Switch({
  className,
  size = 'default',
  ...props
}: SwitchPrimitive.Root.Props & {
  size?: 'sm' | 'default'
}) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      data-size={size}
      className={cn(
        'peer group/switch relative inline-flex shrink-0 items-center rounded-md p-[0.125rem] transition-colors outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:ring-2 focus-visible:ring-ring/30 aria-invalid:ring-2 aria-invalid:ring-destructive/20 data-[size=default]:h-[1.125rem] data-[size=default]:w-[1.875rem] data-[size=sm]:h-[0.875rem] data-[size=sm]:w-[1.5rem] data-checked:bg-primary data-unchecked:bg-input dark:data-unchecked:bg-input/80 data-disabled:cursor-not-allowed data-disabled:opacity-50',
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block rounded-sm bg-background shadow-xs ring-0 transition-transform group-data-[size=default]/switch:size-[0.875rem] group-data-[size=sm]/switch:size-[0.625rem] group-data-[size=default]/switch:data-checked:translate-x-[0.75rem] group-data-[size=sm]/switch:data-checked:translate-x-[0.625rem] rtl:group-data-[size=default]/switch:data-checked:-translate-x-[0.75rem] rtl:group-data-[size=sm]/switch:data-checked:-translate-x-[0.625rem] data-unchecked:translate-x-0 dark:data-checked:bg-primary-foreground dark:data-unchecked:bg-foreground"
      />
    </SwitchPrimitive.Root>
  )
}

export { Switch }
