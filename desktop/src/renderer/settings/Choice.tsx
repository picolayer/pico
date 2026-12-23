import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select'

export interface Item<T extends string> {
  value: T
  label: string
  /** Shown, but it can't be picked. */
  off?: boolean
}

/** One of a list, picked from a menu under its button. */
export function Choice<T extends string>(props: {
  id: string
  /** What names it to a screen reader. */
  label: string
  items: Item<T>[]
  value: T
  onChange: (v: T) => void
}) {
  return (
    <Select items={props.items} value={props.value} onValueChange={(v) => v !== null && props.onChange(v)}>
      <SelectTrigger data-testid={props.id} aria-label={props.label}>
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        {props.items.map((i) => (
          <SelectItem
            key={i.value}
            value={i.value}
            disabled={i.off}
            data-testid={`${props.id}-${i.value || 'default'}`}
          >
            {i.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  )
}
