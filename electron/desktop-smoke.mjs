import { _electron as electron, expect } from '@playwright/test'
import { createRequire } from 'node:module'
import path from 'node:path'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { execFileSync } from 'node:child_process'

const require = createRequire(import.meta.url)
const root = process.cwd()
if (process.platform !== 'win32')
  throw new Error('This native passthrough smoke test requires Windows and PowerShell 7.')
try {
  execFileSync(
    'pwsh.exe',
    [
      '-NoProfile',
      '-NonInteractive',
      '-Command',
      'exit [int]($PSVersionTable.PSVersion.Major -lt 7)',
    ],
    { timeout: 10000, windowsHide: true }
  )
} catch (cause) {
  throw new Error('Install PowerShell 7 and add pwsh.exe to PATH before running test:desktop.', {
    cause,
  })
}
const qa = path.join(root, 'temp', 'desktop-qa')
await mkdir(qa, { recursive: true })
const profile = path.join(qa, `profile-${Date.now()}`)
const retryEvidence = path.join(profile, 'retry.json')
const report = { startedAt: new Date().toISOString(), checks: [], diagnostics: [] }
let application

async function closeIsolatedApp(toolbar) {
  const current = application
  const child = current.process()
  let timer
  try {
    const closing = toolbar
      ? Promise.all([
          current.waitForEvent('close', { timeout: 12000 }),
          toolbar
            .evaluate(() => window.mindnotesDesktop.command('quit'))
            .catch((error) => {
              if (!toolbar.isClosed()) throw error
            }),
        ])
      : current.close()
    await Promise.race([
      closing,
      new Promise((_, reject) => {
        timer = setTimeout(() => reject(new Error('Isolated Electron shutdown timed out')), 15000)
      }),
    ])
  } catch (error) {
    if (child.exitCode === null && child.signalCode === null) child.kill()
    throw error
  } finally {
    clearTimeout(timer)
    application = null
  }
}

async function launch() {
  application = await electron.launch({
    executablePath: require('electron'),
    args: [root, '--mindnotes-built', `--mindnotes-test-data=${profile}`],
    timeout: 45000,
  })
  await expect.poll(async () => application.windows().length).toBe(3)
  for (const page of application.windows()) {
    page.on('pageerror', (error) => report.diagnostics.push(error.message))
  }
  const pages = {}
  for (const page of application.windows()) {
    await page.waitForFunction(() => window.mindnotesDesktop?.role)
    pages[await page.evaluate(() => window.mindnotesDesktop.role)] = page
  }
  await expect(pages.board.locator('#main-canvas')).toBeVisible({ timeout: 30000 })
  await expect(pages.board.getByRole('status', { name: '应用状态' })).toContainText(
    '已启用本地保存',
    { timeout: 30000 }
  )
  return pages
}

