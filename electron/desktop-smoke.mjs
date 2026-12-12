import { _electron as electron, expect } from '@playwright/test'
import { createRequire } from 'node:module'
import path from 'node:path'
import { mkdir, writeFile } from 'node:fs/promises'
import { execFileSync } from 'node:child_process'

const require = createRequire(import.meta.url)
const root = process.cwd()
if (process.platform !== 'win32')
  throw new Error('This native passthrough smoke test requires Windows and PowerShell 7.')
const qa = path.join(root, 'temp', 'desktop-qa')
await mkdir(qa, { recursive: true })
const profile = path.join(qa, `profile-${Date.now()}`)
const report = { startedAt: new Date().toISOString(), checks: [], diagnostics: [] }
let application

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

  await toolbar.getByRole('button', { name: '白板', exact: true }).click()
  await expect(board.locator('#main-canvas')).toBeVisible()
  await expect
    .poll(() =>
      toolbar.evaluate(() => window.mindnotesDesktop.getState().then((state) => state.mode))
    )
    .toBe('board')
  await toolbar.getByRole('button', { name: '导图', exact: true }).click()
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
    }
  })
  expect(transparent.pixel[3]).toBe(0)
  expect(transparent.body).toBe('rgba(0, 0, 0, 0)')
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
        title: 'MindNotes QA click probe',
        webPreferences: { sandbox: true, nodeIntegration: false },
      })
      await probe.loadURL(
        'data:text/html,<body style="margin:0;background:%23dceeff"><button style="width:100vw;height:100vh" onclick="document.title=String(Number(document.title||0)%2B1)">Click probe</button><script>document.title="0"</script>'
      )
      probe.showInactive()
      overlay.moveTop()
      const point = screen.dipToScreenPoint({ x: bounds.x + 550, y: bounds.y + 380 })
      return { focusable: overlay.isFocusable(), probeId: probe.id, point }
    },
    annotationWindowId
  )
  expect(passthrough.focusable).toBe(false)
  const nativeClick = `Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class MindNotesQAMouse { [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; } [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p); [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y); [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra); }'; [MindNotesQAMouse]::SetProcessDPIAware() | Out-Null; $oldCursor = New-Object MindNotesQAMouse+POINT; [MindNotesQAMouse]::GetCursorPos([ref]$oldCursor) | Out-Null; [MindNotesQAMouse]::SetCursorPos(${passthrough.point.x},${passthrough.point.y}) | Out-Null; [MindNotesQAMouse]::mouse_event(2,0,0,0,[UIntPtr]::Zero); [MindNotesQAMouse]::mouse_event(4,0,0,0,[UIntPtr]::Zero); [MindNotesQAMouse]::SetCursorPos($oldCursor.X,$oldCursor.Y) | Out-Null`
  execFileSync('pwsh.exe', ['-NoProfile', '-WindowStyle', 'Hidden', '-Command', nativeClick], {
    windowsHide: true,
  })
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
  execFileSync('pwsh.exe', ['-NoProfile', '-WindowStyle', 'Hidden', '-Command', nativeClick], {
    windowsHide: true,
  })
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
  await toolbar.getByRole('button', { name: '白板', exact: true }).click()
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
  await application.close()
  application = null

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
  report.success = true
} catch (error) {
  report.success = false
  report.error = error.stack
  console.error(error)
} finally {
  if (application) await application.close().catch(() => {})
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
