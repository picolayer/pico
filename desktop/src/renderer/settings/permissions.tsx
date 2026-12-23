// Settings → Permissions: what macOS allows Pico.

import { CircleAlert, CircleCheck } from 'lucide-react'
import { useMemo } from 'react'
import { type Access, PRIVACIES, type Privacy } from '../../shared/api'
import { useApi } from '../api'
import { useT } from '../i18n'
import { type Entry, useWords } from './entry'
import { usePermissions } from './hooks'
import { Button } from '@/components/ui/button'

/** A permission as macOS says it is, and the way to change it: macOS asked, the first time; then
 * System Settings. */
function Permission(props: { what: Privacy; access: Access | undefined; onAsk: () => void }) {
  const api = useApi()
  const t = useT()
  const st = t.settings
  if (!props.access) return null
  return (
    <>
      <span className="status permission" data-testid={`permission-${props.what}`} data-access={props.access}>
        {props.access === 'granted' ? <CircleCheck size={14} /> : <CircleAlert size={14} />}
        {st.access[props.access]}
      </span>
      {props.access === 'not-determined' ? (
        <Button
          variant="outline"
          id={`allow-${props.what}`}
          data-testid={`allow-${props.what}`}
          aria-labelledby={`allow-${props.what} setting-permission-${props.what}`}
          onClick={props.onAsk}
        >
          {st.allow}
        </Button>
      ) : (
        <Button
          variant="outline"
          id={`privacy-${props.what}`}
          data-testid={`privacy-${props.what}`}
          aria-labelledby={`privacy-${props.what} setting-permission-${props.what}`}
          onClick={() => api.openPrivacy(props.what)}
        >
          {st.openSystemSettings}
        </Button>
      )}
    </>
  )
}

export function useMacPermissions(): Entry[] {
  const t = useT()
  const words = useWords()
  const [permissions, askPermission] = usePermissions()
  return useMemo(() => {
    const st = t.settings
    return PRIVACIES.map((what): Entry => ({
      category: 'permissions',
      section: null,
      label: what === 'screen' ? st.screenRecording.label : st.microphone.label,
      id: `permission-${what}`,
      words: words(what === 'screen' ? 'screenRecording' : 'microphone'),
      control: <Permission what={what} access={permissions?.[what]} onAsk={() => askPermission(what)} />,
    }))
  }, [t, words, permissions, askPermission])
}
