import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { DesktopBridge, DesktopState } from '../../application/ports/desktopBridge'
import { useAppStore } from '../../store/appStore'
import FloatingToolbar, { DesktopBoardHeader } from './FloatingToolbar'

const primary = { id: 11, label: 'Laptop', primary: true, selected: true, scale: 1.5 }
const secondary = { id: 22, label: 'Projector', primary: false, selected: false, scale: 1 }
const session: DesktopState = {
  mode: 'board',
  expanded: true,
  passthrough: false,
  shortcutAvailable: true,
  tool: 'pen',
  brush: 'pen',
  color: '#112233',
  size: 4,
  canClear: false,
  canUndo: false,
  canRedo: false,
  elementCount: 0,
  saveStatus: 'idle',
  displays: [primary, secondary],
  activeDisplayId: primary.id,
}

async function renderToolbar(initial = session) {
  let update: (next: DesktopState) => void
  const bridge: DesktopBridge = {
    role: 'toolbar',
    getState: async () => initial,
    command: vi.fn(async () => {}),
    canvasCommand: vi.fn(async () => {}),
    publishCanvasState: vi.fn(),
    completeFlush: vi.fn(),
    onState: (listener) => {
      update = listener
      return vi.fn()
    },
    onCanvasCommand: vi.fn(),
  }
  window.mindnotesDesktop = bridge
  render(<FloatingToolbar />)
  await screen.findByRole('group', { name: '会话屏幕' })
  return { bridge, publish: (next: DesktopState) => act(() => update(next)) }
}

afterEach(() => {
  delete window.mindnotesDesktop
})

describe('desktop session controls', () => {
  it('prevents empty selections and discards a cancelled change without moving the session', async () => {
    const { bridge } = await renderToolbar()
    const first = screen.getByLabelText<HTMLInputElement>('主屏')
    const board = screen.getByRole('button', { name: '白板' })
    fireEvent.click(first)
    expect(screen.getByText('至少选择一块屏幕')).toBeTruthy()
    expect(screen.getByRole('button', { name: '应用' }).matches(':disabled')).toBe(true)
    expect(board.matches(':disabled')).toBe(true)
    expect(screen.getByLabelText('画笔类型').matches(':disabled')).toBe(true)
    fireEvent.click(screen.getByLabelText('显示器 2'))
    fireEvent.click(screen.getByRole('button', { name: '取消' }))
    expect(first.checked).toBe(true)
    expect(board.matches(':disabled')).toBe(false)
    expect(bridge.command).not.toHaveBeenCalled()
  })

  it('submits a single move and routes new brush commands to the confirmed display', async () => {
    const { bridge, publish } = await renderToolbar()
    fireEvent.click(screen.getByLabelText('显示器 2'))
    fireEvent.click(screen.getByLabelText('主屏'))
    publish({ ...session, saveStatus: 'saving' })
    await act(async () => {
      fireEvent.click(screen.getByRole('button', { name: '应用' }))
    })
    expect(bridge.command).toHaveBeenCalledExactlyOnceWith({ type: 'displays', ids: [22] })
    publish({
      ...session,
      displays: [
        { ...primary, selected: false },
        { ...secondary, selected: true },
      ],
      activeDisplayId: secondary.id,
    })
    expect(screen.getByText('当前绘制 · 显示器 2')).toBeTruthy()
    fireEvent.change(screen.getByLabelText('画笔类型'), { target: { value: 'pencil' } })
    expect(bridge.canvasCommand).toHaveBeenCalledWith(
      { type: 'brush', brush: 'pencil' },
      'board',
      22
    )
  })

  it('drops a stale draft after disconnect and keeps the only remaining screen checked', async () => {
    const { publish } = await renderToolbar()
    fireEvent.click(screen.getByLabelText('显示器 2'))
    publish({ ...session, displays: [primary] })
    const first = screen.getByLabelText<HTMLInputElement>('主屏')
    expect(first.disabled && first.checked).toBe(true)
    expect(screen.queryByRole('button', { name: '应用' })).toBeNull()
    expect(screen.queryByLabelText('显示器 2')).toBeNull()
  })

  it('keeps only paper and background color controls on the board itself', () => {
    useAppStore.setState({ backgroundStyle: 'plain', bgColor: '#fff' })
    const { container } = render(<DesktopBoardHeader />)
    expect(container.querySelectorAll('button, select, input')).toHaveLength(2)
    const color = screen.getByLabelText<HTMLInputElement>('白板颜色')
    expect(color.value).toBe('#ffffff')
    fireEvent.change(screen.getByLabelText('白板材质'), { target: { value: 'dots' } })
    fireEvent.change(color, { target: { value: '#cceeff' } })
    expect(useAppStore.getState()).toMatchObject({ backgroundStyle: 'dots', bgColor: '#cceeff' })
  })
})
