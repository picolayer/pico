// The popups over the prompt's own chips (Previews.tsx shows them, as it does a card's): a file
// attached, close up (a picture of it, or the start of a long paste), and a link's page (its icon,
// title, site and what it says of itself).

import { useT } from '../../i18n'
import { LinkOut } from '../LinkOut'
import { KindIcon, hostOf } from './nodes'
import { useAttaching } from './uploads'
import { useLinkPreview } from './links'

export function UploadPeek(props: { id: string }) {
  const t = useT()
  const a = useAttaching(props.id)
  if (!a) return null
  return (
    <div className="file-peek" data-testid="attachment-peek">
      {a.picture ? (
        <img className="file-picture" src={a.picture} alt="" />
      ) : a.text === null ? (
        <KindIcon type={a.type} name={a.name} size={40} />
      ) : null}
      <div className="peek-title" dir="auto">
        {a.name}
      </div>
      {a.text !== null && (
        <>
          <div className="dim">{t.prompt.lines(a.text.split('\n').length)}</div>
          <pre className="pasted" dir="auto">
            {a.text.slice(0, 600)}
          </pre>
        </>
      )}
      {a.file && <div className="dim">{t.prompt.fileSize(a.file.bytes)}</div>}
      {a.state === 'failed' && <div className="bad">{t.prompt.couldntAttach(a.name)}</div>}
    </div>
  )
}

export function LinkPeek(props: { url: string }) {
  const page = useLinkPreview(props.url)
  return (
    <div className="link-peek" data-testid="link-peek">
      <div className="link-site dim">
        {page?.icon && <img className="chip-icon" src={page.icon} alt="" />}
        {page?.site ?? hostOf(props.url)}
      </div>
      <div className="peek-title" dir="auto">
        <LinkOut url={props.url}>{page?.title ?? props.url}</LinkOut>
      </div>
      {page?.description && (
        <p className="dim link-description" dir="auto">
          {page.description}
        </p>
      )}
    </div>
  )
}
