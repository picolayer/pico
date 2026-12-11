import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ApiContext } from '../api'
import { Speaking } from '../i18n'
import '../styles.css'
import { Window } from './Window'

const root = document.getElementById('root')
if (root) {
  createRoot(root).render(
    <StrictMode>
      <ApiContext value={window.pico}>
        <Speaking>
          <Window />
        </Speaking>
      </ApiContext>
    </StrictMode>,
  )
}
