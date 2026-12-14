import {
  ArrowUpRight,
  Circle,
  Download,
  Eraser,
  GripVertical,
  Minus,
  Monitor,
  MousePointer2,
  Network,
  PenLine,
  Power,
  Redo2,
  Square,
  Trash2,
  Type,
  Undo2,
  X,
  Presentation,
} from 'lucide-react'
import type { DesktopToolbarCommand, DesktopTool } from '../../application/ports/desktopBridge'
import { useDesktopState } from './useDesktopState'

const TOOLS: Array<{ tool: DesktopTool; label: string; icon: typeof PenLine }> = [
  { tool: 'select', label: '选择', icon: MousePointer2 },
  { tool: 'pen', label: '画笔', icon: PenLine },
  { tool: 'eraser', label: '橡皮擦', icon: Eraser },
  { tool: 'text', label: '文字', icon: Type },
  { tool: 'rectangle', label: '矩形', icon: Square },
  { tool: 'circle', label: '圆形', icon: Circle },
  { tool: 'arrow', label: '箭头', icon: ArrowUpRight },
]
const COLORS = ['#e5484d', '#f5a524', '#30a46c', '#0091ff', '#8e4ec6', '#202020', '#ffffff']
const WIDTHS = [2, 4, 8, 12, 16]

export default function FloatingToolbar() {
  const state = useDesktopState()
  const bridge = window.mindnotesDesktop
  const send = (command: DesktopToolbarCommand) => {
    void bridge?.canvasCommand(command, state.mode)
  }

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
      </div>
      <div className="floating-options-row">
        <div className="floating-colors" role="group" aria-label="批注颜色">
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
        </div>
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
          disabled={state.elementCount === 0}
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
    </section>
  )
}

export function DesktopBoardHeader() {
  return (
    <header className="desktop-board-header desktop-drag">
      <span>
        <span className="floating-logo">M</span> MindNotes{' '}
        <small>独立白板 · 自由绘图 / 思维导图</small>
      </span>
      <button
        className="desktop-no-drag"
        type="button"
        aria-label="收起独立白板"
        title="收起白板，返回桌面"
        onClick={() => void window.mindnotesDesktop?.command('collapse')}
      >
        <X size={18} />
      </button>
    </header>
  )
}
