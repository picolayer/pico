// Settings → General → Developer: developer mode, said in a line, and while it's on where its
// telemetry and feedback are (shared/developer.ts).

import type { Setting } from '../../shared/edit'
import { DEVELOPER_FILES } from '../../shared/developer'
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
      <div className="setting developer-setting">
        <div>
          <div className="label" id="setting-developer-mode">
            {t.settings.developer.label}
          </div>
          <p className="setting-hint">{t.developer.hint}</p>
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
          <div className="setting developer-setting">
            <div>
              <div className="label" id="setting-telemetry">
                {t.developer.telemetry}
              </div>
              <p className="setting-hint">
                {t.developer.telemetryHint}: <code translate="no">{DEVELOPER_FILES.telemetry}</code>
              </p>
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
          <div className="setting developer-setting">
            <div>
              <div className="label" id="setting-feedback">
                {t.developer.feedback}
              </div>
              <p className="setting-hint" data-testid="feedback-count">
                {t.developer.feedbackHint(dev.feedback.length)}: <code translate="no">{DEVELOPER_FILES.feedback}</code>
              </p>
            </div>
            <div className="control">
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
