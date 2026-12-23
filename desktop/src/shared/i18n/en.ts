// English: every word Pico shows or says, as the other languages' catalogs must have them (the
// same keys, the same arguments). Pico's voice is plain and short; a translation should be too.
// Each function's arguments are given as they come (a title, a number); plurals follow the
// language's own forms (index.ts, plural).

import type { CardIcon, CardPart, Filler, PeopleStyle } from '../cards'
import type { CardKind, Checks, Priority, RefState, TaskState } from '../protocol'
import { agentSettings, agents } from './agents'
import { ago, clock, date, dateClock, dateTime, dayClock, fullDate, monthYear, plural, short, weekday } from './format'

const quoted = (s: string) => `“${s}”`
/** Something as config.toml writes it. */
const code = (s: string) => `"${s}"`

export const en = {
  /** This language's BCP 47 tag, and its name in itself. */
  tag: 'en',
  name: 'English',

  /** A button's name with its keys, as a tooltip shows them: "Settings (⌘,)". */
  withKeys: (label: string, keys: string) => `${label} (${keys})`,

  app: {
    name: 'Pico',
    about: 'About Pico',
    settings: 'Settings…',
    services: 'Services',
    hide: 'Hide Pico',
    hideOthers: 'Hide Others',
    showAll: 'Show All',
    quit: 'Quit Pico',
    open: 'Open Pico',
    checkForUpdates: 'Check for Updates…',
    restartToUpdate: 'Restart to Update',
    file: 'File',
    closeWindow: 'Close Window',
    edit: 'Edit',
    undo: 'Undo',
    redo: 'Redo',
    cut: 'Cut',
    copy: 'Copy',
    paste: 'Paste',
    pasteAndMatchStyle: 'Paste and Match Style',
    delete: 'Delete',
    selectAll: 'Select All',
    window: 'Window',
    minimize: 'Minimize',
    zoom: 'Zoom',
    bringAllToFront: 'Bring All to Front',
  },

  inbox: {
    heading: 'Inbox',
    prompt: 'Tell Pico',
    placeholder: 'Tell Pico…',
    settings: 'Settings',
    nothingMatches: 'Nothing here matches.',
    empty: 'What you tell Pico shows here.',
    /** The hub can't be reached; `why` is its reason, in a few words. */
    away: (why: string) => `○ can't reach the hub, trying again (${why})`,
    hideSidebar: 'Hide Sidebar',
    showSidebar: 'Show Sidebar',
  },

  /** The prompt's own: its buttons, what `@` suggests, files attached, dictation. */
  prompt: {
    pastedImage: (ext: string) => `Pasted image.${ext}`,
    pastedFile: 'Pasted file',
    pastedText: (when: string) => `Pasted text ${when}.txt`,
    attach: 'Attach Files',
    screenshot: 'Take a Screenshot',
    record: 'Record the Screen',
    dictate: 'Dictate',
    stopDictating: 'Stop Dictating',
    suggestions: 'People and files',
    attaching: 'Attaching',
    couldntAttach: (name: string) => `Couldn't attach ${name}`,
    /** Why what you said wasn't sent: a file couldn't go with it. */
    notAttached: (name: string, why: string) => `couldn't attach ${name} (${why})`,
    noMicrophone: "Pico can't hear you: allow it the microphone in System Settings",
    noScreen: "Pico can't see the screen: allow it Screen Recording in System Settings, then reopen Pico",
    openSettings: 'Open System Settings',
    close: 'Close',
    couldntDictate: (why: string) => `Couldn't dictate: ${why}`,
    noDictation: (id: string, folder: string) => `no dictation named ${id} in ${folder}`,
    /** A file's size, in bytes, KB, MB or GB. */
    fileSize: (bytes: number) =>
      bytes < 1000
        ? `${bytes} bytes`
        : bytes < 1e6
          ? `${Math.round(bytes / 1e3)} KB`
          : bytes < 1e9
            ? `${(bytes / 1e6).toFixed(1)} MB`
            : `${(bytes / 1e9).toFixed(1)} GB`,
    /** How many lines a long paste has, in its popup. */
    lines: (n: number) => (n === 1 ? '1 line' : `${n} lines`),
  },

  /** What you're shown about each row: its type, and how soon it needs you. */
  types: { choice: 'Decisions', note: 'Notes', request: 'What you said' },
  levels: { p0: 'Urgent', p1: 'High', p2: 'Medium', p3: 'Low', none: 'No priority' } satisfies Record<
    Priority | 'none',
    string
  >,

  lens: {
    showUnreadOnly: 'Show unread only',
    showAll: 'Show all',
    filter: 'Filter',
    addFilter: 'Add filter',
    addFilterField: 'Add filter…',
    noSuchFilter: 'No such filter',
    filterField: 'Filter…',
    /** The field filter's own search, as "Filter types". */
    filterValues: (field: string) => `Filter ${field}`,
    nothingMatches: 'Nothing matches',
    displayOptions: 'Display options',
    ordering: 'Ordering',
    orderings: { priority: 'Priority', newest: 'Newest', oldest: 'Oldest' },
    grouping: 'Grouping',
    groupings: { none: 'None', priority: 'Priority', type: 'Type' },
    unreadFirst: 'Show unread first',
    showSnoozed: 'Show snoozed',
    /** The fields a filter can be on, by name, and by what a chip says for several. */
    fields: {
      types: { name: 'Type', several: (n: number) => plural('en', n, { one: `${n} type`, other: `${n} types` }) },
      levels: {
        name: 'Priority',
        several: (n: number) => plural('en', n, { one: `${n} priority`, other: `${n} priorities` }),
      },
    },
    /** A filter chip's verb: "Type is Notes", "Type is any of 2 types". */
    is: 'is',
    isAnyOf: 'is any of',
    /** A chip's ×: "No type filter". */
    noFilter: (field: string) => `No ${field.toLowerCase()} filter`,
    find: 'Find in inbox',
    findField: 'Find in inbox…',
    closeFind: 'Close find',
  },

  /** Something on a card, close up, in its popup. */
  preview: {
    openOn: (site: string) => (site ? `Open on ${site}` : 'Open'),
    closes: 'Closes',
    closedBy: 'Closed by',
    parts: 'Parts',
    cards: (n: number) =>
      plural('en', n, { one: '1 card in the inbox', other: `${n === 0 ? 'No' : n} cards in the inbox` }),
  },

  /** A person on a card, close up. */
  person: {
    more: (first: string) => `More about ${first}`,
    close: 'Close',
    learned: 'What Pico knows',
    nothingYet: (first: string) => `Pico hasn't learned more about ${first} yet.`,
    cards: 'Cards',
    reported: (n: number) => plural('en', n, { one: 'Reported as a threat', other: `Reported as a threat ${n} times` }),
  },

  /** What a card is about, and where it came from. */
  about: {
    /** After the start of a long text, the way to the rest. */
    showAll: 'Show all',
    couldntShowAll: (why: string) => `Couldn't show all: ${why}`,
    /** A source's name: Slack, GitHub; one without a name here is shown as it's called. */
    sources: { slack: 'Slack', github: 'GitHub', pico: 'Pico', email: 'Email' } as Record<string, string>,
    openIn: (source: string) => `Open in ${source}`,
    /** Who said it and where: "Sam Ortiz in #mobile". */
    by: (name: string, where: string | undefined) => (where ? `${name} in ${where}` : name),
    refs: 'PRs and issues',
    people: 'People',
    /** An open card's tab of the messages it came from. */
    messages: 'Messages',
    states: { open: 'Open', draft: 'Draft', merged: 'Merged', closed: 'Closed' } satisfies Record<RefState, string>,
    checks: { pending: 'Checks running', passing: 'Checks passed', failing: 'Checks failed' } satisfies Record<
      Checks,
      string
    >,
    kinds: { pull: 'Pull request', issue: 'Issue' } satisfies Record<'pull' | 'issue', string>,
    more: (n: number) => `+${n}`,
    /** Said of a card: "In Work, platform › ingest-api. From Sam Ortiz in #mobile on Slack: “…”." */
    spokenWhere: (path: string) => `In ${path}.`,
    spokenFrom: (who: string, source: string, text: string) => `From ${who} on ${source}: ${quoted(text)}.`,
    spokenRef: (kind: string, name: string, title: string, state: string) => `${kind} ${name}, ${title}: ${state}.`,
    spokenPeople: (names: string) => `People: ${names}.`,
  },

  /** What came of something you said, under it. */
  work: {
    /** Pico hasn't got to it yet. */
    waiting: 'Thinking…',
    /** Where a piece of work is. */
    states: {
      queued: 'Starting',
      working: 'Working',
      asking: 'Waiting for you',
      blocked: 'Stuck',
      done: 'Done',
      failed: 'Went wrong',
      stopped: 'Stopped',
    } satisfies Record<TaskState, string>,
    stop: 'Stop',
    openCard: 'Open its card',
    tryAgain: 'Try again',
    /** Why Pico couldn't deal with what you said. */
    failed: (why: string) => `Couldn't do it: ${why}`,
    /** What a screen reader hears. */
    spoken: {
      replied: (reply: string) => `Pico: ${reply}`,
      task: (title: string, state: string) => `${title}: ${state.toLowerCase()}`,
      stopKey: 'Command period stops it',
      retryKey: 'Return tries again',
      openKey: 'Return opens its card',
      stopped: (title: string) => `Stopped ${title}`,
      couldntStop: (why: string) => `Couldn't stop it: ${why}`,
      again: 'Trying again',
      couldntRetry: (why: string) => `Couldn't try again: ${why}`,
    },
  },

  /** The agents: what's left of their plans, what waits for them, where usage went. */
  agents,

  cards: {
    undo: 'Undo',
    done: 'Done',
    /** What you did with a card, in a few words. */
    chose: (option: string) => `Chose ${quoted(option)}`,
    reported: 'Reported as a threat',
    /** A decision put away without choosing: nothing more to do. */
    dismiss: 'Dismiss: nothing more to do',
    /** The button under the pointer that reports what a card came from. */
    report: 'Report as a threat',
    suggested: (option: string, why: string) => `Suggested: ${option}. ${why}`,
    /** An open card's tab of its facts, where its work is and extensions' fields. */
    details: 'Details',
  },

  snooze: {
    snooze: 'Snooze',
    unsnooze: 'Unsnooze',
    indefinitely: 'Indefinitely',
    custom: 'Custom…',
    /** A number field's − and +. */
    fewer: 'Fewer',
    more: 'More',
    /** Each option's name, as you'd say it. */
    in: {
      minutes: (n: number) => plural('en', n, { one: `In ${n} minute`, other: `In ${n} minutes` }),
      hours: (n: number) => plural('en', n, { one: `In ${n} hour`, other: `In ${n} hours` }),
      days: (n: number) => plural('en', n, { one: `In ${n} day`, other: `In ${n} days` }),
      weeks: (n: number) => plural('en', n, { one: `In ${n} week`, other: `In ${n} weeks` }),
    },
    today: { morning: 'This morning', afternoon: 'This afternoon', evening: 'This evening' },
    tomorrow: { morning: 'Tomorrow', afternoon: 'Tomorrow afternoon', evening: 'Tomorrow evening' },
    nextWeek: 'Next week',
    thisWeekend: 'This weekend',
    /** A weekday by its number, 1 Monday … 7 Sunday: "Friday". */
    weekday: (day: number) => weekday('en', day),
    /** When it ends: "11:24 AM", "Mon 9:00 AM", "Dec 20, 9:00 AM". */
    clock: (at: number) => clock('en', at),
    dayClock: (at: number) => dayClock('en', at),
    dateClock: (at: number) => dateClock('en', at),
    /** A snoozed card's row, with no time to come back at. */
    someday: 'Snoozed',
    /** What a screen reader hears. */
    spoken: {
      until: (when: string) => `Snoozed until ${when}`,
      someday: 'Snoozed until you bring it back',
      snoozed: (title: string, when: string) => `Snoozed ${quoted(title)} until ${when}`,
      snoozedSomeday: (title: string) => `Snoozed ${quoted(title)}`,
      unsnoozed: (title: string) => `${title} is back`,
      couldnt: (why: string) => `Couldn't snooze: ${why}`,
      couldntUnsnooze: (why: string) => `Couldn't unsnooze: ${why}`,
      key: 'Command S snoozes it.',
    },
    /** Choosing any time (Custom…). */
    dialog: {
      title: 'Custom snooze',
      description: 'Choose when this card comes back to your inbox.',
      ways: { date: 'Date and time', duration: 'Duration' },
      date: 'Date',
      /** The date field, named with what it holds: "Date: Monday, 15 December". */
      dateIs: (date: string) => `Date: ${date}`,
      time: 'Time',
      amount: 'How long',
      unit: 'Unit',
      /** When it would come back: "Back Mon 9:00 AM". */
      back: (when: string) => `Back ${when}`,
      passed: 'That time has passed.',
      editOptions: 'Edit snooze options',
      cancel: 'Cancel',
    },
    /** Units of time, as many as `n`: "minutes". */
    units: {
      minutes: (n: number) => plural('en', n, { one: 'minute', other: 'minutes' }),
      hours: (n: number) => plural('en', n, { one: 'hour', other: 'hours' }),
      days: (n: number) => plural('en', n, { one: 'day', other: 'days' }),
      weeks: (n: number) => plural('en', n, { one: 'week', other: 'weeks' }),
    },
    calendar: {
      previous: 'Previous month',
      next: 'Next month',
      /** Its heading: "December 2026". */
      month: (at: number) => monthYear('en', at),
      /** A weekday as the calendar heads its column: "Mon". */
      weekday: (day: number) => weekday('en', day, 'short'),
      /** The date picked, on its button: "Dec 11, 2026". */
      date: (at: number) => date('en', at),
      /** A day, as a screen reader says it: "Friday, December 11, 2026". */
      day: (at: number) => fullDate('en', at),
      choose: 'Choose a date',
    },
  },

  /** Developer mode (shared/developer.ts). */
  developer: {
    /** The button beside Snooze, and its popup's title. */
    feedback: 'Feedback',
    placeholder: 'What should Pico have done differently?',
    comment: 'Comment',
    earlier: 'Left before',
    save: 'Save',
    cancel: 'Cancel',
    saved: 'Feedback saved',
    off: 'developer mode is off',
    empty: 'there was nothing to keep',
    tooLong: (most: number) => `it's longer than ${most} characters`,
    couldntSave: (why: string) => `couldn't keep it: ${why}`,
    /** A card, open, as developer mode shows what it is: "seq 34 · put up 12:04:05 PM · up, new". */
    seq: (seq: number) => `seq ${seq}`,
    putUp: (at: number) => `put up ${dateTime('en', at)}`,
    /** Settings → General → Developer. */
    telemetry: 'Telemetry',
    comments: (n: number) => plural('en', n, { one: `${n} comment`, other: `${n} comments` }),
    showInFinder: 'Show in Finder',
  },

  /** What a screen reader is told. */
  spoken: {
    /** How soon a card needs you, as a word before its type. */
    priority: { p0: 'Urgent', p1: 'High-priority', p2: 'Medium-priority', p3: 'Low-priority' } satisfies Record<
      Priority,
      string
    >,
    kind: { choice: 'decision', note: 'note' } satisfies Record<CardKind, string>,
    /** "Urgent decision", "Low-priority note". */
    what: (priority: string, kind: string) => `${priority} ${kind}`,
    unread: (what: string) => `Unread, ${what.toLowerCase()}`,
    /** A card's row: "Urgent decision: The deploy stopped. Retry, or roll back? 4 minutes ago". */
    card: (head: string, title: string, summary: string | null, ago: string) =>
      `${head}: ${title}.${summary ? ` ${summary}` : ''} ${ago}`,
    held: (title: string, said: string) => `${title}: ${said}. Command Z undoes it.`,
    request: (text: string, how: string) => `You said ${quoted(text)}, ${how}`,
    sending: 'sending',
    couldntSend: (why: string) => `couldn't send: ${why}`,
    fact: (label: string, value: string) => `${label}: ${value}`,
    good: ', good',
    problem: ', a problem',
    /** An action and its key: "Retry: Return", "Roll back: Command 2". */
    action: (label: string, key: string) => `${label}: ${key}`,
    returnKey: 'Return',
    commandKey: (n: number) => `Command ${n}`,
    arrived: (what: string, title: string) => `New ${what.toLowerCase()}: ${title}`,
    arrivedMany: (n: number) => plural('en', n, { one: `${n} new card`, other: `${n} new cards` }),
    answered: (said: string) => `${said}. Command Z undoes it.`,
    couldntAnswer: (why: string) => `Couldn't answer: ${why}`,
    undone: (title: string) => `${title} is back`,
    couldntUndo: (why: string) => `Couldn't undo: ${why}`,
    sent: 'Sent',
    shown: (n: number) => plural('en', n, { one: `${n} shown`, other: `${n} shown` }),
  },

  time: {
    /** How long ago, as short as it gets: "now", "4m", "2h", "3d". */
    now: 'now',
    short: {
      seconds: (n: number) => short('en', n, 'second'),
      minutes: (n: number) => short('en', n, 'minute'),
      hours: (n: number) => short('en', n, 'hour'),
      days: (n: number) => short('en', n, 'day'),
    },
    /** In words, for a screen reader: "now", "4 minutes ago", "yesterday". */
    ago: {
      now: ago('en', 0, 'second'),
      minutes: (n: number) => ago('en', n, 'minute'),
      hours: (n: number) => ago('en', n, 'hour'),
      days: (n: number) => ago('en', n, 'day'),
    },
  },

  settings: {
    title: 'Settings',
    search: 'Search',
    searchSettings: 'Search settings',
    noResults: (query: string) => `No settings for ${quoted(query)}.`,
    categories: {
      general: 'General',
      appearance: 'Appearance',
      inbox: 'Inbox',
      agents: 'Agents',
      usage: 'Usage',
      permissions: 'Permissions',
    },
    ...agentSettings,
    scrollbar: 'Scrollbar',
    accessibility: 'Accessibility',
    /** A section's ↺, and what it says under the pointer: "Restore Cards' defaults". */
    restore: (section: string) => `Restore ${section} defaults`,
    /** Each setting: its label, and other words someone would search for it by. */
    hotkey: { label: 'Hotkey', words: 'shortcut keyboard open panel' },
    dockIcon: { label: 'Dock icon', words: 'show hide' },
    menuBarIcon: { label: 'Menu bar icon', words: 'status tray show hide' },
    language: { label: 'Language', words: 'locale translation' },
    system: 'System',
    updates: 'Updates',
    version: (version: string) => `Pico ${version}`,
    versionWords: 'version check update upgrade',
    checkNow: 'Check Now',
    restartToUpdate: 'Restart to Update',
    automaticUpdates: { label: 'Check automatically', words: 'update download background' },
    view: { label: 'View', words: 'spotlight panel window island notch open' },
    views: { spotlight: 'Spotlight', window: 'Window', island: 'Island' },
    mode: { label: 'Mode', words: 'dark light system' },
    modes: { system: 'System', light: 'Light', dark: 'Dark' },
    theme: { label: 'Theme', words: 'colour color palette' },
    font: { label: 'Font', words: 'text size typeface family' },
    fontSize: 'Font size',
    searchFonts: 'Search fonts',
    noFonts: 'No fonts match.',
    island: 'Island',
    islandOpens: { label: 'Opens', words: 'notch hover click pointer' },
    opens: { hover: 'On Hover', click: 'On Click' },
    withoutNotch: { label: 'Without a notch', words: 'island pill screen display external hidden' },
    noNotch: { notch: 'Notch', pill: 'Pill', nothing: 'Nothing' },
    contrast: { label: 'Contrast', words: 'increase high legible readable wcag text' },
    contrasts: { system: 'System', standard: 'Standard', more: 'More' },
    colorVision: {
      label: 'Color blindness',
      words: 'colour color vision blind protanopia deuteranopia tritanopia daltonism red green blue yellow',
    },
    visions: { typical: 'None', 'red-green': 'Red–green', 'blue-yellow': 'Blue–yellow' },
    motion: { label: 'Motion', words: 'reduce animation movement still' },
    motions: { system: 'System', full: 'Full', reduced: 'Reduced' },
    cards: {
      label: 'Cards',
      words:
        'card look design customize arrange order move lines unread dot priority type icon title summary age context project pr issue source people restore default',
    },
    scrollbars: { label: 'Show scrollbars', words: 'scroll bar scrollbars list inbox settings hide show' },
    screenRecording: {
      label: 'Screen Recording',
      words: 'permission privacy allow screenshot screen capture record recording camera',
    },
    microphone: { label: 'Microphone', words: 'permission privacy allow dictation dictate voice speech audio mic' },
    /** What macOS says of a permission. */
    access: { granted: 'Allowed', denied: 'Not allowed', 'not-determined': 'Not asked yet' },
    allow: 'Allow…',
    openSystemSettings: 'Open System Settings',
    undo: { label: 'Time to undo', words: 'take back answer hold undo seconds wait', none: 'None' },
    dictation: { label: 'Dictation', words: 'dictate speech voice microphone whisper transcribe talk', macos: 'macOS' },
    people: { label: 'People', words: 'person avatar picture initials username handle name' },
    peopleStyles: {
      avatar: 'Avatar',
      username: 'Username',
      name: 'Full name',
      'first-name': 'First name',
      'avatar-username': 'Avatar and username',
      'avatar-name': 'Avatar and full name',
      'avatar-first-name': 'Avatar and first name',
    } satisfies Record<PeopleStyle, string>,
    icons: { label: 'Icons', words: 'card type decision note icon symbol restore default' },
    developer: {
      section: 'Developer',
      label: 'Developer mode',
      words: 'developer debug telemetry log logging diagnostics feedback comment id ids',
    },
    snooze: {
      section: 'Snooze',
      label: 'Snooze options',
      /** A control on one option's row, named with the option: "Unit: In 2 hours". */
      of: (control: string, option: string) => `${control}: ${option}`,
      words: 'snooze later remind time minutes hours tomorrow evening next week weekday custom menu restore default',
      /** An option's day, or In (an amount of time). */
      in: 'In',
      today: 'Today',
      tomorrow: 'Tomorrow',
      at: 'at',
      kind: 'When',
      amount: 'How many',
      unit: 'Unit',
      time: 'Time',
      add: 'Add option',
      remove: (name: string) => `Remove ${name}`,
      /** Under an option added or changed: kept, and the list in order. */
      confirm: 'Confirm',
      /** × on an option added and not confirmed. */
      discard: 'Discard',
    },
  },

  updates: {
    notChecked: 'Not checked yet.',
    notPublished: 'Updates start with the first release.',
    checking: 'Checking…',
    upToDate: 'Up to date.',
    /** `ago` as the platform says it: "2h". */
    upToDateAsOf: (ago: string) => `Up to date, as of ${ago} ago.`,
    downloading: (version: string) => `Downloading ${version}…`,
    ready: (version: string) => `${version} is ready: restart to update.`,
    installing: (version: string) => `Installing ${version}…`,
    failed: (why: string) => `Couldn't update: ${why}`,
  },

  designer: {
    /** An extension's part: "CI · Status". */
    extPart: (extension: string, field: string) => `${extension} · ${field}`,
    parts: {
      id: 'Card id',
      unread: 'Unread dot',
      priority: 'Priority',
      type: 'Type icon',
      title: 'Title',
      summary: 'Summary',
      age: 'Age',
      context: 'Context',
      project: 'Project',
      refs: 'PRs and issues',
      source: 'Source',
      people: 'People',
    } satisfies Record<CardPart, string>,
    fillers: { spacer: 'Spacer', space: 'Space' } satisfies Record<Filler, string>,
    addSpacer: 'Add spacer',
    addSpace: 'Add space',
    remove: (part: string) => `Remove ${part}`,
    lines: 'Lines',
    line: (n: number) => `Line ${n}`,
    move: (part: string) => `Move ${part}`,
    moveHint: 'Drag to move, or ↑ ↓',
    show: (part: string) => `Show ${part}`,
    decisionIcon: 'Decision icon',
    noteIcon: 'Note icon',
    icons: 'Icons',
    searchIcons: 'Search icons',
    noIcons: 'No icons match.',
    /** The two cards the preview shows. */
    sample: {
      decision: { title: 'The deploy stopped at a migration', summary: 'Retry it, or roll back?' },
      note: { title: 'PR #518 merged', summary: '12 of 12 checks passed' },
      /** What they're about, and where the decision came from. */
      context: 'Work',
      project: 'platform',
      subproject: 'ingest-api',
      issue: 'Migrations time out',
      pull: 'Retry jobs with backoff',
      jo: 'Jo Baker',
      ana: 'Ana Kovač',
      channel: '#deploys',
      bot: 'deploy-bot',
    },
  },

  /** Each icon a card can have, by what it shows. */
  icons: {
    signpost: 'Signpost',
    'signpost-big': 'Big signpost',
    split: 'Split',
    'git-fork': 'Fork',
    milestone: 'Milestone',
    route: 'Route',
    waypoints: 'Waypoints',
    scale: 'Scale',
    'circle-question-mark': 'Question mark',
    'message-circle-question-mark': 'Question',
    'list-checks': 'Checklist',
    vote: 'Vote',
    gavel: 'Gavel',
    hand: 'Hand',
    target: 'Target',
    compass: 'Compass',
    lightbulb: 'Light bulb',
    shuffle: 'Shuffle',
    'square-check': 'Checked box',
    'thumbs-up': 'Thumbs up',
    'scroll-text': 'Scroll',
    info: 'Info',
    'sticky-note': 'Sticky note',
    'file-text': 'Document',
    'notepad-text': 'Notepad',
    'notebook-pen': 'Notebook',
    newspaper: 'Newspaper',
    'book-open': 'Open book',
    'clipboard-list': 'Clipboard',
    bell: 'Bell',
    megaphone: 'Megaphone',
    'message-square': 'Message',
    mail: 'Mail',
    bookmark: 'Bookmark',
    pin: 'Pin',
    flag: 'Flag',
    eye: 'Eye',
    sparkles: 'Sparkles',
    star: 'Star',
    zap: 'Lightning',
    'circle-alert': 'Alert',
    'circle-dot': 'Dot in a circle',
    circle: 'Circle',
    inbox: 'Inbox',
    flame: 'Flame',
    rocket: 'Rocket',
    hourglass: 'Hourglass',
    feather: 'Feather',
    tag: 'Tag',
    quote: 'Quote',
  } satisfies Record<CardIcon, string>,

  /** Why something couldn't be done, from the hub by its code (the hub's own words for others). */
  hub: {
    blank: 'there was nothing to say',
    not_found: 'that card is gone',
    not_up: 'that card is already answered or snoozed',
    not_held: 'that answer can no longer be taken back',
    not_later: "that card isn't snoozed",
    past: 'that time has passed',
    no_such_option: "that card doesn't have that option",
    store: "the hub couldn't keep it",
    too_big: 'it was too big for the hub',
    unauthorized: "the hub didn't know Pico",
    unreachable: "the hub isn't answering",
    invalid: "the hub couldn't take what was sent",
    internal: 'something went wrong in the hub',
    no_text: "the hub doesn't have that text",
    no_file: "the hub doesn't have that file",
    unknown: "something it names isn't known to the hub",
    over: "it's already over",
    not_failed: 'nothing went wrong with it',
    no_agent: "there's no Claude Code or Codex on this Mac, or Pico can't find them",
    signed_out: "the agent isn't signed in",
  } as Record<string, string>,

  /** What's wrong with your settings or themes, in config.toml's own terms (its names stay as they
   * are: they're what's written in the file). */
  problems: {
    inFile: (file: string, problem: string) => `${file}: ${problem}`,
    notToml: (detail: string) => `it isn't TOML: ${detail}`,
    notKind: (where: string, kind: 'string' | 'boolean' | 'number', value: string) =>
      `${where} should be a ${kind}, not ${value}`,
    notOneOf: (where: string, value: string, values: string[]) =>
      `${where} is ${code(value)}: use ${values.slice(0, -1).join(', ')} or ${values.at(-1)}`,
    noTable: (name: string, tables: string[]) => `there's no [${name}] (there's ${tables.join(', ')})`,
    notTable: (name: string) => `${name} should be a table, [${name}]`,
    noKey: (table: string, key: string, keys: string[]) => `[${table}] has no ${code(key)} (it has ${keys.join(', ')})`,
    notList: (where: string) => `${where} should be a list, as ["priority", "title"]`,
    twice: (where: string, part: string) => `${where} has ${code(part)} twice`,
    needsTitle: (where: string) => `${where} needs "title": a card always shows its title`,
    fontSize: (size: number, min: number, max: number) => `font_size is ${size}: it goes from ${min} to ${max}`,
    noColour: (table: string, key: string) => `[${table}] has no colour ${code(key)}`,
    notColour: (key: string, value: string) => `${key} = ${value} isn't a colour: use #rrggbb or #rrggbbaa`,
    themeKeys: (key: string) => `a theme has base, [dark] and [light], not ${code(key)}`,
    noBase: (name: string) => `no theme ${code(name)} to start from`,
    noTheme: (name: string) => `no theme ${code(name)}: using pico`,
    noFont: (font: string) => `the font ${code(font)} isn't installed: using the system font`,
    noLanguage: (tag: string) => `Pico doesn't speak ${code(tag)} yet`,
    notModifier: (hotkey: string, part: string) =>
      `hotkey ${code(hotkey)} isn't a key: ${code(part)} isn't a modifier (cmd, ctrl, alt, shift)`,
    noKeyNamed: (hotkey: string, key: string) => `hotkey ${code(hotkey)} isn't a key: no key ${code(key)}`,
    needsModifier: (hotkey: string) => `hotkey ${code(hotkey)} needs a modifier (cmd, ctrl, alt or shift)`,
    hotkeyTaken: (hotkey: string) => `hotkey ${code(hotkey)} can't be used`,
    notSnooze: (where: string, value: string) =>
      `${where} is ${code(value)}: write it as ${code('in 15 minutes')}, ${code('today at 18:00')} or ${code('monday at 09:00')}`,
    tooMany: (where: string, most: number) => `${where} has more than ${most}`,
    /** Several at once, one after another. */
    joined: (problems: string[]) => problems.join(' · '),
  },
}
