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
import MindmapTools from './components/mindmap/MindmapTools'
import ExportMenu from './components/export-menu/ExportMenu'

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
  const desktopRole = window.mindnotesDesktop?.role
  const annotation = desktopRole === 'annotation'
  const desktopBoard = desktopRole === 'board'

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
        className={`app-shell ${desktopBoard ? 'desktop-board' : ''}`}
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
          {desktopBoard && <DesktopBoardHeader />}
          <Canvas transparent={annotation} minimalChrome={desktopBoard} />
          {desktopRole ? (
            <ExportMenu showTrigger={false} />
          ) : (
            <Toolbar canInstall={canInstall} onInstall={() => void installApp()} />
          )}
          {!annotation && <MindmapTools visible={!desktopBoard} />}
          {!desktopRole && (
            <div className="layers-dock">
              <LayersPanel />
            </div>
          )}
          <ToastContainer />
          <ConfirmModal />
          {!desktopRole && (
            <>
              <AppStatusBar onOpenShortcuts={() => setShortcutsOpen(true)} />
              <FirstUseNotice />
            </>
          )}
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
