// What the empty prompt says: friendly, a little different each time it's shown, some of it about
// the time of day. Never the app's name: it's you talking to it, not it introducing itself.

/** Any time. */
const ANYTIME = [
  'What should happen next?',
  "What's on your mind?",
  'What can I take off your plate?',
  'Ask anything, or hand something off',
  'What needs doing?',
  'Anything to look into?',
  'What are we working on?',
]

const MORNING = ["Morning. What's first?", 'What should the day start with?', 'Good morning. Anything waiting on you?']
const AFTERNOON = ["What's next?", 'Anything to hand off this afternoon?', "What's still open today?"]
const EVENING = ['Anything to wrap up before tonight?', "What can run while you're away?", 'Evening. Anything left?']
const NIGHT = ['Late one. What needs doing?', 'Anything to have ready by morning?', 'What can run overnight?']
/** Monday morning, and Friday afternoon. */
const NEW_WEEK = ["New week. What's first?"]
const WEEKEND = ['Anything to wrap up before the weekend?']

/** The lines that fit `now`: its part of the day (and week), then the ones for any time. */
export function placeholders(now: Date): string[] {
  const hour = now.getHours()
  const day = now.getDay()
  const part = hour >= 5 && hour < 12 ? MORNING : hour < 17 && hour >= 12 ? AFTERNOON : hour >= 17 && hour < 22 ? EVENING : NIGHT
  const week = day === 1 && hour >= 5 && hour < 12 ? NEW_WEEK : day === 5 && hour >= 12 && hour < 22 ? WEEKEND : []
  return [...week, ...part, ...ANYTIME]
}

/** One of them, for `now`: `turn` (how many times it's been shown) picks which, so it changes
 * each time and stays put while you look at it. */
export function placeholder(now: Date, turn: number): string {
  const all = placeholders(now)
  return all[Math.abs(turn) % all.length]!
}
