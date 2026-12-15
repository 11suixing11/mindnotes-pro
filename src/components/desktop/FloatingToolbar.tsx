import { useState } from 'react'
import {
  ArrowUpRight,
  Circle,
  Download,
  Eraser,
  GripVertical,
  Minus,
  Monitor,
  Move,
  MousePointer2,
  Network,
  PenLine,
  Power,
  Redo2,
  Square,
  Trash2,
  Type,
  Undo2,
  Presentation,
} from 'lucide-react'
import type {
  DesktopPanel,
  DesktopState,
  DesktopToolbarCommand,
  DesktopTool,
} from '../../application/ports/desktopBridge'
import type { BrushType, CanvasBackgroundStyle } from '../../store/types'
import { BRUSH_PRESETS } from '../../canvas/brushPresets'
import { useAppStore } from '../../store/appStore'
import { useDesktopState } from './useDesktopState'

const TOOLS: Array<{ tool: DesktopTool; label: string; icon: typeof PenLine }> = [
  { tool: 'select', label: '选择', icon: MousePointer2 },
  { tool: 'pen', label: '画笔', icon: PenLine },
  { tool: 'eraser', label: '橡皮擦', icon: Eraser },
  { tool: 'pan', label: '平移画布', icon: Move },
  { tool: 'text', label: '文字', icon: Type },
  { tool: 'rectangle', label: '矩形', icon: Square },
  { tool: 'circle', label: '圆形', icon: Circle },
  { tool: 'line', label: '直线', icon: Minus },
  { tool: 'arrow', label: '箭头', icon: ArrowUpRight },
]
const COLORS = ['#e5484d', '#f5a524', '#30a46c', '#0091ff', '#8e4ec6', '#202020', '#ffffff']
const WIDTHS = [2, 4, 8, 12, 16]

function displayName(primary: boolean, index: number) {
  return primary ? '主屏' : `显示器 ${index + 1}`
}

function SessionControls({ state }: { state: DesktopState }) {
  const selected = state.displays.filter((display) => display.selected).map((display) => display.id)
  const [draft, setDraft] = useState(selected)
  const [applying, setApplying] = useState(false)
  const changed = draft.length !== selected.length || draft.some((id) => !selected.includes(id))
  const active = state.displays.findIndex((display) => display.id === state.activeDisplayId)
  const apply = async () => {
    if (!draft.length || !changed || applying) return
    setApplying(true)
    try {
      await window.mindnotesDesktop?.command({ type: 'displays', ids: draft })
    } finally {
      setDraft(selected)
      setApplying(false)
    }
  }
  return (
    <>
      <div className="floating-display-row" role="group" aria-label="会话屏幕">
        <span className="floating-display-title">
          <Monitor size={15} /> 会话屏幕
        </span>
        <div className="floating-display-list">
          {state.displays.map((display, index) => (
            <label
              key={display.id}
              className="floating-display-option"
              title={`${display.label} · 缩放 ${Math.round(display.scale * 100)}%`}
            >
              <input
                type="checkbox"
                checked={draft.includes(display.id)}
                disabled={applying || state.displays.length === 1}
                onChange={(event) =>
                  setDraft(
                    event.currentTarget.checked
                      ? [...draft, display.id]
                      : draft.filter((id) => id !== display.id)
                  )
                }
                aria-label={displayName(display.primary, index)}
              />
              <strong>{displayName(display.primary, index)}</strong>
              <small>{display.label}</small>
            </label>
          ))}
        </div>
        {changed ? (
          <div className="floating-display-actions">
            {draft.length === 0 && <span>至少选择一块屏幕</span>}
            <button type="button" disabled={applying} onClick={() => setDraft(selected)}>
              取消
            </button>
            <button
              type="button"
              className="apply-displays"
              disabled={!draft.length || applying}
              onClick={() => void apply()}
            >
              {applying ? '切换中' : '应用'}
            </button>
          </div>
        ) : active >= 0 ? (
          <span className="floating-display-current">
            当前绘制 · {displayName(state.displays[active].primary, active)}
          </span>
        ) : null}
      </div>
      <fieldset className="floating-controls" disabled={changed || applying}>
        <DrawingControls state={state} />
      </fieldset>
    </>
  )
}

