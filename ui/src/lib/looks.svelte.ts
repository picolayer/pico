// Each project's colour and icon (Settings → Projects), the same on every device: the daemon
// keeps them, by name. A name this Mac doesn't know shows as the default.

import type { Component } from 'svelte'
import {
  BookOpen,
  Box,
  Briefcase,
  Bug,
  Camera,
  ChartColumn,
  Cloud,
  Code,
  Cpu,
  Database,
  FlaskConical,
  Globe,
  Heart,
  House,
  Layers,
  Leaf,
  Send,
  Server,
  Shield,
  Smartphone,
  SquareTerminal,
  Star,
  Users,
  Wrench,
  Zap,
} from '@lucide/svelte'
import type { ProjectLook } from './api/types/ProjectLook'

export const PROJECT_COLORS: readonly { value: string; label: string; hex: string }[] = [
  { value: 'gray', label: 'Gray', hex: '#95a2b3' },
  { value: 'red', label: 'Red', hex: '#eb5757' },
  { value: 'orange', label: 'Orange', hex: '#f2994a' },
  { value: 'yellow', label: 'Yellow', hex: '#e2b93b' },
  { value: 'green', label: 'Green', hex: '#4cb782' },
  { value: 'teal', label: 'Teal', hex: '#26b5ce' },
  { value: 'blue', label: 'Blue', hex: '#4ea7fc' },
  { value: 'indigo', label: 'Indigo', hex: '#7c83ea' },
  { value: 'purple', label: 'Purple', hex: '#b07ae6' },
  { value: 'pink', label: 'Pink', hex: '#e255a1' },
]

export const PROJECT_ICONS: readonly { value: string; label: string; icon: Component }[] = [
  { value: 'box', label: 'Box', icon: Box },
  { value: 'code', label: 'Code', icon: Code },
  { value: 'terminal', label: 'Terminal', icon: SquareTerminal },
  { value: 'bug', label: 'Bug', icon: Bug },
  { value: 'server', label: 'Server', icon: Server },
  { value: 'database', label: 'Database', icon: Database },
  { value: 'cloud', label: 'Cloud', icon: Cloud },
  { value: 'globe', label: 'Globe', icon: Globe },
  { value: 'phone', label: 'Phone', icon: Smartphone },
  { value: 'cpu', label: 'Chip', icon: Cpu },
  { value: 'layers', label: 'Layers', icon: Layers },
  { value: 'chart', label: 'Chart', icon: ChartColumn },
  { value: 'book', label: 'Book', icon: BookOpen },
  { value: 'flask', label: 'Flask', icon: FlaskConical },
  { value: 'briefcase', label: 'Briefcase', icon: Briefcase },
  { value: 'users', label: 'People', icon: Users },
  { value: 'house', label: 'House', icon: House },
  { value: 'camera', label: 'Camera', icon: Camera },
  { value: 'shield', label: 'Shield', icon: Shield },
  { value: 'wrench', label: 'Wrench', icon: Wrench },
  { value: 'send', label: 'Paper plane', icon: Send },
  { value: 'zap', label: 'Bolt', icon: Zap },
  { value: 'leaf', label: 'Leaf', icon: Leaf },
  { value: 'heart', label: 'Heart', icon: Heart },
  { value: 'star', label: 'Star', icon: Star },
]

// Each project keeps a colour everywhere even before you pick one, so you learn to spot it.
const HUES = ['#7aa2f7', '#bb9af7', '#e0af68', '#7dcfff', '#f7768e', '#9ece6a', '#ff9e64', '#c099ff']

function hashed(name: string): string {
  let h = 0
  for (const c of name) h = (h * 31 + c.charCodeAt(0)) >>> 0
  return HUES[h % HUES.length]!
}

/** The looks the daemon keeps; set as settings load (Pico), read by every chip. */
export const looks = $state<{ all: ProjectLook[] }>({ all: [] })

/** What you picked for `project`, if anything. */
export function lookOf(project: string | null | undefined): ProjectLook | undefined {
  if (!project) return undefined
  const key = project.trim().toLowerCase()
  return looks.all.find((l) => l.project.trim().toLowerCase() === key)
}

/** The project's colour: the one picked, else its own. */
export function projectColor(project: string): string {
  const picked = lookOf(project)?.color
  return PROJECT_COLORS.find((c) => c.value === picked)?.hex ?? hashed(project)
}

/** The project's icon, if one was picked. */
export function projectIcon(project: string | null | undefined): Component | null {
  const picked = lookOf(project)?.icon
  return PROJECT_ICONS.find((i) => i.value === picked)?.icon ?? null
}
