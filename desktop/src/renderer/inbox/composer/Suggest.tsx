// `@` and a name in the prompt suggests who you mean and files named so, as you type: people Pico
// knows first, then files in your home folder (newest first). ↑ and ↓ pick one, Tab or Return takes
// it, Esc leaves what you typed. Beside the list, the one picked close up: a person's card, or a
// picture of the file. A person taken is a mention in what you say; a file, attached.

import { useLexicalComposerContext } from '@lexical/react/LexicalComposerContext'
import { LexicalTypeaheadMenuPlugin, MenuOption, type MenuTextMatch } from '@lexical/react/LexicalTypeaheadMenuPlugin'
import { $createTextNode, type TextNode } from 'lexical'
import { useContext, useEffect, useMemo, useState } from 'react'
import { createPortal } from 'react-dom'
import type { FoundFile, Upload } from '../../../shared/api'
import type { Entity, EntityOf } from '../../../shared/protocol'
import { ago } from '../../../shared/time'
import { useApi } from '../../api'
import { useT } from '../../i18n'
import { Initials, PeopleContext, PersonPeek } from '../People'
import { $createMentionNode, KindIcon, useThumbnail } from './nodes'
import { useNow } from '../../clock'

type Person = EntityOf<'person'>

/** At most how many people `@` suggests. */
const PEOPLE = 5

class Choice extends MenuOption {
  constructor(readonly of: { person: Person } | { file: FoundFile }) {
    super('person' in of ? of.person.key : `file:${of.file.path}`)
  }
}

/** `@` and what follows it, ending at the caret: after a space or at the start, a name of up to two
 * words (a space may follow the first). */
const AT = /(^|\s)(@((?:[^\s@]+(?: [^\s@]*)?)?))$/

export function atQuery(text: string): MenuTextMatch | null {
  const m = AT.exec(text)
  if (!m) return null
  return { leadOffset: m.index + m[1].length, matchingString: m[3], replaceableString: m[2] }
}

/** `s` without case or accents, for matching. */
const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()

/** People whose names (or handles) have words starting with each word of `query`. */
export function peopleFor(people: Person[], query: string): Person[] {
  const words = fold(query).split(/\s+/).filter(Boolean)
  return people
    .filter((p) => {
      const theirs = fold(`${p.name} ${p.handle ?? ''}`).split(/[\s._-]+/)
      return words.every((w) => theirs.some((x) => x.startsWith(w)))
    })
    .slice(0, PEOPLE)
}

export function Suggest(props: {
  entities: Map<string, Entity>
  onAttach: (uploads: Upload[]) => void
  onOpenChange: (open: boolean) => void
}) {
  const [editor] = useLexicalComposerContext()
  const api = useApi()
  // Where the list goes: the editor makes it a list named "Typeahead menu", in English, around the
  // list that is one (Suggestions'); here it's only where the list is.
  const [parent, setParent] = useState<HTMLDivElement | null>(null)
  useEffect(() => {
    if (!parent) return
    const fix = () => {
      for (const el of parent.querySelectorAll('.suggest-anchor')) {
        if (el.getAttribute('role') !== 'presentation') el.setAttribute('role', 'presentation')
        if (el.hasAttribute('aria-label')) el.removeAttribute('aria-label')
      }
    }
    fix()
    const watch = new MutationObserver(fix)
    watch.observe(parent, { subtree: true, childList: true, attributes: true, attributeFilter: ['role', 'aria-label'] })
    return () => watch.disconnect()
  }, [parent])
  const [query, setQuery] = useState<string | null>(null)
  const [files, setFiles] = useState<{ query: string; found: FoundFile[] }>({ query: '', found: [] })
  const people = useMemo(
    () => [...props.entities.values()].filter((e): e is Person => e.type === 'person'),
    [props.entities],
  )
  // Files, once you pause: Spotlight is asked at most every 150 ms.
  useEffect(() => {
    if (query === null || query.trim().length < 2) return
    let current = true
    const timer = setTimeout(
      () => void api.findFiles(query).then((found) => current && setFiles({ query, found })),
      150,
    )
    return () => {
      current = false
      clearTimeout(timer)
    }
  }, [api, query])
  const options = useMemo(() => {
    if (query === null) return []
    const found = files.query === query ? files.found : []
    return [
      ...peopleFor(people, query).map((person) => new Choice({ person })),
      ...found.slice(0, 5).map((file) => new Choice({ file })),
    ]
  }, [people, files, query])

  const take = (choice: Choice, typed: TextNode | null, close: () => void) => {
    editor.update(() => {
      if ('person' in choice.of) {
        const mention = $createMentionNode(choice.of.person.key, choice.of.person.name)
        const space = $createTextNode(' ')
        if (typed) typed.replace(mention)
        mention.insertAfter(space)
        space.select()
      } else {
        typed?.remove()
      }
      close()
    })
    if ('file' in choice.of) props.onAttach([{ path: choice.of.file.path }])
  }

  return (
    <>
      <div ref={setParent} className="suggest-parent" />
      {parent && (
        <LexicalTypeaheadMenuPlugin<Choice>
          parent={parent}
          triggerFn={atQuery}
          onQueryChange={setQuery}
          options={options}
          onSelectOption={take}
          onOpen={() => props.onOpenChange(true)}
          onClose={() => props.onOpenChange(false)}
          anchorClassName="suggest-anchor"
          menuRenderFn={(anchor, { selectedIndex, selectOptionAndCleanUp, setHighlightedIndex, options: shown }) =>
            anchor.current && shown.length > 0
              ? createPortal(
                  <Suggestions
                    options={shown}
                    picked={selectedIndex}
                    onPick={setHighlightedIndex}
                    onTake={selectOptionAndCleanUp}
                  />,
                  anchor.current,
                )
              : null
          }
        />
      )}
    </>
  )
}

