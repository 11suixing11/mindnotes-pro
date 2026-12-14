import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { addMindmapTopic, arrangeMindmap, createMindmap } from './mindmapActions'
import { getMindmapTopics } from '../../core/mindmap'
import { useAppStore } from '../../store/appStore'
import { createDefaultLayer } from '../../store/layers'
import { createCanvasBackup, parseCanvasImportJSON } from '../../store/backup'
import { createBlankDocument } from '../../store/slices/documentRecords'

describe('mindmap canvas commands', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    const layer = createDefaultLayer()
    useAppStore.setState({
      layers: [layer],
      activeLayerId: layer.id,
      selectedIds: [],
      undoStack: [],
      redoStack: [],
      loaded: true,
    })
    useAppStore.getState().restoreElementsSnapshot([], [])
  })

  afterEach(() => {
    vi.clearAllTimers()
    vi.useRealTimers()
  })

  it('creates children and siblings as atomic undo steps and round-trips a backup', () => {
    expect(createMindmap()).toBe(true)
    expect(addMindmapTopic('child')).toBe(true)
    expect(addMindmapTopic('sibling')).toBe(true)
    const state = useAppStore.getState()
    expect(getMindmapTopics(state.elements)).toHaveLength(3)
    expect(state.undoStack).toHaveLength(3)
    const before = structuredClone(state.elements)
    state.undo()
    expect(getMindmapTopics(useAppStore.getState().elements)).toHaveLength(2)
    useAppStore.getState().redo()
    expect(useAppStore.getState().elements).toEqual(before)
    const backup = createCanvasBackup({
      ...createBlankDocument(),
      elements: before,
      layers: state.layers,
      activeLayerId: state.activeLayerId,
    })
    const imported = parseCanvasImportJSON(JSON.stringify(backup))
    expect(getMindmapTopics(imported.elements)).toHaveLength(3)
  })

  it('refuses to reflow a locked descendant and preserves history and geometry', () => {
    createMindmap()
    addMindmapTopic('child')
    const state = useAppStore.getState()
    const topics = getMindmapTopics(state.elements)
    state.updateElement(topics[1].shape.id, (element) => ({ ...element, locked: true }))
    state.setSelectedIds([topics[0].shape.id, topics[0].text.id])
    const before = useAppStore.getState().elements
    const historyLength = useAppStore.getState().undoStack.length
    expect(addMindmapTopic('child')).toBe(false)
    expect(arrangeMindmap()).toBe(false)
    expect(useAppStore.getState().elements).toBe(before)
    expect(useAppStore.getState().undoStack).toHaveLength(historyLength)
  })

  it('keeps redo when arranging an already positioned root', () => {
    createMindmap()
    const state = useAppStore.getState()
    const rootIds = state.selectedIds
    addMindmapTopic('child')
    state.undo()
    state.setSelectedIds(rootIds)
    const before = useAppStore.getState()
    expect(arrangeMindmap()).toBe(false)
    expect(useAppStore.getState().undoStack).toBe(before.undoStack)
    expect(useAppStore.getState().redoStack).toBe(before.redoStack)
    state.redo()
    expect(getMindmapTopics(useAppStore.getState().elements)).toHaveLength(2)
  })

  it('allows a new leaf when the locked root and its branch stay in place', () => {
    createMindmap()
    addMindmapTopic('child')
    const state = useAppStore.getState()
    const [root, child] = getMindmapTopics(state.elements)
    state.updateElement(root.shape.id, (element) => ({ ...element, locked: true }))
    state.updateElement(child.connector!.id, (element) => ({ ...element, locked: true }))
    const before = useAppStore.getState().elements
    expect(addMindmapTopic('child')).toBe(true)
    before.forEach((element, index) => expect(useAppStore.getState().elements[index]).toBe(element))
  })

  it('duplicates a root independently and pastes a connected tree with fresh IDs', () => {
    createMindmap()
    const state = useAppStore.getState()
    const original = getMindmapTopics(state.elements)[0]
    state.duplicateSelected()
    const [root, copy] = getMindmapTopics(useAppStore.getState().elements)
    expect(root.text).toBe(original.text)
    expect(copy.shape.groupId).not.toBe(root.shape.groupId)
    state.setSelectedIds([copy.text.id])
    expect(addMindmapTopic('child')).toBe(true)
    const elements = useAppStore.getState().elements
    expect(getMindmapTopics(elements)[2].parentId).toBe(copy.shape.id)
    state.setSelectedIds(elements.slice(2).map((element) => element.id))
    state.copySelected()
    state.paste()
    state.paste()
    const pasted = useAppStore.getState().elements
    const topics = getMindmapTopics(pasted)
    expect(topics).toHaveLength(7)
    expect(new Set(pasted.map((element) => element.id)).size).toBe(pasted.length)
    for (const index of [4, 6]) {
      const topic = topics[index]
      expect(topic.parentId).toBe(topics[index - 1].shape.id)
      expect(topic.connector?.endBinding?.targetId).toBe(topic.shape.id)
      expect(topic.text.groupId).toBe(topic.shape.id)
    }
  })
})
