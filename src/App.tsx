import { useCallback, useRef, useState } from 'react'
import { Canvas } from './components/canvas'
import { Toolbar } from './components/toolbar'
import LayersPanel from './components/layers/LayersPanel'
import { ToastContainer } from './components/toast'
import { ConfirmModal } from './components/confirm-modal'
import { useAppStore } from './store/appStore'
import {
  KeyboardShortcutsHelp,
  KeyboardShortcutSettings,
} from './components/keyboard-shortcuts-help'
import { LoadingScreen } from './components/loading-screen'
import { AppStatusBar } from './components/app/AppStatusBar'
import { useAppLifecycle } from './components/app/useAppLifecycle'
import { useMermaidPaste } from './components/app/useMermaidPaste'
import FirstUseNotice from './components/app/FirstUseNotice'
import { DesktopBoardHeader } from './components/desktop/FloatingToolbar'
import { useDesktopCanvas } from './components/desktop/useDesktopCanvas'
import MindmapTools from './components/mindmap/MindmapTools'

export default function App() {
  const mainContentRef = useRef<HTMLElement>(null)
  const loaded = useAppStore((state) => state.loaded)
  const bgColor = useAppStore((state) => state.bgColor)
  const [shortcutsOpen, setShortcutsOpen] = useState(false)
  const [shortcutSettingsOpen, setShortcutSettingsOpen] = useState(false)
  const handleShortcutsToggle = useCallback(() => setShortcutsOpen((open) => !open), [])
  const handleShortcutsClose = useCallback(() => setShortcutsOpen(false), [])
  const { canInstall, installApp } = useAppLifecycle(handleShortcutsToggle)
  useMermaidPaste()
  useDesktopCanvas()
  const desktopRole = window.mindnotesDesktop?.role
  const annotation = desktopRole === 'annotation'

  if (!loaded) {
    return <LoadingScreen />
  }

  return (
    <>
      {/* Skip-to-content link for screen readers */}
      <a
        href="#main-canvas"
        className="skip-to-content"
        onClick={(e) => {
          e.preventDefault()
          const canvas = document.getElementById('main-canvas')
          if (canvas instanceof HTMLElement) {
            canvas.focus()
          } else {
            mainContentRef.current?.focus()
          }
        }}
      >
        跳到画布
      </a>
      <div
        className={`app-shell ${desktopRole === 'board' ? 'desktop-board' : ''}`}
        style={{ background: annotation ? 'transparent' : bgColor }}
      >
        <main
          ref={mainContentRef}
          tabIndex={-1}
          className="workspace-main"
          aria-labelledby="workspace-title"
        >
          <h1 id="workspace-title" className="sr-only">
            MindNotes Pro 画板
          </h1>
          {desktopRole === 'board' && <DesktopBoardHeader />}
          <Canvas transparent={annotation} />
          {!annotation && <Toolbar canInstall={canInstall} onInstall={() => void installApp()} />}
          {!annotation && <MindmapTools />}
          {!annotation && (
            <div className="layers-dock">
              <LayersPanel />
            </div>
          )}
          <ToastContainer />
          <ConfirmModal />
          {!annotation && <AppStatusBar onOpenShortcuts={() => setShortcutsOpen(true)} />}
          {!annotation && <FirstUseNotice />}

          <KeyboardShortcutsHelp
            open={shortcutsOpen}
            onClose={handleShortcutsClose}
            onCustomize={() => {
              setShortcutsOpen(false)
              setShortcutSettingsOpen(true)
            }}
          />
          <KeyboardShortcutSettings
            open={shortcutSettingsOpen}
            onClose={() => setShortcutSettingsOpen(false)}
          />
        </main>
      </div>
    </>
  )
}
