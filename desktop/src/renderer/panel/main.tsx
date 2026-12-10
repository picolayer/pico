import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { ApiContext } from '../api'
import '../styles.css'
import { Panel } from './Panel'

const root = document.getElementById('root')
if (root) {
  createRoot(root).render(
    <StrictMode>
      <ApiContext value={window.pico}>
        <Panel />
      </ApiContext>
    </StrictMode>,
  )
}
