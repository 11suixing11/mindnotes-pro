import { useEffect, useState } from 'react'
import type { DesktopPanel } from '../../application/ports/desktopBridge'
import { createOpenFileEvent } from '../../appEvents'
import { useAppStore } from '../../store/appStore'
import { backgroundNeedsReset } from '../../store/slices/documentWorkspace'
import { getSaveGeneration, saveRecoveryDraftNow } from '../../store/saveManager'
import { useViewStore } from '../../store/useViewStore'
import { useConfirm } from '../confirm-modal/useConfirm'
import { requestClearCanvas } from '../confirm-modal/requestClearCanvas'
import { arrangeMindmap, createMindmap } from '../mindmap/mindmapActions'

async function saveCheckpoint(): Promise<boolean> {
  const { currentDocId, saveNow } = useAppStore.getState()
  if (!currentDocId) return false
  const generation = getSaveGeneration(currentDocId)
  const recoverySaved = saveRecoveryDraftNow()
  const saved = await saveNow()
  if (
    useAppStore.getState().currentDocId !== currentDocId ||
    getSaveGeneration(currentDocId) !== generation
  )
    return false
  return saved || recoverySaved || saveRecoveryDraftNow()
}

export function useDesktopCanvas(commitCurrentTextEdit: () => boolean) {
  const [panel, setPanel] = useState<DesktopPanel | null>(null)
  const confirm = useConfirm()
  const loaded = useAppStore((state) => state.loaded)
  useEffect(() => {
    const bridge = window.mindnotesDesktop
    if (!bridge || bridge.role === 'toolbar' || !loaded) return
    if (bridge.role === 'annotation') {
      useAppStore.getState().setColor('#e5484d')
      useViewStore.getState().resetView()
    }
    const publish = () => {
      const state = useAppStore.getState()
      bridge.publishCanvasState({
        tool: state.tool,
        brush: state.brush,
        color: state.color,
        size: state.size,
        canClear: state.elements.length > 0 || backgroundNeedsReset(state),
        canUndo: state.undoStack.length > 0,
        canRedo: state.redoStack.length > 0,
        elementCount: state.elements.length,
        saveStatus: state.saveStatus,
      })
    }
    let previous = ''
    const unsubscribeStore = useAppStore.subscribe((state) => {
      const signature = JSON.stringify([
        state.tool,
        state.brush,
        state.color,
        state.size,
        backgroundNeedsReset(state),
        state.undoStack.length,
        state.redoStack.length,
        state.elements.length,
        state.saveStatus,
      ])
      if (signature === previous) return
      previous = signature
      publish()
    })
    const unsubscribe = bridge.onCanvasCommand((command) => {
      if (useAppStore.getState().activeTextEditingId && !commitCurrentTextEdit()) {
        if (command.type === 'flush') bridge.completeFlush(command.requestId, false)
        return
      }
      const store = useAppStore.getState()
      if (command.type === 'flush') {
        void saveCheckpoint().then(
          (saved) => bridge.completeFlush(command.requestId, saved),
          () => bridge.completeFlush(command.requestId, false)
        )
      } else if (command.type === 'tool') store.setTool(command.tool)
      else if (command.type === 'brush') {
        store.setTool('pen')
        store.setBrush(command.brush)
      } else if (command.type === 'color') store.applyStyle({ color: command.color })
      else if (command.type === 'size') store.applyStyle({ size: command.size })
      else if (command.type === 'undo') store.undo()
      else if (command.type === 'redo') store.redo()
      else if (command.type === 'mindmap') createMindmap()
      else if (command.type === 'arrange') arrangeMindmap()
      else if (
        command.type === 'templates' ||
        command.type === 'layers' ||
        command.type === 'input'
      ) {
        setPanel(command.type)
        return
      } else if (command.type === 'export') {
        window.focus()
        window.dispatchEvent(createOpenFileEvent())
      } else if (command.type === 'clear') {
        window.focus()
        void requestClearCanvas(store.elements.length, confirm, store.clearAll)
      }
      if (command.type !== 'export' && command.type !== 'clear' && command.type !== 'flush')
        document.getElementById('main-canvas')?.focus()
    })
    publish()
    const handleKey = (event: KeyboardEvent) => {
      if (
        event.key !== 'Escape' ||
        document.querySelector('[role="dialog"]') ||
        useAppStore.getState().activeTextEditingId
      )
        return
      queueMicrotask(() => {
        if (!event.defaultPrevented && !document.querySelector('[role="dialog"]'))
          void bridge.command('collapse')
      })
    }
    window.addEventListener('keydown', handleKey)
    return () => {
      unsubscribe()
      unsubscribeStore()
      window.removeEventListener('keydown', handleKey)
    }
  }, [commitCurrentTextEdit, confirm, loaded])
  return { panel, closePanel: () => setPanel(null) }
}
