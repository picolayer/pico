// Settings → General → Developer: developer mode, and while it's on its telemetry and feedback, each
// a click from the Finder (shared/developer.ts; README → Developer mode says what's in them).

import type { Setting } from '../../shared/edit'
import { Button } from '@/components/ui/button'
import { Switch } from '@/components/ui/switch'
import { useApi } from '../api'
import { useDeveloper } from '../developer'
import { useT } from '../i18n'

export function DeveloperSettings(props: { enabled: boolean; write: (s: Setting) => void }) {
  const t = useT()
  const api = useApi()
  const dev = useDeveloper()
  return (
    <>
      <div className="setting">
        <div className="label" id="setting-developer-mode">
          {t.settings.developer.label}
        </div>
        <div className="control">
          <Switch
            data-testid="developer-mode"
            aria-labelledby="setting-developer-mode"
            checked={props.enabled}
            onCheckedChange={(value) => props.write({ kind: 'developerMode', value })}
          />
        </div>
      </div>
      {props.enabled && (
        <>
          <div className="setting">
            <div className="label" id="setting-telemetry">
              {t.developer.telemetry}
            </div>
            <div className="control">
              <Button
                variant="outline"
                data-testid="show-telemetry"
                aria-describedby="setting-telemetry"
                onClick={() => api.showDeveloperFile('telemetry')}
              >
                {t.developer.showInFinder}
              </Button>
            </div>
          </div>
          <div className="setting">
            <div className="label" id="setting-feedback">
              {t.developer.feedback}
            </div>
            <div className="control gap-3">
              <span className="status" data-testid="feedback-count">
                {t.developer.comments(dev.feedback.length)}
              </span>
              <Button
                variant="outline"
                data-testid="show-feedback"
                aria-describedby="setting-feedback"
                onClick={() => api.showDeveloperFile('feedback')}
              >
                {t.developer.showInFinder}
              </Button>
            </div>
          </div>
        </>
      )}
    </>
  )
}
