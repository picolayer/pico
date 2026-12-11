import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group'

/** One of a few, side by side: a pressed segment can't be unpressed, only another chosen. */
export function Segments<T extends string>(props: {
  id: string
  /** What names the group to a screen reader: its label's element. */
  labelledBy?: string
  values: T[]
  labels: Record<T, string>
  value: T
  onChange: (v: T) => void
}) {
  return (
    <ToggleGroup
      aria-labelledby={props.labelledBy}
      className="rounded-md border bg-secondary p-0.5"
      spacing={0.5}
      value={[props.value]}
      onValueChange={(v) => v[0] && props.onChange(v[0])}
    >
      {props.values.map((v) => (
        <ToggleGroupItem
          key={v}
          value={v}
          data-testid={`${props.id}-${v}`}
          className="h-6 rounded-sm px-3 text-xs text-muted-foreground hover:bg-transparent aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-xs"
        >
          {props.labels[v]}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  )
}