function Suggestions(props: {
  options: Choice[]
  picked: number | null
  onPick: (i: number) => void
  onTake: (c: Choice) => void
}) {
  const t = useT()
  const showPerson = useContext(PeopleContext)
  const picked = props.picked === null ? undefined : props.options[props.picked]
  return (
    <div className="suggest" data-testid="suggestions">
      <ul className="suggest-list" role="listbox" aria-label={t.prompt.suggestions}>
        {props.options.map((o, i) => (
          <li
            key={o.key}
            ref={o.setRefElement}
            role="option"
            aria-selected={i === props.picked}
            className={i === props.picked ? 'suggestion picked' : 'suggestion'}
            data-testid="suggestion"
            onMouseEnter={() => props.onPick(i)}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => props.onTake(o)}
          >
            {'person' in o.of ? (
              <>
                <Initials person={o.of.person} />
                <span className="suggestion-name">{o.of.person.name}</span>
                {o.of.person.title && <span className="dim suggestion-more">{o.of.person.title}</span>}
              </>
            ) : (
              <>
                <KindIcon type="" name={o.of.file.name} />
                <span className="suggestion-name">{o.of.file.name}</span>
                <span className="dim suggestion-more">{folderOf(o.of.file.path)}</span>
              </>
            )}
          </li>
        ))}
      </ul>
      {picked && (
        <div className="suggest-peek preview" data-testid="suggestion-peek">
          {'person' in picked.of ? (
            <PersonPeek person={picked.of.person} onMore={(key) => showPerson?.(key)} />
          ) : (
            <FilePeek file={picked.of.file} />
          )}
        </div>
      )}
    </div>
  )
}

/** Where a file is, from the home folder (`~/Documents/Taxes`). */
function folderOf(path: string): string {
  const folder = path.slice(0, path.lastIndexOf('/'))
  return folder.replace(/^\/Users\/[^/]+/, '~')
}

/** A file found, close up: a picture of it, its name, where it is, its size and when it changed. */
function FilePeek(props: { file: FoundFile }) {
  const t = useT()
  const now = useNow()
  const picture = useThumbnail(props.file.path, 160)
  return (
    <div className="file-peek">
      {picture ? (
        <img className="file-picture" src={picture} alt="" />
      ) : (
        <KindIcon type="" name={props.file.name} size={40} />
      )}
      <div className="peek-title" dir="auto">
        {props.file.name}
      </div>
      <div className="dim">{folderOf(props.file.path)}</div>
      <div className="dim">
        {t.prompt.fileSize(props.file.bytes)} · {ago(t, props.file.modified, now)}
      </div>
    </div>
  )
}
