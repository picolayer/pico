// Each window's page: its root drawn with the app's API, its language and developer mode.

import { type ReactNode, StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ApiContext } from './api'
import { Developing } from './developer'
import { Speaking } from './i18n'
import './styles.css'

export function mount(page: ReactNode): void {
  const root = document.getElementById('root')
  if (!root) return
  createRoot(root).render(
    <StrictMode>
      <ApiContext value={window.pico}>
        <Speaking>
          <Developing>{page}</Developing>
        </Speaking>
      </ApiContext>
    </StrictMode>,
  )
}
