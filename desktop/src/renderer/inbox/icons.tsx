// The inbox's own marks: how soon, as Linear draws it (three dashes for none; one, two or three
// bars of three for low, medium and high; a filled square with "!" for urgent); each type of card
// (a signpost for a decision to make and a scroll of text for a note to know, unless Settings says
// otherwise); and the inbox tray with a dot (unread only). In the text's colour, urgent in the
// theme's red.

import {
  Bell,
  Bookmark,
  BookOpen,
  Circle,
  CircleAlert,
  CircleDot,
  CircleQuestionMark,
  ClipboardList,
  Compass,
  Eye,
  Feather,
  FileText,
  Flag,
  Flame,
  Gavel,
  GitFork,
  Hand,
  Hourglass,
  Inbox,
  Info,
  Lightbulb,
  ListChecks,
  type LucideIcon,
  type LucideProps,
  Mail,
  Megaphone,
  MessageCircleQuestionMark,
  MessageSquare,
  Milestone,
  Newspaper,
  NotebookPen,
  NotepadText,
  Pin,
  Quote,
  Rocket,
  Route,
  Scale,
  ScrollText,
  Shuffle,
  Signpost,
  SignpostBig,
  Sparkles,
  Split,
  SquareCheck,
  Star,
  StickyNote,
  Tag,
  Target,
  ThumbsUp,
  Vote,
  Waypoints,
  Zap,
} from 'lucide-react'
import type { CardIcon } from '../../shared/cards'
import type { Level } from '../../shared/panel'

/** Every icon a type of card can have (shared/cards.ts names them). */
export const CARD_ICON_SHAPES: Record<CardIcon, LucideIcon> = {
  signpost: Signpost,
  'signpost-big': SignpostBig,
  split: Split,
  'git-fork': GitFork,
  milestone: Milestone,
  route: Route,
  waypoints: Waypoints,
  scale: Scale,
  'circle-question-mark': CircleQuestionMark,
  'message-circle-question-mark': MessageCircleQuestionMark,
  'list-checks': ListChecks,
  vote: Vote,
  gavel: Gavel,
  hand: Hand,
  target: Target,
  compass: Compass,
  lightbulb: Lightbulb,
  shuffle: Shuffle,
  'square-check': SquareCheck,
  'thumbs-up': ThumbsUp,
  'scroll-text': ScrollText,
  info: Info,
  'sticky-note': StickyNote,
  'file-text': FileText,
  'notepad-text': NotepadText,
  'notebook-pen': NotebookPen,
  newspaper: Newspaper,
  'book-open': BookOpen,
  'clipboard-list': ClipboardList,
  bell: Bell,
  megaphone: Megaphone,
  'message-square': MessageSquare,
  mail: Mail,
  bookmark: Bookmark,
  pin: Pin,
  flag: Flag,
  eye: Eye,
  sparkles: Sparkles,
  star: Star,
  zap: Zap,
  'circle-alert': CircleAlert,
  'circle-dot': CircleDot,
  circle: Circle,
  inbox: Inbox,
  flame: Flame,
  rocket: Rocket,
  hourglass: Hourglass,
  feather: Feather,
  tag: Tag,
  quote: Quote,
}

/** A type of card's icon. */
export function TypeIcon({ icon, ...props }: LucideProps & { icon: CardIcon }) {
  const Icon = CARD_ICON_SHAPES[icon]
  return <Icon {...props} />
}

const BARS = { p1: 3, p2: 2, p3: 1 } as const

export function PriorityIcon(props: { level: Level; size?: number; className?: string }) {
  const size = props.size ?? 14
  const svg = { width: size, height: size, viewBox: '0 0 16 16', className: props.className, 'aria-hidden': true }
  if (props.level === 'none') {
    return (
      <svg {...svg} fill="currentColor">
        {[1.5, 6.5, 11.5].map((x) => (
          <rect key={x} x={x} y={7.25} width={3} height={1.5} rx={0.75} opacity={0.6} />
        ))}
      </svg>
    )
  }
  if (props.level === 'p0') {
    return (
      <svg {...svg} className={`${props.className ?? ''} urgent`.trim()}>
        <rect x={1} y={1} width={14} height={14} rx={3.5} fill="var(--pico-red)" />
        <rect x={7.1} y={3.75} width={1.8} height={5.75} rx={0.9} fill="var(--pico-panel)" />
        <circle cx={8} cy={11.9} r={1.05} fill="var(--pico-panel)" />
      </svg>
    )
  }
  const lit = BARS[props.level]
  return (
    <svg {...svg} fill="currentColor">
      {[
        [1.5, 8.5, 5.5],
        [6.5, 5.5, 8.5],
        [11.5, 2.5, 11.5],
      ].map(([x, y, h], i) => (
        <rect key={x} x={x} y={y} width={3} height={h} rx={1} opacity={i < lit ? 1 : 0.3} />
      ))}
    </svg>
  )
}

/** The inbox tray, and a dot: what's new. */
export function UnreadIcon(props: { size?: number }) {
  const size = props.size ?? 16
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M22 12h-6l-2 3h-4l-2-3H2" />
      <path d="M13 5H7.5a2 2 0 0 0-1.8 1.1L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6" />
      <circle cx={19.5} cy={5.5} r={2.75} fill="currentColor" stroke="none" />
    </svg>
  )
}