export default function FloatingToolbar() {
  const state = useDesktopState()
  const bridge = window.mindnotesDesktop

  if (!state.expanded)
    return (
      <div className="floating-launcher-wrap">
        <button
          className="floating-launcher"
          type="button"
          onClick={() => void bridge?.command('expand')}
          aria-label="展开悬浮白板"
          title="展开悬浮白板 · Ctrl+Alt+W 呼出/收起"
        >
          <PenLine size={27} />
        </button>
        <span className="launcher-grip desktop-drag" title="拖动悬浮按钮" aria-hidden="true">
          <GripVertical size={15} />
        </span>
      </div>
    )

  return (
    <section className="floating-toolbar" aria-label="悬浮白板工具栏">
      <header className="floating-toolbar-header desktop-drag">
        <span className="floating-brand">
          <span className="floating-logo">M</span> MindNotes <small>随手写，随时讲</small>
        </span>
        <div className="floating-window-actions desktop-no-drag">
          <span className="floating-shortcut">
            {state.shortcutAvailable ? 'Ctrl+Alt+W' : '使用托盘呼出'}
          </span>
          <button
            type="button"
            title="收起为悬浮按钮"
            aria-label="收起悬浮白板"
            onClick={() => void bridge?.command('collapse')}
          >
            <Minus size={16} />
          </button>
          <button
            type="button"
            title="退出"
            aria-label="退出悬浮白板"
            onClick={() => void bridge?.command('quit')}
          >
            <Power size={15} />
          </button>
        </div>
      </header>

      <SessionControls
        key={state.displays.map(({ id, selected }) => `${id}-${selected}`).join(',')}
        state={state}
      />
    </section>
  )
}

