export type DesktopBrushType =
  | 'pen'
  | 'highlighter'
  | 'pencil'
  | 'calligraphy'
  | 'marker'
  | 'watercolor'
  | 'crayon'
  | 'dashed'
  | 'glow'

export type DesktopRole = 'toolbar' | 'board' | 'annotation'
export type DesktopMode = 'idle' | 'board' | 'annotation'
export type DesktopTool =
  'select' | 'pen' | 'eraser' | 'pan' | 'text' | 'rectangle' | 'circle' | 'line' | 'arrow'

export interface DesktopCanvasState {
  tool: DesktopTool
  brush: DesktopBrushType
  color: string
  size: number
  canClear: boolean
  canUndo: boolean
  canRedo: boolean
  elementCount: number
  saveStatus: 'idle' | 'saving' | 'saved' | 'error'
}

export interface DesktopDisplay {
  id: number
  label: string
  primary: boolean
  selected: boolean
  scale: number
}

export interface DesktopState extends DesktopCanvasState {
  mode: DesktopMode
  expanded: boolean
  passthrough: boolean
  shortcutAvailable: boolean
  displays: DesktopDisplay[]
  activeDisplayId: number | null
}

export type DesktopCommand =
  | 'expand'
  | 'collapse'
  | 'board'
  | 'annotation'
  | 'passthrough'
  | 'quit'
  | { type: 'displays'; ids: number[] }

export type DesktopPanel = 'templates' | 'layers' | 'input'

export type DesktopToolbarCommand =
  | { type: 'tool'; tool: DesktopTool }
  | { type: 'brush'; brush: DesktopBrushType }
  | { type: 'color'; color: string }
  | { type: 'size'; size: number }
  | { type: 'undo' | 'redo' | 'clear' | 'mindmap' | 'arrange' | 'export' | DesktopPanel }

export type DesktopCanvasCommand = DesktopToolbarCommand | { type: 'flush'; requestId: number }

export interface DesktopBridge {
  readonly role: DesktopRole
  getState(): Promise<DesktopState>
  command(command: DesktopCommand): Promise<void>
  canvasCommand(
    command: DesktopToolbarCommand,
    mode: DesktopMode,
    displayId: number | null
  ): Promise<void>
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
