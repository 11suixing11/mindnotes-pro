import React from 'react'
import ReactDOM from 'react-dom/client'
import AppWrapper from './AppWrapper.tsx'
import { setupServiceWorkerUpdates } from './serviceWorkerRegistration'
import './index.css'
import './components/desktop/desktop.css'
import FloatingToolbar from './components/desktop/FloatingToolbar'

const desktopRole = window.mindnotesDesktop?.role
if (desktopRole) document.documentElement.dataset.desktopRole = desktopRole

const root = document.getElementById('root')
if (!root) throw new Error('Root element not found')
ReactDOM.createRoot(root).render(
  <React.StrictMode>
    {desktopRole === 'toolbar' ? <FloatingToolbar /> : <AppWrapper />}
  </React.StrictMode>
)

setupServiceWorkerUpdates()
