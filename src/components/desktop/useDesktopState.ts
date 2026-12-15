import { useEffect, useState } from 'react'
import type { DesktopState } from '../../application/ports/desktopBridge'

const INITIAL_STATE: DesktopState = {
  mode: 'idle',
  expanded: false,
  passthrough: false,
  shortcutAvailable: true,
  tool: 'pen',
  brush: 'pen',
  color: '#e5484d',
  size: 4,
  canClear: false,
  canUndo: false,
  canRedo: false,
  elementCount: 0,
  saveStatus: 'idle',
  displays: [],
  activeDisplayId: null,
}

export function useDesktopState() {
  const [state, setState] = useState(INITIAL_STATE)
  useEffect(() => {
    const bridge = window.mindnotesDesktop
    if (!bridge) return
    let active = true
    let receivedEvent = false
    const unsubscribe = bridge.onState((next) => {
      receivedEvent = true
      if (active) setState(next)
    })
    void bridge.getState().then((next) => {
      if (active && !receivedEvent && next) setState(next)
    })
    return () => {
      active = false
      unsubscribe()
    }
  }, [])
  return state
}
