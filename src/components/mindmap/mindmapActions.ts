import {
  createMindmapTopic,
  getMindmapTopics,
  getSelectedMindmapTopic,
  layoutMindmap,
  TOPIC_HEIGHT,
  TOPIC_WIDTH,
} from '../../core/mindmap'
import type { CanvasElement } from '../../core/model'
import { useAppStore } from '../../store/appStore'
import { createRuntimeId } from '../../store/runtimeId'
import { isElementLayerEditable } from '../../store/layers'
import { getMainCanvas, getVisibleCanvasViewport } from '../canvas/viewport'
import { useViewStore } from '../../store/useViewStore'
import { getContentBounds } from '../../canvas/canvasUtils'
import { useToastStore } from '../../store/toastStore'
import { snapshot } from '../../store/helpers'

export const CREATE_MINDMAP_EVENT = 'mindnotes:create-mindmap'

function fitMindmap(elements: CanvasElement[]) {
  const view = useViewStore.getState()
  view.zoomToFit(getContentBounds(elements))
  if (useViewStore.getState().viewBox.zoom <= 1) return
  const viewport = getVisibleCanvasViewport(getMainCanvas())
  view.setViewBox({
    x: viewport.centerX - viewport.width / 2,
    y: viewport.centerY - viewport.height / 2,
    zoom: 1,
  })
}

function selectTopic(elements: CanvasElement[]) {
  const topics = getMindmapTopics(elements)
  const topic = topics[topics.length - 1]
  if (!topic) return
  const state = useAppStore.getState()
  state.setSelectedIds([topic.shape.id, topic.text.id])
  state.setTool('select')
  document.getElementById('main-canvas')?.focus()
}

export function createMindmap() {
  const viewport = getVisibleCanvasViewport(getMainCanvas())
  const existing = getContentBounds(useAppStore.getState().elements)
  const x = existing ? existing.x + existing.w + 120 : viewport.centerX - TOPIC_WIDTH / 2
  const y = viewport.centerY - TOPIC_HEIGHT / 2
  const added = createMindmapTopic(createRuntimeId('root'), '中心主题', x, y)
  if (!useAppStore.getState().addElements(added)) return false
  selectTopic(added)
  fitMindmap(added)
  return true
}

export function addMindmapTopic(kind: 'child' | 'sibling') {
  const state = useAppStore.getState()
  const topics = getMindmapTopics(state.elements)
  const selected = getSelectedMindmapTopic(state.elements, state.selectedIds)
  if (!selected) return false
  const parent =
    kind === 'sibling' ? topics.find((topic) => topic.shape.id === selected.parentId) : selected
  if (!parent) {
    useToastStore.getState().show('中心主题没有同级主题，请添加子主题', 'info')
    return false
  }
  if (!isElementLayerEditable(parent.shape, state.layers) || parent.shape.locked) return false
  const siblings = topics.filter((topic) => topic.parentId === parent.shape.id)
  const added = createMindmapTopic(
    createRuntimeId('node'),
    kind === 'child' ? '子主题' : '同级主题',
    parent.shape.x + TOPIC_WIDTH + 96,
    parent.shape.y + siblings.length * (TOPIC_HEIGHT + 32),
    parent,
    siblings.length
  )
  const layered = added.map((element) => ({
    ...element,
    layerId: parent.shape.layerId ?? state.activeLayerId,
  }))
  const next = layoutMindmap([...state.elements, ...layered], parent.shape.id)
  // Reflowing locked descendants would violate normal canvas editability.
  if (
    next.some(
      (element, index) =>
        index < state.elements.length &&
        element !== state.elements[index] &&
        (!isElementLayerEditable(state.elements[index], state.layers) ||
          state.elements[index].locked)
    )
  )
    return false
  state.commitElements(next, {
    action: {
      type: 'snapshot',
      before: snapshot(state.elements),
      after: snapshot(next),
      label: kind === 'child' ? '添加子主题' : '添加同级主题',
      affectedIds: next
        .filter((element, index) => element !== state.elements[index])
        .map((element) => element.id),
    },
  })
  selectTopic(layered)
  fitMindmap(next.filter((element, index) => element !== state.elements[index]))
  return true
}

export function arrangeMindmap() {
  const state = useAppStore.getState()
  const selected = getSelectedMindmapTopic(state.elements, state.selectedIds)
  if (!selected) return false
  const next = layoutMindmap(state.elements, selected.shape.id)
  if (next === state.elements) return false
  if (
    next.some(
      (element, index) =>
        element !== state.elements[index] &&
        (!isElementLayerEditable(state.elements[index], state.layers) ||
          state.elements[index].locked)
    )
  ) {
    useToastStore.getState().show('导图包含锁定内容，请先解锁再整理', 'warning')
    return false
  }
  state.commitElements(next, {
    action: {
      type: 'snapshot',
      before: snapshot(state.elements),
      after: snapshot(next),
      label: '整理思维导图',
      affectedIds: next
        .filter((element, index) => element !== state.elements[index])
        .map((element) => element.id),
    },
  })
  return true
}
