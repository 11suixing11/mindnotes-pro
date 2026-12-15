import {
  app,
  BrowserWindow,
  dialog,
  globalShortcut,
  ipcMain,
  Menu,
  nativeImage,
  screen,
  shell,
  Tray,
  type Display,
  type Rectangle,
} from 'electron'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import type {
  DesktopCanvasCommand,
  DesktopCanvasState,
  DesktopCommand,
  DesktopMode,
  DesktopRole,
  DesktopState,
  DesktopToolbarCommand,
} from '../src/application/ports/desktopBridge.js'
import {
  assignDisplays,
  boardBounds,
  connectedSlots,
  describeDisplays,
  validSelection,
  windowsAnnotationBounds,
  type DisplaySlots,
} from './displays.mjs'

const currentDirectory = path.dirname(fileURLToPath(import.meta.url))
const testProfile = process.argv.find((argument) => argument.startsWith('--mindnotes-test-data='))
if (!app.isPackaged && testProfile)
  app.setPath('userData', path.resolve(testProfile.slice('--mindnotes-test-data='.length)))

type Workspace = Exclude<DesktopMode, 'idle'>

interface CanvasWindow {
  window: BrowserWindow
  mode: Workspace
  slot: number
  navigating: boolean
  snapshot?: DesktopCanvasState
  queue: DesktopCanvasCommand[]
}

let toolbar: BrowserWindow | null = null
const canvases: CanvasWindow[] = []
let displays: Display[] = []
const defaultCanvasState: DesktopCanvasState = {
  tool: 'pen',
  brush: 'pen',
  color: '#e5484d',
  size: 4,
  canClear: false,
  canUndo: false,
  canRedo: false,
  elementCount: 0,
  saveStatus: 'idle',
}
let state: DesktopState = {
  ...defaultCanvasState,
  mode: 'idle',
  expanded: false,
  passthrough: false,
  shortcutAvailable: false,
  displays: [],
  activeDisplayId: null,
}
let tray: Tray | null = null
let quitting = false
let quitRequested = false
let lastMode: Workspace = 'board'
let slots: DisplaySlots = []
let recoveryAssignment: DisplaySlots | null = null
let flushSequence = 0
let desktopOperations = Promise.resolve()
const pendingFlushes = new Map<number, { senderId: number; resolve: (saved: boolean) => void }>()

function enqueue(operation: () => Promise<void>): Promise<void> {
  const pending = desktopOperations.then(operation)
  desktopOperations = pending.catch((error) => console.error('[desktop]', error))
  return pending
}

function refreshDisplayState(next: DisplaySlots = slots): void {
  displays = screen.getAllDisplays()
  const primaryId = screen.getPrimaryDisplay().id
  slots = connectedSlots(next, displays, primaryId)
  const activeDisplayId =
    state.activeDisplayId !== null && slots.includes(state.activeDisplayId)
      ? state.activeDisplayId
      : (slots.find((id) => id !== null) ?? primaryId)
  state = {
    ...state,
    displays: describeDisplays(displays, primaryId, slots),
    activeDisplayId,
  }
}

function broadcast(): void {
  if (toolbar && !toolbar.isDestroyed()) toolbar.webContents.send('desktop:state-changed', state)
}

function activeCanvas(): CanvasWindow | undefined {
  return canvases.find(
    (canvas) => canvas.mode === state.mode && slots[canvas.slot] === state.activeDisplayId
  )
}

function activeDisplay(): Display {
  return (
    displays.find((display) => display.id === state.activeDisplayId) ?? screen.getPrimaryDisplay()
  )
}

function placeWindow(window: BrowserWindow, bounds: Rectangle): void {
  const previous = window.getBounds()
  if (
    previous.x === bounds.x &&
    previous.y === bounds.y &&
    previous.width === bounds.width &&
    previous.height === bounds.height
  )
    return
  window.setBounds(bounds)
  const actual = window.getBounds()
  if (
    Math.abs(actual.width - bounds.width) > 1 ||
    Math.abs(actual.height - bounds.height) > 1 ||
    Math.abs(actual.x - bounds.x) > 1 ||
    Math.abs(actual.y - bounds.y) > 1
  )
    window.setBounds(bounds)
}