try {
  let { toolbar, board, annotation } = await launch()
  const nativeAnnotation = await application.browserWindow(annotation)
  const annotationWindowId = await nativeAnnotation.evaluate((window) => window.id)
  await expect(toolbar.getByRole('button', { name: '展开悬浮白板' })).toBeVisible()
  const windowOptions = await application.evaluate(({ BrowserWindow }) =>
    BrowserWindow.getAllWindows().map((window) => ({
      title: window.getTitle(),
      alwaysOnTop: window.isAlwaysOnTop(),
      visible: window.isVisible(),
      sandbox: window.webContents.getLastWebPreferences().sandbox,
      nodeIntegration: window.webContents.getLastWebPreferences().nodeIntegration,
      bounds: window.getBounds(),
    }))
  )
  expect(windowOptions).toHaveLength(3)
  expect(
    windowOptions.every((window) => window.alwaysOnTop && window.sandbox && !window.nodeIntegration)
  ).toBe(true)
  expect(windowOptions.filter((window) => window.visible)).toHaveLength(1)
  report.checks.push({
    name: 'three native windows start as a single floating launcher with sandbox enabled',
    windows: windowOptions,
  })
  await toolbar.getByRole('button', { name: '展开悬浮白板' }).click()
  await expect(toolbar.getByRole('region', { name: '悬浮白板工具栏' })).toBeVisible()
  await toolbar.screenshot({ path: path.join(qa, 'floating-toolbar.png'), omitBackground: true })
  const overflow = await toolbar.evaluate(() => {
    const panel = document.querySelector('.floating-toolbar').getBoundingClientRect()
    const buttons = [...document.querySelectorAll('.floating-toolbar button')].map((button) =>
      button.getBoundingClientRect()
    )
    return {
      width: innerWidth,
      height: innerHeight,
      panel: { right: panel.right, bottom: panel.bottom },
      clipped: buttons.filter((rect) => rect.right > innerWidth || rect.bottom > innerHeight)
        .length,
    }
  })
  expect(overflow.clipped).toBe(0)
  report.checks.push({ name: 'expanded toolbar fits its native bounds', overflow })

  await application.evaluate(async ({ BrowserWindow }) => {
    const boardWindow = BrowserWindow.getAllWindows().find((window) =>
      window.getTitle().includes('独立白板')
    )
    await new Promise((resolve, reject) => {
      const { webRequest } = boardWindow.webContents.session
      const timeout = setTimeout(() => {
        webRequest.onBeforeRequest(null)
        reject(new Error('Board reload did not request a script'))
      }, 10000)
      webRequest.onBeforeRequest((request, callback) => {
        if (
          request.webContentsId === boardWindow.webContents.id &&
          request.resourceType === 'script'
        ) {
          clearTimeout(timeout)
          webRequest.onBeforeRequest(null)
          globalThis.resumeBoard = () => callback({})
          resolve()
        } else callback({})
      })
      boardWindow.webContents.reload()
    })
  })
  await application.evaluate(() => {
    globalThis.resumeBoard()
    delete globalThis.resumeBoard
  })
  await expect(board.locator('#main-canvas')).toBeVisible()
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('0 个元素', {
    timeout: 30000,
  })
  await toolbar.getByRole('button', { name: '导图', exact: true }).click()
  await toolbar.evaluate(() => window.mindnotesDesktop.command('expand'))
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('2 个元素')
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.mode))
    )
    .toBe('board')
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('2 个元素')
  await board.locator('#main-canvas').focus()
  await board.keyboard.press('Tab')
  await board.keyboard.press('Enter')
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('8 个元素')
  const firstUseNotice = board.getByRole('button', { name: '关闭本地保存说明' })
  if (await firstUseNotice.isVisible()) await firstUseNotice.click()
  await board.screenshot({ path: path.join(qa, 'mindmap-board.png') })
  report.checks.push({
    name: 'floating toolbar opens board and creates a mindmap with child and sibling',
    elements: 8,
  })

  await board.locator('#main-canvas').click({ position: { x: 80, y: 180 } })
  await toolbar.getByRole('button', { name: '画笔', exact: true }).click()
  await board.getByRole('radio', { name: /16像素/ }).click()
  const width = toolbar.getByRole('combobox', { name: '笔画粗细' })
  await expect(width).toHaveValue('16')
  await board.evaluate(async () => {
    const bridge = window.mindnotesDesktop
    bridge.publishCanvasState({ ...(await bridge.getState()), color: '#abc' })
  })
  await expect
    .poll(() => toolbar.evaluate(async () => (await window.mindnotesDesktop.getState()).color))
    .toBe('#aabbcc')
  await board.evaluate(async () => {
    const bridge = window.mindnotesDesktop
    bridge.publishCanvasState({ ...(await bridge.getState()), color: 'navy', size: 2.5 })
  })
  await expect(width).toHaveValue('2.5')
  await expect
    .poll(() => toolbar.evaluate(async () => (await window.mindnotesDesktop.getState()).color))
    .toBe('')
  await board.evaluate(async () => {
    const bridge = window.mindnotesDesktop
    bridge.publishCanvasState({ ...(await bridge.getState()), color: '#e5484d', size: 201 })
  })
  await expect(width).toHaveValue('201')
  await expect(toolbar.getByRole('button', { name: '撤销', exact: true })).toBeEnabled()
  await width.selectOption('8')
  await expect(width).toHaveValue('8')
  report.checks.push({
    name: 'toolbar expands short hex, clears named colors and retains history and custom widths',
  })

  await toolbar.getByRole('button', { name: '屏幕批注', exact: true }).click()
  await expect(annotation.locator('#main-canvas')).toBeVisible()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(0)
  const transparent = await annotation.locator('#main-canvas').evaluate((canvas) => {
    const ctx = canvas.getContext('2d')
    return {
      pixel: [...ctx.getImageData(20, 20, 1, 1).data],
      body: getComputedStyle(document.body).backgroundColor,
      shell: getComputedStyle(document.querySelector('.app-shell')).backgroundColor,
      grid: getComputedStyle(canvas.parentElement).backgroundImage,
    }
  })
  expect(transparent.pixel[3]).toBe(0)
  expect(transparent.body).toBe('rgba(0, 0, 0, 0)')
  expect(transparent.shell).toBe('rgba(0, 0, 0, 0)')
  expect(transparent.grid).toBe('none')
  await toolbar.getByRole('button', { name: '画笔', exact: true }).click()
  await annotation.mouse.move(400, 260)
  await annotation.mouse.down()
  await annotation.mouse.move(650, 340, { steps: 25 })
  await annotation.mouse.up()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(1)
  // The Windows hit-test must resolve the native toolbar above the focused annotation window.
  const toolbarWindow = await application.browserWindow(toolbar)
  const toolbarWindowId = await toolbarWindow.evaluate((window) => window.id)
  const toolbarButton = await toolbar
    .getByRole('button', { name: '操作桌面', exact: true })
    .boundingBox()
  const toolbarHit = await application.evaluate(
    ({ BrowserWindow, screen }, { id, button }) => {
      const window = BrowserWindow.fromId(id)
      const bounds = window.getBounds()
      const nativeHandle = window.getNativeWindowHandle()
      return {
        expectedHandle: nativeHandle.readBigUInt64LE().toString(),
        point: screen.dipToScreenPoint({
          x: bounds.x + button.x + button.width / 2,
          y: bounds.y + button.y + button.height / 2,
        }),
      }
    },
    { id: toolbarWindowId, button: toolbarButton }
  )
  const hitScript = `Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class MindNotesQAHit { [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; } [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p); [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h,uint flags); }'; [MindNotesQAHit]::SetProcessDPIAware() | Out-Null; $point = New-Object MindNotesQAHit+POINT; $point.X=${toolbarHit.point.x}; $point.Y=${toolbarHit.point.y}; [MindNotesQAHit]::GetAncestor([MindNotesQAHit]::WindowFromPoint($point),2).ToInt64().ToString()`
  const hitHandle = execFileSync(
    'pwsh.exe',
    ['-NoProfile', '-WindowStyle', 'Hidden', '-Command', hitScript],
    { windowsHide: true, encoding: 'utf8' }
  ).trim()
  expect(hitHandle).toBe(toolbarHit.expectedHandle)
  report.checks.push({
    name: 'Windows native hit-testing resolves the toolbar above the focused annotation canvas',
  })
  await toolbar.getByRole('button', { name: '操作桌面', exact: true }).click()
  await expect(toolbar.getByRole('button', { name: '继续批注' })).toBeVisible()
  const passthrough = await application.evaluate(
    async ({ BrowserWindow, screen }, annotationId) => {
      const overlay = BrowserWindow.fromId(annotationId)
      const bounds = overlay.getBounds()
      const probe = new BrowserWindow({
        x: bounds.x + 400,
        y: bounds.y + 280,
        width: 320,
        height: 220,
        frame: false,
        show: false,
        title: 'MindNotes QA click probe',
        webPreferences: { sandbox: true, nodeIntegration: false },
      })
      await probe.loadURL(
        'data:text/html,<body style="margin:0;background:%23dceeff"><button style="width:100vw;height:100vh" onclick="document.title=String(Number(document.title||0)%2B1)">Click probe</button><script>document.title="0"</script>'
      )
      probe.showInactive()
      overlay.moveTop()
      const area = probe.getContentBounds()
      const point = screen.dipToScreenPoint({ x: area.x + 150, y: area.y + 100 })
      return {
        focusable: overlay.isFocusable(),
        probeId: probe.id,
        probeHandle: probe.getNativeWindowHandle().readBigUInt64LE().toString(),
        overlayHandle: overlay.getNativeWindowHandle().readBigUInt64LE().toString(),
        point,
      }
    },
    annotationWindowId
  )
  expect(passthrough.focusable).toBe(false)
  const nativeClick = (expectedHandle) => `
    Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices;
      public class MindNotesQAMouse {
        [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
        [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
        [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
        [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
        [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT point);
        [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr handle,uint flags);
        [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr handle,IntPtr after,int x,int y,int width,int height,uint flags);
        [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra);
      }'
    [MindNotesQAMouse]::SetProcessDPIAware() | Out-Null
    $oldCursor = New-Object MindNotesQAMouse+POINT
    if (![MindNotesQAMouse]::GetCursorPos([ref]$oldCursor)) { throw 'Cannot locate pointer' }
    $probe = [IntPtr]${passthrough.probeHandle}
    $overlay = [IntPtr]${passthrough.overlayHandle}
    if (![MindNotesQAMouse]::SetWindowPos($probe,$overlay,0,0,0,0,19)) { throw 'Cannot position the probe below the overlay' }
    try {
      $target = New-Object MindNotesQAMouse+POINT
      $timer = [System.Diagnostics.Stopwatch]::StartNew()
      do {
        if ($timer.ElapsedMilliseconds -ge 2000) { throw "Cannot reach test handle ${expectedHandle}, actual $handle at $($target.X),$($target.Y)" }
        Start-Sleep -Milliseconds 40
        if (![MindNotesQAMouse]::SetCursorPos(${passthrough.point.x},${passthrough.point.y})) { continue }
        if (![MindNotesQAMouse]::GetCursorPos([ref]$target)) { continue }
        $handle = [MindNotesQAMouse]::GetAncestor([MindNotesQAMouse]::WindowFromPoint($target),2).ToInt64()
      } until ($handle -eq ${expectedHandle})
      [MindNotesQAMouse]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
      [MindNotesQAMouse]::mouse_event(4,0,0,0,[UIntPtr]::Zero)
    } finally {
      [MindNotesQAMouse]::SetCursorPos($oldCursor.X,$oldCursor.Y) | Out-Null
    }`
  const clickWindow = (handle) =>
    execFileSync(
      'pwsh.exe',
      ['-NoProfile', '-WindowStyle', 'Hidden', '-Command', nativeClick(handle)],
      {
        windowsHide: true,
      }
    )
  clickWindow(passthrough.probeHandle)
  await expect
    .poll(() =>
      application.evaluate(
        ({ BrowserWindow }, id) =>
          BrowserWindow.fromId(id).webContents.executeJavaScript('document.title'),
        passthrough.probeId
      )
    )
    .toBe('1')
  await toolbar.getByRole('button', { name: '继续批注', exact: true }).click()
  clickWindow(passthrough.overlayHandle)
  const captureProbeClicks = await application.evaluate(
    ({ BrowserWindow }, id) =>
      BrowserWindow.fromId(id).webContents.executeJavaScript('document.title'),
    passthrough.probeId
  )
  expect(captureProbeClicks).toBe('1')
  await application.evaluate(
    ({ BrowserWindow }, id) => BrowserWindow.fromId(id).destroy(),
    passthrough.probeId
  )
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(2)
  await toolbar.getByRole('button', { name: '撤销', exact: true }).click()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(1)
  await toolbar.getByRole('button', { name: '撤销', exact: true }).click()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(0)
  await toolbar.getByRole('button', { name: '重做', exact: true }).click()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(1)
  await annotation.screenshot({ path: path.join(qa, 'annotation.png'), omitBackground: true })
  report.checks.push({
    name: 'transparent annotation canvas, native passthrough, floating toolbar undo and redo',
    transparent,
    passthrough,
  })

  await toolbar.getByRole('button', { name: '导出当前画布' }).click()
  await expect(annotation.getByRole('dialog', { name: '文件操作' })).toBeVisible()
  await annotation.keyboard.press('Escape')
  await expect(annotation.getByRole('dialog', { name: '文件操作' })).toBeHidden()
  await toolbar.getByRole('button', { name: '清空当前画布' }).click()
  await expect(annotation.getByRole('dialog')).toBeVisible()
  await annotation.getByRole('button', { name: '取消', exact: true }).click()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(1)
  await toolbar.evaluate(async () => {
    const bridge = window.mindnotesDesktop
    await Promise.all([
      bridge.command('board'),
      bridge.canvasCommand({ type: 'undo' }, 'annotation'),
    ])
  })
  await expect(toolbar.getByRole('button', { name: '白板', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true'
  )
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('8 个元素')
  await toolbar.getByRole('button', { name: '收起悬浮白板' }).click()
  await expect(toolbar.getByRole('button', { name: '展开悬浮白板' })).toBeVisible()
  const visibleAfterCollapse = await application.evaluate(({ BrowserWindow }) =>
    BrowserWindow.getAllWindows()
      .filter((window) => window.isVisible())
      .map((window) => window.getTitle())
  )
  expect(visibleAfterCollapse).toHaveLength(1)
  report.checks.push({
    name: 'annotation dialogs work, board content is isolated, and collapse leaves only the launcher',
  })
  await closeIsolatedApp()

  ;({ toolbar, board, annotation } = await launch())
  await toolbar.getByRole('button', { name: '展开悬浮白板' }).click()
  await toolbar.getByRole('button', { name: '白板', exact: true }).click()
  await expect(board.getByRole('status', { name: '应用状态' })).toContainText('8 个元素')
  await toolbar.getByRole('button', { name: '屏幕批注', exact: true }).click()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.elementCount))
    )
    .toBe(1)
  report.checks.push({
    name: 'independent board and annotation contents both survive native app restart',
  })
  await application.evaluate(({ BrowserWindow, dialog, ipcMain }, evidencePath) => {
    const target = BrowserWindow.getAllWindows().find((window) =>
      window.getTitle().includes('屏幕批注')
    ).webContents
    const originalSend = target.send.bind(target)
    const originalDialog = dialog.showMessageBox
    const answers = [0, 1]
    const missed = []
    let retryId
    ipcMain.on('desktop:flush-complete', (event, requestId, saved) => {
      if (event.sender === target && requestId === retryId && saved === true) {
        process
          .getBuiltinModule('fs')
          .writeFileSync(evidencePath, JSON.stringify({ missed, retryId }))
      }
    })
    target.send = (channel, ...args) => {
      if (channel === 'desktop:canvas-action' && args[0]?.type === 'flush') {
        if (missed.length < 2) {
          missed.push(args[0].requestId)
          return
        }
        retryId = args[0].requestId
      }
      return originalSend(channel, ...args)
    }
    dialog.showMessageBox = async (options) => {
      if (options.cancelId !== 0 || options.defaultId !== 0) throw new Error('Unsafe quit default')
      const response = answers.shift()
      if (!answers.length) {
        dialog.showMessageBox = originalDialog
      }
      return { response, checkboxChecked: false }
    }
  }, retryEvidence)
  await toolbar.evaluate(() => window.mindnotesDesktop.command('quit'))
  await expect(annotation.locator('#main-canvas')).toBeVisible()
  await expect(toolbar.getByRole('status')).toContainText('保存失败')
  expect(
    await application.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows().length)
  ).toBe(3)
  await closeIsolatedApp(toolbar)
  const retry = JSON.parse(await readFile(retryEvidence, 'utf8'))
  expect(retry.missed).toHaveLength(2)
  expect(retry.retryId).toBeGreaterThan(Math.max(...retry.missed))
  report.checks.push({ name: 'quit timeouts retain the workspace until a confirmed retry', retry })

  ;({ toolbar, board } = await launch())
  await toolbar.evaluate(() => window.mindnotesDesktop.command('board'))
  await expect(board.locator('#main-canvas')).toBeVisible()
  await application.evaluate(({ BrowserWindow, dialog, ipcMain }) => {
    const target = BrowserWindow.getAllWindows().find((window) =>
      window.getTitle().includes('独立白板')
    ).webContents
    const originalSend = target.send.bind(target)
    target.send = (channel, ...args) => {
      if (channel === 'desktop:canvas-action' && args[0]?.type === 'flush') {
        ipcMain.emit('desktop:flush-complete', { sender: target }, args[0].requestId, false)
        return
      }
      return originalSend(channel, ...args)
    }
    let cancelled = false
    dialog.showMessageBox = async (options) => {
      if (options.buttons[2] !== '不保存并退出') throw new Error('Missing discard option')
      const response = cancelled ? 2 : options.cancelId
      cancelled = true
      return { response, checkboxChecked: false }
    }
  })
  await toolbar.evaluate(() => window.mindnotesDesktop.command('quit'))
  await expect(toolbar.getByRole('status')).toContainText('保存失败')
  await toolbar.getByRole('button', { name: '导出当前画布' }).click()
  await expect(board.getByRole('dialog', { name: '文件操作' })).toBeVisible()
  await closeIsolatedApp(toolbar)
  report.checks.push({ name: 'failed saves allow export, then explicit discard on quit' })
  report.success = true
} catch (error) {
  report.success = false
  report.error = error.stack
  console.error(error)
} finally {
  if (application) await closeIsolatedApp().catch((error) => report.diagnostics.push(error.message))
  report.finishedAt = new Date().toISOString()
  await writeFile(path.join(qa, 'report.json'), JSON.stringify(report, null, 2))
  console.log(
    JSON.stringify({
      success: report.success,
      checks: report.checks.length,
      diagnostics: report.diagnostics,
      report: path.join(qa, 'report.json'),
    })
  )
}
if (!report.success) process.exitCode = 1
