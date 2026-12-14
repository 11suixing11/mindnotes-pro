import { act, renderHook, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { DesktopBridge, DesktopCanvasCommand } from '../../application/ports/desktopBridge'
import { useAppStore } from '../../store/appStore'
import * as saveManager from '../../store/saveManager'
import { useDesktopCanvas } from './useDesktopCanvas'

describe('desktop checkpoints', () => {
  let deliver: (command: DesktopCanvasCommand) => void
  const completeFlush = vi.fn()
  const saveNow = vi.fn<() => Promise<boolean>>()
  const originalSave = useAppStore.getState().saveNow

  beforeEach(() => {
    const bridge: DesktopBridge = {
      role: 'board',
      command: vi.fn(),
      canvasCommand: vi.fn(),
      getState: vi.fn(),
      onState: vi.fn(),
      onCanvasCommand: (listener) => {
        deliver = listener
        return vi.fn()
      },
      publishCanvasState: vi.fn(),
      completeFlush,
    }
    vi.stubGlobal('mindnotesDesktop', bridge)
    useAppStore.setState({ currentDocId: 'board', loaded: true, saveNow })
    renderHook(() => useDesktopCanvas(() => true))
  })

  afterEach(() => {
    useAppStore.setState({ currentDocId: null, saveNow: originalSave })
    saveManager.resetSaveCache()
    vi.restoreAllMocks()
    vi.clearAllMocks()
    vi.unstubAllGlobals()
  })

  it('collapses only when no local handler consumed Escape', async () => {
    const command = window.mindnotesDesktop!.command
    window.addEventListener('keydown', (event) => event.preventDefault(), { once: true })
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true }))
    await Promise.resolve()
    expect(command).not.toHaveBeenCalled()
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', cancelable: true }))
    await Promise.resolve()
    expect(command).toHaveBeenCalledWith('collapse')
  })

  it.each([
    [true, false, true],
    [false, true, true],
    [false, false, false],
  ])('reports database=%s, journal=%s as saved=%s', async (database, journal, expected) => {
    vi.spyOn(saveManager, 'saveRecoveryDraftNow').mockReturnValue(journal)
    saveNow.mockResolvedValue(database)
    deliver({ type: 'flush', requestId: 12 })
    await waitFor(() => expect(completeFlush).toHaveBeenCalledWith(12, expected))
    expect(saveNow).toHaveBeenCalledTimes(1)
  })

  it('rejects a checkpoint when the board changes during the database write', async () => {
    vi.spyOn(saveManager, 'saveRecoveryDraftNow').mockReturnValue(true)
    saveNow.mockResolvedValue(true)
    act(() => {
      deliver({ type: 'flush', requestId: 13 })
      saveManager.incrementSaveGeneration()
    })
    await waitFor(() => expect(completeFlush).toHaveBeenCalledWith(13, false))
  })

  it('does not acknowledge a rejected write as successful', async () => {
    vi.spyOn(saveManager, 'saveRecoveryDraftNow').mockReturnValue(false)
    saveNow.mockRejectedValue(new Error('storage unavailable'))
    deliver({ type: 'flush', requestId: 14 })
    await waitFor(() => expect(completeFlush).toHaveBeenCalledWith(14, false))
  })
})