function annotationBounds(display: Display): Rectangle {
  return process.platform === 'win32' ? windowsAnnotationBounds(display, displays) : display.bounds
}

function positionWorkspace(canvas: CanvasWindow, display: Display): void {
  if (canvas.mode === 'annotation') {
    placeWindow(canvas.window, annotationBounds(display))
    return
  }
  const wasMaximized = canvas.window.isMaximized()
  if (wasMaximized && screen.getDisplayMatching(canvas.window.getBounds()).id === display.id) return
  if (wasMaximized) canvas.window.unmaximize()
  canvas.window.setMinimumSize(
    Math.min(540, display.workArea.width),
    Math.min(360, display.workArea.height)
  )
  placeWindow(canvas.window, boardBounds(canvas.window.getBounds(), display.workArea))
  if (wasMaximized) canvas.window.maximize()
}

function raiseToolbar(): void {
  if (!toolbar || toolbar.isDestroyed()) return
  toolbar.setAlwaysOnTop(true, 'screen-saver')
  toolbar.moveTop()
}

function resizeToolbar(): void {
  if (!toolbar || toolbar.isDestroyed()) return
  const display = activeDisplay()
  const previous = toolbar.getBounds()
  const area = display.workArea
  const moved = screen.getDisplayMatching(previous).id !== display.id
  const width = state.expanded ? Math.min(724, area.width - 16) : 76
  const height = state.expanded ? Math.min(width < 700 ? 292 : 192, area.height) : 80
  const right = moved ? area.x + area.width - 24 : previous.x + previous.width
  const bottom = moved ? area.y + area.height - 32 : previous.y + previous.height
  const x = Math.max(area.x, Math.min(right - width, area.x + area.width - width))
  const y = Math.max(area.y, Math.min(bottom - height, area.y + area.height - height))
  placeWindow(toolbar, { x, y, width, height })
}

function sendCanvasAction(canvas: CanvasWindow, command: DesktopCanvasCommand): void {
  if (!canvas.snapshot) canvas.queue.push(command)
  else canvas.window.webContents.send('desktop:canvas-action', command)
}

function setPassthrough(enabled: boolean): void {
  const passthrough = state.mode === 'annotation' && enabled
  state = { ...state, passthrough }
  for (const canvas of canvases) {
    if (canvas.mode !== 'annotation') continue
    canvas.window.setIgnoreMouseEvents(passthrough, { forward: true })
    canvas.window.setFocusable(!passthrough)
    if (passthrough && canvas.window.isFocused()) canvas.window.blur()
  }
  if (state.mode === 'annotation' && !passthrough) activeCanvas()?.window.focus()
}

function focusCanvas(canvas: CanvasWindow): void {
  const displayId = slots[canvas.slot]
  if (state.mode !== canvas.mode || displayId == null || !canvas.window.isVisible()) return
  if (state.activeDisplayId !== displayId) {
    state = {
      ...state,
      ...(canvas.snapshot ?? defaultCanvasState),
      activeDisplayId: displayId,
    }
    resizeToolbar()
    broadcast()
  }
  raiseToolbar()
}

async function ensureCanvases(mode: Workspace): Promise<void> {
  await Promise.all(
    slots.map(async (displayId, slot) => {
      if (
        displayId === null ||
        canvases.some((canvas) => canvas.mode === mode && canvas.slot === slot)
      )
        return
      const display = displays.find((candidate) => candidate.id === displayId)
      if (display) await createCanvasWindow(mode, slot, display)
    })
  )
}

function showWorkspace(mode: Workspace, passthrough = false): void {
  lastMode = mode
  state = { ...state, mode, expanded: true }
  const active = activeCanvas()
  state = { ...state, ...(active?.snapshot ?? defaultCanvasState) }
  for (const canvas of canvases) {
    const display = displays.find((candidate) => candidate.id === slots[canvas.slot])
    if (canvas.mode !== mode || !display) {
      canvas.window.hide()
      continue
    }
    positionWorkspace(canvas, display)
    canvas.window.showInactive()
  }
  setPassthrough(passthrough)
  if (mode === 'board') active?.window.focus()
  resizeToolbar()
  toolbar?.showInactive()
  raiseToolbar()
  broadcast()
}

async function activate(mode: Workspace): Promise<void> {
  const previousMode = state.mode
  if ((previousMode !== mode || recoveryAssignment) && !(await flushVisible())) return
  await ensureCanvases(mode)
  showWorkspace(mode)
}

