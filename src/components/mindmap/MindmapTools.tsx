import { useEffect } from 'react'
import { GitBranch, ListPlus, Network, Plus, Workflow } from 'lucide-react'
import { useAppStore } from '../../store/appStore'
import { getSelectedMindmapTopic } from '../../core/mindmap'
import {
  addMindmapTopic,
  arrangeMindmap,
  CREATE_MINDMAP_EVENT,
  createMindmap,
} from './mindmapActions'

export default function MindmapTools({ visible = true }: { visible?: boolean }) {
  const elements = useAppStore((state) => state.elements)
  const selectedIds = useAppStore((state) => state.selectedIds)
  const topic = getSelectedMindmapTopic(elements, selectedIds)

  useEffect(() => {
    const create = () => {
      createMindmap()
    }
    const handleKey = (event: KeyboardEvent) => {
      if (
        event.defaultPrevented ||
        event.ctrlKey ||
        event.metaKey ||
        event.altKey ||
        event.isComposing
      )
        return
      if (
        (event.target as HTMLElement | null)?.id !== 'main-canvas' ||
        document.querySelector('[role="dialog"]')
      )
        return
      const state = useAppStore.getState()
      if (state.activeTextEditingId || !getSelectedMindmapTopic(state.elements, state.selectedIds))
        return
      if (event.key === 'Tab' && !event.shiftKey) {
        event.preventDefault()
        addMindmapTopic('child')
      }
      if (event.key === 'Enter' && !event.shiftKey) {
        event.preventDefault()
        addMindmapTopic('sibling')
      }
    }
    window.addEventListener(CREATE_MINDMAP_EVENT, create)
    window.addEventListener('keydown', handleKey)
    return () => {
      window.removeEventListener(CREATE_MINDMAP_EVENT, create)
      window.removeEventListener('keydown', handleKey)
    }
  }, [])

  if (!visible) return null

  return (
    <aside className="mindmap-tools" aria-label="思维导图工具">
      {!topic ? (
        <button type="button" className="mindmap-create" onClick={() => createMindmap()}>
          <Network size={17} />
          思维导图
          <Plus size={14} />
        </button>
      ) : (
        <>
          <span className="mindmap-tools-label">
            <Network size={16} />
            主题
          </span>
          <button type="button" title="添加子主题 · Tab" onClick={() => addMindmapTopic('child')}>
            <GitBranch size={16} />
            子主题<kbd>Tab</kbd>
          </button>
          <button
            type="button"
            title="添加同级主题 · Enter"
            disabled={!topic.parentId}
            onClick={() => addMindmapTopic('sibling')}
          >
            <ListPlus size={16} />
            同级<kbd>↵</kbd>
          </button>
          <button type="button" title="自动整理当前导图" onClick={() => arrangeMindmap()}>
            <Workflow size={16} />
            整理
          </button>
          <span className="mindmap-edit-hint">双击主题编辑文字</span>
        </>
      )}
    </aside>
  )
}
