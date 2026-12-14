export type DesktopRole = 'toolbar' | 'board' | 'annotation'
export type DesktopMode = 'idle' | 'board' | 'annotation'
export type DesktopTool =
  'select' | 'pen' | 'eraser' | 'pan' | 'text' | 'rectangle' | 'circle' | 'line' | 'arrow'

export interface DesktopCanvasState {
  tool: DesktopTool
  color: string
  size: number
  canUndo: boolean
  canRedo: boolean
  elementCount: number
  saveStatus: 'idle' | 'saving' | 'saved' | 'error'
}

export interface DesktopState extends DesktopCanvasState {
  mode: DesktopMode
  expanded: boolean
  passthrough: boolean
  shortcutAvailable: boolean
}

export type DesktopCommand = 'expand' | 'collapse' | 'board' | 'annotation' | 'passthrough' | 'quit'

export type DesktopToolbarCommand =
  | { type: 'tool'; tool: DesktopTool }
  | { type: 'color'; color: string }
  | { type: 'size'; size: number }
  | { type: 'undo' | 'redo' | 'clear' | 'mindmap' | 'export' }

export type DesktopCanvasCommand = DesktopToolbarCommand | { type: 'flush'; requestId: number }

export interface DesktopBridge {
  readonly role: DesktopRole
  getState(): Promise<DesktopState>
  command(command: DesktopCommand): Promise<void>
  canvasCommand(command: DesktopToolbarCommand, mode: DesktopMode): Promise<void>
  publishCanvasState(state: DesktopCanvasState): void
  completeFlush(requestId: number, saved: boolean): void
  onState(listener: (state: DesktopState) => void): () => void
  onCanvasCommand(listener: (command: DesktopCanvasCommand) => void): () => void
}

declare global {
  interface Window {
    mindnotesDesktop?: DesktopBridge
  }
}