async function updateDisplays(ids?: number[]): Promise<void> {
  if (ids && !(await flushVisible())) return
  const next = ids ? assignDisplays(slots, ids) : slots
  refreshDisplayState(next)
  if (state.mode === 'idle') {
    resizeToolbar()
    broadcast()
    return
  }
  await ensureCanvases(state.mode)
  showWorkspace(state.mode, state.passthrough)
}

async function collapse(): Promise<void> {
  if (!(await flushVisible())) return
  for (const canvas of canvases) canvas.window.hide()
  state = { ...state, mode: 'idle', expanded: false, passthrough: false }
  setPassthrough(false)
  resizeToolbar()
  broadcast()
}

async function toggleVisibility(): Promise<void> {
  if (state.mode !== 'idle' || state.expanded) await collapse()
  else await activate(lastMode)
}

function flushCanvas(canvas: CanvasWindow): Promise<boolean> {
  if (canvas.window.isDestroyed()) return Promise.resolve(false)
  const requestId = ++flushSequence
  return new Promise((resolve) => {
    const finish = (saved: boolean) => {
      clearTimeout(timeout)
      pendingFlushes.delete(requestId)
      resolve(saved)
    }
    const timeout = setTimeout(() => finish(false), 2500)
    pendingFlushes.set(requestId, { senderId: canvas.window.webContents.id, resolve: finish })
    sendCanvasAction(canvas, { type: 'flush', requestId })
  })
}

async function checkpoint(targets: CanvasWindow[]): Promise<boolean> {
  const results = await Promise.all(targets.map(flushCanvas))
  const failed = targets.find((_, index) => !results[index])
  if (!failed) {
    if (recoveryAssignment) {
      refreshDisplayState(recoveryAssignment)
      recoveryAssignment = null
    }
    return true
  }
  if (slots[failed.slot] == null) {
    recoveryAssignment ??= [...slots]
    const recoverySlots = [...slots]
    recoverySlots[slots.indexOf(state.activeDisplayId)] = null
    recoverySlots[failed.slot] = state.activeDisplayId
    refreshDisplayState(recoverySlots)
  }
  state = { ...state, activeDisplayId: slots[failed.slot] }
  if (failed.snapshot) failed.snapshot = { ...failed.snapshot, saveStatus: 'error' }
  await ensureCanvases(failed.mode)
  showWorkspace(failed.mode)
  state = { ...state, saveStatus: 'error' }
  broadcast()
  return false
}

function flushVisible(): Promise<boolean> {
  return checkpoint(
    canvases.filter((canvas) => canvas.mode === state.mode && slots[canvas.slot] != null)
  )
}

async function quit(): Promise<void> {
  if (quitRequested) return
  quitRequested = true
  try {
    while (!quitting) {
      if (!(await checkpoint([...canvases]))) {
        const { response } = await dialog.showMessageBox({
          type: 'warning',
          message: '未能确认所有画布已保存',
          detail: '可以返回画布导出备份，或重试保存。不保存直接退出可能丢失最近的修改。',
          buttons: ['返回画布', '重试保存', '不保存并退出'],
          defaultId: 0,
          cancelId: 0,
        })
        if (response === 1) continue
        if (response !== 2) return
      }
      quitting = true
      app.quit()
    }
  } finally {
    quitRequested = false
  }
}

const allowedCommands = new Set<string>([
  'expand',
  'collapse',
  'board',
  'annotation',
  'passthrough',
  'quit',
])
const allowedTools = new Set<string>([
  'select',
  'pen',
  'eraser',
  'pan',
  'text',
  'rectangle',
  'circle',
  'line',
  'arrow',
])
const allowedBrushes = new Set<string>([
  'pen',
  'highlighter',
  'pencil',
  'calligraphy',
  'marker',
  'watercolor',
  'crayon',
  'dashed',
  'glow',
])

