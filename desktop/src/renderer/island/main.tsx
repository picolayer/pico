import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ApiContext } from '../api'
import { Developing } from '../developer'
import { Speaking } from '../i18n'
import '../styles.css'
import { Island } from './Island'

const root = document.getElementById('root')
if (root) {
  createRoot(root).render(
    <StrictMode>
      <ApiContext value={window.pico}>
        <Speaking>
          <Developing>
            <Island />
          </Developing>
        </Speaking>
      </ApiContext>
    </StrictMode>,
  )
}
