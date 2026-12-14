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

const currentDirectory = path.dirname(fileURLToPath(import.meta.url))
const testProfile = process.argv.find((argument) => argument.startsWith('--mindnotes-test-data='))
if (!app.isPackaged && testProfile)
  app.setPath('userData', path.resolve(testProfile.slice('--mindnotes-test-data='.length)))
const windows = new Map<DesktopRole, BrowserWindow>()
const canvasStates = new Map<DesktopRole, DesktopCanvasState>()
type Workspace = Exclude<DesktopMode, 'idle'>
const queuedActions = new Map<Workspace, DesktopCanvasCommand[]>()
const navigating = new Set<DesktopRole>()
const defaultCanvasState: DesktopCanvasState = {
  tool: 'pen',
  color: '#e5484d',
  size: 4,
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
}
let tray: Tray | null = null
let quitting = false
let quitRequested = false
let lastMode: Workspace = 'board'
let flushSequence = 0
let desktopOperations = Promise.resolve()
const pendingFlushes = new Map<number, { senderId: number; resolve: (saved: boolean) => void }>()

function enqueue(operation: () => Promise<void>): Promise<void> {
  const pending = desktopOperations.then(operation)
  desktopOperations = pending.catch((error) => console.error('[desktop]', error))
  return pending
}

function broadcast(): void {
  for (const window of windows.values()) {
    if (!window.isDestroyed()) window.webContents.send('desktop:state-changed', state)
  }
}

