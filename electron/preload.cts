import { contextBridge, ipcRenderer } from 'electron'
import type { DesktopBridge, DesktopRole } from '../src/application/ports/desktopBridge.js'

const roleArgument = process.argv.find((argument) => argument.startsWith('--mindnotes-role='))
const role = (roleArgument?.split('=')[1] ?? 'board') as DesktopRole

const bridge: DesktopBridge = {
  role,
  getState: () => ipcRenderer.invoke('desktop:state'),
  command: (command) => ipcRenderer.invoke('desktop:command', command),
  canvasCommand: (command, mode, displayId) =>
    ipcRenderer.invoke('desktop:canvas-command', command, mode, displayId),
  publishCanvasState: (state) => ipcRenderer.send('desktop:canvas-state', state),
  completeFlush: (requestId, saved) => ipcRenderer.send('desktop:flush-complete', requestId, saved),
  onState: (listener) => {
    const handler = (_event: Electron.IpcRendererEvent, state: Parameters<typeof listener>[0]) =>
      listener(state)
    ipcRenderer.on('desktop:state-changed', handler)
    return () => ipcRenderer.removeListener('desktop:state-changed', handler)
  },
  onCanvasCommand: (listener) => {
    const handler = (_event: Electron.IpcRendererEvent, command: Parameters<typeof listener>[0]) =>
      listener(command)
    ipcRenderer.on('desktop:canvas-action', handler)
    return () => ipcRenderer.removeListener('desktop:canvas-action', handler)
  },
}

contextBridge.exposeInMainWorld('mindnotesDesktop', bridge)