function DrawingControls({ state }: { state: DesktopState }) {
  const bridge = window.mindnotesDesktop
  const send = (command: DesktopToolbarCommand) => {
    void bridge?.canvasCommand(command, state.mode, state.activeDisplayId)
  }
  return (
    <>
      <div className="floating-tools-row">
        <div className="floating-modes" aria-label="工作模式">
          <button
            type="button"
            className={state.mode === 'annotation' ? 'active' : ''}
            aria-pressed={state.mode === 'annotation'}
            onClick={() => void bridge?.command('annotation')}
          >
            <Monitor size={17} />
            屏幕批注
          </button>
          <button
            type="button"
            className={state.mode === 'board' ? 'active' : ''}
            aria-pressed={state.mode === 'board'}
            onClick={() => void bridge?.command('board')}
          >
            <Presentation size={17} />
            白板
          </button>
        </div>
        <span className="floating-separator" />
        <div className="floating-drawing-tools" role="toolbar" aria-label="悬浮绘图工具">
          {TOOLS.map(({ tool, label, icon: Icon }) => (
            <button
              key={tool}
              type="button"
              aria-label={label}
              title={label}
              aria-pressed={state.tool === tool && !state.passthrough}
              className={state.tool === tool && !state.passthrough ? 'active' : ''}
              onClick={() => send({ type: 'tool', tool })}
            >
              <Icon size={20} />
            </button>
          ))}
        </div>
        <span className="floating-separator" />
        <button
          type="button"
          className="floating-mindmap"
          onClick={() => send({ type: 'mindmap' })}
          title="创建可编辑思维导图"
        >
          <Network size={19} />
          导图
        </button>
        <select
          aria-label="更多工具"
          value=""
          onChange={(event) =>
            send({ type: event.currentTarget.value as DesktopPanel | 'arrange' })
          }
        >
          <option value="" disabled>
            更多
          </option>
          <option value="arrange" disabled={state.mode !== 'board'}>
            整理导图
          </option>
          <option value="templates">模板库</option>
          <option value="layers">图层</option>
          <option value="input">笔输入设置</option>
        </select>
      </div>

      <div className="floating-options-row">
        <div className="floating-colors" role="group" aria-label="绘图颜色">
          {COLORS.map((color) => (
            <button
              type="button"
              key={color}
              aria-label={`颜色 ${color}`}
              title={color}
              aria-pressed={state.color.toLowerCase() === color}
              style={{ background: color }}
              onClick={() => send({ type: 'color', color })}
            />
          ))}
          <input
            type="color"
            aria-label="自定义绘图颜色"
            title="自定义绘图颜色"
            value={state.color || '#202020'}
            onChange={(event) => send({ type: 'color', color: event.currentTarget.value })}
          />
        </div>
        <select
          aria-label="画笔类型"
          value={state.brush}
          onChange={(event) => send({ type: 'brush', brush: event.target.value as BrushType })}
        >
          {BRUSH_PRESETS.map((brush) => (
            <option key={brush.id} value={brush.id}>
              {brush.label}
            </option>
          ))}
        </select>
        <select
          aria-label="笔画粗细"
          value={state.size}
          onChange={(event) => send({ type: 'size', size: Number(event.target.value) })}
        >
          <option value={2}>细 2</option>
          <option value={4}>中 4</option>
          <option value={8}>粗 8</option>
          <option value={12}>加粗 12</option>
          <option value={16}>特粗 16</option>
          {!WIDTHS.includes(state.size) && <option value={state.size}>{state.size} 像素</option>}
        </select>
        <span className="floating-separator" />
        <button
          type="button"
          aria-label="撤销"
          title="撤销"
          disabled={!state.canUndo}
          onClick={() => send({ type: 'undo' })}
        >
          <Undo2 size={18} />
        </button>
        <button
          type="button"
          aria-label="重做"
          title="重做"
          disabled={!state.canRedo}
          onClick={() => send({ type: 'redo' })}
        >
          <Redo2 size={18} />
        </button>
        <button
          type="button"
          aria-label="清空当前画布"
          title="清空当前画布"
          disabled={!state.canClear}
          onClick={() => send({ type: 'clear' })}
        >
          <Trash2 size={17} />
        </button>
        <button
          type="button"
          aria-label="导出当前画布"
          title="导出当前画布"
          onClick={() => send({ type: 'export' })}
        >
          <Download size={17} />
        </button>
        <button
          type="button"
          className={`floating-passthrough ${state.passthrough ? 'active' : ''}`}
          disabled={state.mode !== 'annotation'}
          aria-pressed={state.passthrough}
          title="Ctrl+Alt+D 切换鼠标穿透"
          onClick={() => void bridge?.command('passthrough')}
        >
          <MousePointer2 size={16} />
          {state.passthrough ? '继续批注' : '操作桌面'}
        </button>
        <span
          className={`floating-save ${state.saveStatus === 'error' ? 'error' : ''}`}
          role="status"
        >
          {state.saveStatus === 'error'
            ? '保存失败'
            : state.mode === 'idle'
              ? '就绪'
              : state.saveStatus === 'saving'
                ? '保存中'
                : '本地保存'}
        </span>
      </div>
    </>
  )
}

export function DesktopBoardHeader() {
  const backgroundStyle = useAppStore((state) => state.backgroundStyle)
  const bgColor = useAppStore((state) => state.bgColor)
  const inputColor = /^#[a-f\d]{3}$/i.test(bgColor) ? bgColor.replace(/[a-f\d]/gi, '$&$&') : bgColor
  return (
    <header className="desktop-board-header desktop-drag" aria-label="白板外观设置">
      <GripVertical size={15} aria-hidden="true" />
      <span>白板材质</span>
      <select
        className="desktop-no-drag"
        aria-label="白板材质"
        value={backgroundStyle}
        onChange={(event) =>
          useAppStore.getState().setBackgroundStyle(event.target.value as CanvasBackgroundStyle)
        }
      >
        <option value="plain">纯色</option>
        <option value="grid">方格</option>
        <option value="dots">点阵</option>
        <option value="ruled">横线</option>
        <option value="notebook">笔记本</option>
      </select>
      <label className="floating-board-color desktop-no-drag">
        底色
        <input
          type="color"
          value={/^#[a-f\d]{6}$/i.test(inputColor) ? inputColor : '#ffffff'}
          onChange={(event) => useAppStore.getState().setBgColor(event.target.value)}
          aria-label="白板颜色"
        />
      </label>
    </header>
  )
}