function raiseToolbar(): void {
  const toolbar = windows.get('toolbar')
  if (!toolbar || toolbar.isDestroyed()) return
  toolbar.setAlwaysOnTop(true, 'screen-saver')
  toolbar.moveTop()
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

function resizeToolbar(): void {
  const toolbar = windows.get('toolbar')
  if (!toolbar) return
  const previous = toolbar.getBounds()
  const area = screen.getDisplayMatching(previous).workArea
  const width = state.expanded ? Math.min(700, area.width - 24) : 76
  const height = state.expanded ? 164 : 80
  const x = Math.max(
    area.x,
    Math.min(previous.x + previous.width - width, area.x + area.width - width)
  )
  const y = Math.max(
    area.y,
    Math.min(previous.y + previous.height - height, area.y + area.height - height)
  )
  toolbar.setBounds({ x, y, width, height })
}

function sendCanvasAction(role: Workspace, command: DesktopCanvasCommand): void {
  if (!canvasStates.has(role)) {
    const queue = queuedActions.get(role) ?? []
    queue.push(command)
    queuedActions.set(role, queue)
    return
  }
  windows.get(role)?.webContents.send('desktop:canvas-action', command)
}

function setPassthrough(enabled: boolean): void {
  const overlay = windows.get('annotation')
  state = { ...state, passthrough: state.mode === 'annotation' && enabled }
  overlay?.setIgnoreMouseEvents(state.passthrough, { forward: true })
  overlay?.setFocusable(!state.passthrough)
  if (state.mode === 'annotation') {
    if (state.passthrough) overlay?.blur()
    else overlay?.focus()
  }
}

async function activate(mode: Workspace): Promise<void> {
  const previousMode = state.mode
  if (previousMode !== 'idle' && previousMode !== mode && !(await flushWindow(previousMode))) return
  showWorkspace(mode)
}

function showWorkspace(mode: Workspace): void {
  for (const [role, window] of windows) {
    if (role !== 'toolbar' && role !== mode) window.hide()
  }
  const target = windows.get(mode)
  if (!target) return
  if (mode === 'annotation' && state.mode !== 'annotation') {
    target.setBounds(screen.getDisplayNearestPoint(screen.getCursorScreenPoint()).bounds)
  }
  lastMode = mode
  state = { ...state, ...(canvasStates.get(mode) ?? defaultCanvasState), mode, expanded: true }
  setPassthrough(false)
  target.show()
  target.focus()
  resizeToolbar()
  windows.get('toolbar')?.showInactive()
  raiseToolbar()
  broadcast()
}

async function collapse(): Promise<void> {
  if (state.mode !== 'idle' && !(await flushWindow(state.mode))) return
  for (const [role, window] of windows) if (role !== 'toolbar') window.hide()
  state = { ...state, mode: 'idle', expanded: false, passthrough: false }
  windows.get('annotation')?.setIgnoreMouseEvents(false)
  resizeToolbar()
  broadcast()
}

async function toggleVisibility(): Promise<void> {
  if (state.mode !== 'idle' || state.expanded) await collapse()
  else await activate(lastMode)
}

function flushWindow(role: Workspace): Promise<boolean> {
  const window = windows.get(role)
  if (!window || window.isDestroyed()) return Promise.resolve(false)
  const requestId = ++flushSequence
  return new Promise((resolve) => {
    const finish = (saved: boolean) => {
      clearTimeout(timeout)
      pendingFlushes.delete(requestId)
      if (!saved) {
        const snapshot = canvasStates.get(role)
        if (snapshot) canvasStates.set(role, { ...snapshot, saveStatus: 'error' })
        if (state.mode === role) {
          state = { ...state, saveStatus: 'error' }
          setPassthrough(false)
          broadcast()
        }
      }
      resolve(saved)
    }
    const timeout = setTimeout(() => finish(false), 2500)
    pendingFlushes.set(requestId, { senderId: window.webContents.id, resolve: finish })
    sendCanvasAction(role, { type: 'flush', requestId })
  })
}

async function quit(): Promise<void> {
  if (quitRequested) return
  quitRequested = true
  try {
    const roles: Workspace[] = ['board', 'annotation']
    while (!quitting) {
      const results = await Promise.all(roles.map(flushWindow))
      const failed = roles.find((_, index) => !results[index])
      if (failed) {
        showWorkspace(failed)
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

const allowedCommands = new Set<DesktopCommand>([
  'expand',
  'collapse',
  'board',
  'annotation',
  'passthrough',
  'quit',
])
const allowedTools = new Set([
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

function isCanvasCommand(value: unknown): value is DesktopToolbarCommand {
  if (!value || typeof value !== 'object' || !('type' in value)) return false
  const command = value as Record<string, unknown>
  if (command.type === 'tool')
    return typeof command.tool === 'string' && allowedTools.has(command.tool)
  if (command.type === 'color')
    return typeof command.color === 'string' && /^#[a-f\d]{6}$/i.test(command.color)
  if (command.type === 'size')
    return (
      typeof command.size === 'number' &&
      Number.isFinite(command.size) &&
      command.size >= 1 &&
      command.size <= 40
    )
  return (
    typeof command.type === 'string' &&
    ['undo', 'redo', 'clear', 'mindmap', 'export'].includes(command.type)
  )
}

function toolbarColor(color: string): string {
  if (/^#[a-f\d]{6}$/i.test(color)) return color
  if (/^#[a-f\d]{3}$/i.test(color)) return color.replace(/[a-f\d]/gi, '$&$&')
  return ''
}

function isCanvasState(value: unknown): value is DesktopCanvasState {
  if (!value || typeof value !== 'object') return false
  const next = value as Record<string, unknown>
  return (
    allowedTools.has(String(next.tool)) &&
    typeof next.color === 'string' &&
    typeof next.size === 'number' &&
    Number.isFinite(next.size) &&
    next.size > 0 &&
    next.size <= 200 &&
    typeof next.canUndo === 'boolean' &&
    typeof next.canRedo === 'boolean' &&
    typeof next.elementCount === 'number' &&
    Number.isSafeInteger(next.elementCount) &&
    next.elementCount >= 0 &&
    ['idle', 'saving', 'saved', 'error'].includes(String(next.saveStatus))
  )
}

function senderRole(senderId: number): DesktopRole | undefined {
  return [...windows].find(
    ([, window]) => !window.isDestroyed() && window.webContents.id === senderId
  )?.[0]
}

function installIpc(): void {
  ipcMain.handle('desktop:state', (event) => (senderRole(event.sender.id) ? state : undefined))
  ipcMain.handle('desktop:command', (event, command: DesktopCommand) =>
    enqueue(async () => {
      if (!senderRole(event.sender.id) || !allowedCommands.has(command)) return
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
  ipcMain.handle('desktop:canvas-command', (event, command: unknown, mode: unknown) =>
    enqueue(async () => {
      if (senderRole(event.sender.id) !== 'toolbar' || !isCanvasCommand(command)) return
      if (command.type === 'mindmap') {
        await activate('board')
        if (state.mode !== 'board') return
      } else {
        if (mode !== state.mode) return
        if (state.mode === 'idle') await activate(lastMode)
      }
      if (state.mode === 'idle') return
      if (state.passthrough) {
        setPassthrough(false)
        broadcast()
      }
      sendCanvasAction(state.mode, command)
      windows.get(state.mode)?.focus()
      raiseToolbar()
    })
  )
  ipcMain.on('desktop:canvas-state', (event, next: unknown) => {
    const role = senderRole(event.sender.id)
    if (!role || role === 'toolbar' || navigating.has(role) || !isCanvasState(next)) return
    const snapshot: DesktopCanvasState = {
      tool: next.tool,
      color: toolbarColor(next.color),
      size: next.size,
      canUndo: next.canUndo,
      canRedo: next.canRedo,
      elementCount: next.elementCount,
      saveStatus: next.saveStatus,
    }
    canvasStates.set(role, snapshot)
    const queued = queuedActions.get(role)
    if (queued) {
      queuedActions.delete(role)
      for (const command of queued) {
        if (command.type !== 'flush' || pendingFlushes.has(command.requestId))
          sendCanvasAction(role, command)
      }
    }
    if (state.mode === role) {
      state = { ...state, ...snapshot }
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

async function createWindow(role: DesktopRole): Promise<void> {
  const area = screen.getPrimaryDisplay().workArea
  const isToolbar = role === 'toolbar'
  const isAnnotation = role === 'annotation'
  const window = new BrowserWindow({
    width: isToolbar ? 76 : isAnnotation ? area.width : Math.min(1180, area.width - 48),
    height: isToolbar ? 80 : isAnnotation ? area.height : Math.min(800, area.height - 48),
    ...(isToolbar ? { x: area.x + area.width - 100, y: area.y + area.height - 112 } : {}),
    minWidth: role === 'board' ? 720 : undefined,
    minHeight: role === 'board' ? 500 : undefined,
    show: false,
    frame: false,
    transparent: role !== 'board',
    backgroundColor: role === 'board' ? '#ffffff' : '#00000000',
    hasShadow: role === 'board',
    resizable: role === 'board',
    maximizable: role === 'board',
    fullscreenable: false,
    skipTaskbar: role !== 'board',
    alwaysOnTop: true,
    title: isToolbar
      ? 'MindNotes 悬浮工具栏'
      : isAnnotation
        ? 'MindNotes 屏幕批注'
        : 'MindNotes 独立白板',
    webPreferences: {
      preload: path.join(currentDirectory, 'preload.cjs'),
      additionalArguments: [`--mindnotes-role=${role}`],
      ...(isAnnotation ? { partition: 'persist:mindnotes-screen-annotations' } : {}),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      backgroundThrottling: false,
    },
  })
  windows.set(role, window)
  window.setAlwaysOnTop(true, isToolbar ? 'screen-saver' : 'floating')
  if (!isToolbar) {
    window.on('focus', raiseToolbar)
    window.on('show', raiseToolbar)
  }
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
  window.on('close', (event) => {
    if (!quitting) {
      event.preventDefault()
      void enqueue(collapse)
    }
  })
  window.on('closed', () => windows.delete(role))
  window.webContents.on('did-start-navigation', (details) => {
    if (!details.isMainFrame || details.isSameDocument) return
    navigating.add(role)
    canvasStates.delete(role)
  })
  window.webContents.on('did-navigate', () => navigating.delete(role))
  window.webContents.on('did-finish-load', () =>
    window.webContents.send('desktop:state-changed', state)
  )
  if (app.isPackaged || process.argv.includes('--mindnotes-built'))
    await window.loadFile(path.join(currentDirectory, '../dist/index.html'))
  else await window.loadURL(process.env.VITE_DEV_SERVER_URL ?? 'http://127.0.0.1:3000')
  window.setTitle(
    isToolbar ? 'MindNotes 悬浮工具栏' : isAnnotation ? 'MindNotes 屏幕批注' : 'MindNotes 独立白板'
  )
}

if (!app.requestSingleInstanceLock()) app.quit()
else {
  app.on('second-instance', () => {
    state = { ...state, expanded: true }
    resizeToolbar()
    windows.get('toolbar')?.show()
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
    await Promise.all((['board', 'annotation', 'toolbar'] as const).map(createWindow))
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
    screen.on('display-removed', () => {
      resizeToolbar()
      void enqueue(collapse)
    })
    screen.on('display-metrics-changed', () => resizeToolbar())
    windows.get('toolbar')?.showInactive()
    broadcast()
  })
}
