import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ApiContext } from '../api'
import { Speaking } from '../i18n'
import '../styles.css'
import { Settings } from './Settings'

const root = document.getElementById('root')
if (root) {
  createRoot(root).render(
    <StrictMode>
      <ApiContext value={window.pico}>
        <Speaking>
          <Settings />
        </Speaking>
      </ApiContext>
    </StrictMode>,
  )
}