function normalizeHexColor(color: unknown): string | null {
  if (typeof color !== 'string') return null
  if (/^#[a-f\d]{6}$/i.test(color)) return color
  if (/^#[a-f\d]{3}$/i.test(color)) return color.replace(/[a-f\d]/gi, '$&$&')
  return null
}

function isDesktopCommand(value: unknown): value is DesktopCommand {
  if (typeof value === 'string') return allowedCommands.has(value)
  if (!value || typeof value !== 'object') return false
  const command = value as Record<string, unknown>
  return command.type === 'displays' && validSelection(command.ids, displays)
}

function isCanvasCommand(value: unknown): value is DesktopToolbarCommand {
  if (!value || typeof value !== 'object' || !('type' in value)) return false
  const command = value as Record<string, unknown>
  if (command.type === 'tool')
    return typeof command.tool === 'string' && allowedTools.has(command.tool)
  if (command.type === 'brush')
    return typeof command.brush === 'string' && allowedBrushes.has(command.brush)
  if (command.type === 'color') return normalizeHexColor(command.color) !== null
  if (command.type === 'size')
    return (
      typeof command.size === 'number' &&
      Number.isFinite(command.size) &&
      command.size >= 1 &&
      command.size <= 40
    )
  return (
    typeof command.type === 'string' &&
    [
      'undo',
      'redo',
      'clear',
      'mindmap',
      'arrange',
      'export',
      'templates',
      'layers',
      'input',
    ].includes(command.type)
  )
}

function isCanvasState(value: unknown): value is DesktopCanvasState {
  if (!value || typeof value !== 'object') return false
  const next = value as Record<string, unknown>
  return (
    allowedTools.has(String(next.tool)) &&
    allowedBrushes.has(String(next.brush)) &&
    typeof next.color === 'string' &&
    typeof next.size === 'number' &&
    Number.isFinite(next.size) &&
    next.size > 0 &&
    typeof next.canClear === 'boolean' &&
    typeof next.canUndo === 'boolean' &&
    typeof next.canRedo === 'boolean' &&
    typeof next.elementCount === 'number' &&
    Number.isSafeInteger(next.elementCount) &&
    next.elementCount >= 0 &&
    ['idle', 'saving', 'saved', 'error'].includes(String(next.saveStatus))
  )
}

function senderRole(senderId: number): DesktopRole | undefined {
  if (toolbar && !toolbar.isDestroyed() && toolbar.webContents.id === senderId) return 'toolbar'
  return senderCanvas(senderId)?.mode
}

function senderCanvas(senderId: number): CanvasWindow | undefined {
  return canvases.find(
    (candidate) => !candidate.window.isDestroyed() && candidate.window.webContents.id === senderId
  )
}

function installIpc(): void {
  ipcMain.handle('desktop:state', (event) => (senderRole(event.sender.id) ? state : undefined))
  ipcMain.handle('desktop:command', (event, command: unknown) =>
    enqueue(async () => {
      const role = senderRole(event.sender.id)
      if (!role || !isDesktopCommand(command)) return
      if (
        role !== 'toolbar' &&
        (command !== 'collapse' || senderCanvas(event.sender.id) !== activeCanvas())
      )
        return
      if (typeof command === 'object') {
        await updateDisplays(command.ids)
        return
      }
      if (command === 'board' || command === 'annotation') await activate(command)
      else if (command === 'collapse') await collapse()
      else if (command === 'expand') {
        state = { ...state, expanded: true }
        resizeToolbar()
        broadcast()
      } else if (command === 'passthrough' && state.mode === 'annotation') {
        setPassthrough(!state.passthrough)
        broadcast()
      } else if (command === 'quit') await quit()
    })
  )
  ipcMain.handle(
    'desktop:canvas-command',
    (event, command: unknown, mode: unknown, displayId: unknown) =>
      enqueue(async () => {
        if (senderRole(event.sender.id) !== 'toolbar' || !isCanvasCommand(command)) return
        if (mode !== state.mode || displayId !== state.activeDisplayId) return
        if (command.type === 'mindmap' || command.type === 'templates') {
          await activate('board')
          if (state.mode !== 'board') return
        } else if (state.mode === 'idle') await activate(lastMode)
        if (displayId !== state.activeDisplayId) return
        const canvas = activeCanvas()
        if (!canvas) return
        if (state.passthrough) {
          setPassthrough(false)
          broadcast()
        }
        sendCanvasAction(canvas, command)
        canvas.window.focus()
        raiseToolbar()
      })
  )
  ipcMain.on('desktop:canvas-state', (event, next: unknown) => {
    const canvas = senderCanvas(event.sender.id)
    if (!canvas || canvas.navigating || !isCanvasState(next)) return
    const nextSnapshot: DesktopCanvasState = {
      tool: next.tool,
      brush: next.brush,
      color: normalizeHexColor(next.color) ?? '',
      size: next.size,
      canClear: next.canClear,
      canUndo: next.canUndo,
      canRedo: next.canRedo,
      elementCount: next.elementCount,
      saveStatus: next.saveStatus,
    }
    canvas.snapshot = nextSnapshot
    const queued = canvas.queue.splice(0)
    for (const queuedCommand of queued) {
      if (queuedCommand.type !== 'flush' || pendingFlushes.has(queuedCommand.requestId))
        sendCanvasAction(canvas, queuedCommand)
    }
    if (canvas === activeCanvas()) {
      state = { ...state, ...nextSnapshot }
      broadcast()
    }
  })
  ipcMain.on('desktop:flush-complete', (event, requestId: unknown, saved: unknown) => {
    if (typeof requestId !== 'number') return
    const pending = pendingFlushes.get(requestId)
    if (pending?.senderId !== event.sender.id) return
    pending.resolve(saved === true)
  })
}

function canvasPartition(mode: Workspace, slot: number): string | undefined {
  if (slot > 0) return `persist:mindnotes-${mode}-slot-${slot}`
  return mode === 'annotation' ? 'persist:mindnotes-screen-annotations' : undefined
}

function configureWindow(window: BrowserWindow): void {
  window.setAlwaysOnTop(true, 'floating')
  window.webContents.setWindowOpenHandler(({ url }) => {
    openExternalUrl(url)
    return { action: 'deny' }
  })
  window.webContents.on('will-navigate', (event, url) => {
    if (url === window.webContents.getURL()) return
    event.preventDefault()
    openExternalUrl(url)
  })
  window.webContents.on('page-title-updated', (event) => event.preventDefault())
}

function openExternalUrl(url: string): void {
  try {
    const parsed = new URL(url)
    if (parsed.protocol === 'https:' || parsed.protocol === 'http:')
      void shell.openExternal(parsed.toString())
  } catch {
    /* Invalid external links remain blocked. */
  }
}

async function createCanvasWindow(mode: Workspace, slot: number, display: Display): Promise<void> {
  const isAnnotation = mode === 'annotation'
  const bounds = isAnnotation
    ? annotationBounds(display)
    : {
        x: display.workArea.x + Math.max(24, Math.floor((display.workArea.width - 1180) / 2)),
        y: display.workArea.y + Math.max(24, Math.floor((display.workArea.height - 800) / 2)),
        width: Math.min(1180, display.workArea.width - 48),
        height: Math.min(800, display.workArea.height - 48),
      }
  const window = new BrowserWindow({
    ...bounds,
    minWidth: mode === 'board' ? 540 : undefined,
    minHeight: mode === 'board' ? 360 : undefined,
    show: false,
    frame: false,
    transparent: isAnnotation,
    backgroundColor: isAnnotation ? '#00000000' : '#ffffff',
    hasShadow: !isAnnotation,
    resizable: !isAnnotation,
    maximizable: !isAnnotation,
    fullscreenable: false,
    skipTaskbar: isAnnotation,
    alwaysOnTop: true,
    title: isAnnotation ? 'MindNotes 屏幕批注' : 'MindNotes 独立白板',
    webPreferences: {
      preload: path.join(currentDirectory, 'preload.cjs'),
      additionalArguments: [`--mindnotes-role=${mode}`],
      partition: canvasPartition(mode, slot),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      backgroundThrottling: false,
    },
  })
  const canvas: CanvasWindow = {
    window,
    mode,
    slot,
    navigating: false,
    queue: [],
  }
  canvases.push(canvas)
  configureWindow(window)
  window.on('focus', () => focusCanvas(canvas))
  window.on('show', raiseToolbar)
  window.on('close', (event) => {
    if (!quitting) {
      event.preventDefault()
      void enqueue(collapse)
    }
  })
  window.on('closed', () => {
    const index = canvases.indexOf(canvas)
    if (index >= 0) canvases.splice(index, 1)
  })
  window.webContents.on('did-start-navigation', (details) => {
    if (!details.isMainFrame || details.isSameDocument) return
    canvas.navigating = true
    canvas.snapshot = undefined
  })
  window.webContents.on('did-navigate', () => {
    canvas.navigating = false
  })
  window.webContents.on('did-finish-load', () =>
    window.webContents.send('desktop:state-changed', state)
  )
  if (app.isPackaged || process.argv.includes('--mindnotes-built'))
    await window.loadFile(path.join(currentDirectory, '../dist/index.html'))
  else await window.loadURL(process.env.VITE_DEV_SERVER_URL ?? 'http://127.0.0.1:3000')
  window.setTitle(isAnnotation ? 'MindNotes 屏幕批注' : 'MindNotes 独立白板')
}

async function createToolbarWindow(): Promise<void> {
  const area = screen.getPrimaryDisplay().workArea
  toolbar = new BrowserWindow({
    width: 76,
    height: 80,
    x: area.x + area.width - 100,
    y: area.y + area.height - 112,
    show: false,
    frame: false,
    transparent: true,
    backgroundColor: '#00000000',
    resizable: false,
    maximizable: false,
    fullscreenable: false,
    skipTaskbar: true,
    alwaysOnTop: true,
    title: 'MindNotes 悬浮工具栏',
    webPreferences: {
      preload: path.join(currentDirectory, 'preload.cjs'),
      additionalArguments: ['--mindnotes-role=toolbar'],
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      backgroundThrottling: false,
    },
  })
  configureWindow(toolbar)
  toolbar.on('close', (event) => {
    if (!quitting) {
      event.preventDefault()
      void enqueue(collapse)
    }
  })
  toolbar.webContents.on('did-finish-load', () =>
    toolbar?.webContents.send('desktop:state-changed', state)
  )
  if (app.isPackaged || process.argv.includes('--mindnotes-built'))
    await toolbar.loadFile(path.join(currentDirectory, '../dist/index.html'))
  else await toolbar.loadURL(process.env.VITE_DEV_SERVER_URL ?? 'http://127.0.0.1:3000')
  toolbar.setTitle('MindNotes 悬浮工具栏')
}

if (!app.requestSingleInstanceLock()) app.quit()
else {
  app.on('second-instance', () => {
    state = { ...state, expanded: true }
    resizeToolbar()
    toolbar?.show()
    broadcast()
  })
  app.on('before-quit', (event) => {
    if (!quitting) {
      event.preventDefault()
      void enqueue(quit)
    }
  })
  app.on('will-quit', () => globalShortcut.unregisterAll())
  void app.whenReady().then(async () => {
    installIpc()
    refreshDisplayState([])
    await Promise.all([
      ensureCanvases('board'),
      ensureCanvases('annotation'),
      createToolbarWindow(),
    ])
    state = {
      ...state,
      shortcutAvailable: globalShortcut.register(
        'CommandOrControl+Alt+W',
        () => void enqueue(toggleVisibility)
      ),
    }
    globalShortcut.register('CommandOrControl+Alt+D', () => {
      if (state.mode === 'annotation') {
        setPassthrough(!state.passthrough)
        broadcast()
      }
    })
    const iconPath = path.join(
      currentDirectory,
      app.isPackaged || process.argv.includes('--mindnotes-built')
        ? '../dist/icons/icon-192x192.png'
        : '../public/icons/icon-192x192.png'
    )
    tray = new Tray(nativeImage.createFromPath(iconPath).resize({ width: 20, height: 20 }))
    tray.setToolTip('MindNotes Pro · 悬浮白板')
    tray.setContextMenu(
      Menu.buildFromTemplate([
        { label: '独立白板', click: () => void enqueue(() => activate('board')) },
        { label: '屏幕批注', click: () => void enqueue(() => activate('annotation')) },
        { label: '收起白板', click: () => void enqueue(collapse) },
        { type: 'separator' },
        { label: '退出', click: () => void enqueue(quit) },
      ])
    )
    tray.on('double-click', () => void enqueue(toggleVisibility))
    const handleDisplayChange = () => void enqueue(() => updateDisplays())
    screen.on('display-added', handleDisplayChange)
    screen.on('display-removed', handleDisplayChange)
    screen.on('display-metrics-changed', handleDisplayChange)
    raiseToolbar()
    toolbar?.showInactive()
    broadcast()
  })
}
