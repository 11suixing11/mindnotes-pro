import type { Binding, CanvasElement } from '../types'
import { getMindmapCopyIds } from '../../core/mindmap'
import { moveElement } from '../types'
import { shallowClone } from '../helpers'
import { assignToWritableLayer, type CanvasElementRuleContext } from './canvasElementRules'
import { createRuntimeId } from '../runtimeId'

export interface OffsetCopyPlan {
  elements: CanvasElement[]
  ids: string[]
}

export function copySelectedElements(
  elements: CanvasElement[],
  selectedIds: string[]
): CanvasElement[] {
  const selected = new Set(selectedIds)
  return elements.filter((element) => selected.has(element.id)).map(shallowClone)
}

export function createOffsetCopyPlan(
  sourceElements: CanvasElement[],
  context: CanvasElementRuleContext,
  _timestamp: number,
  offset = 20
): OffsetCopyPlan {
  const elements: CanvasElement[] = []
  const ids: string[] = []
  const copiedIds = getMindmapCopyIds(sourceElements, () => createRuntimeId('copy'))
  const groups = new Map<string, string>()
  for (const element of sourceElements) {
    if (!copiedIds.has(element.id)) copiedIds.set(element.id, createRuntimeId(element.type))
    if (element.groupId && !groups.has(element.groupId))
      groups.set(element.groupId, copiedIds.get(element.groupId) ?? createRuntimeId('group'))
  }
  const copyBinding = (binding: Binding | undefined) => {
    const targetId = binding && copiedIds.get(binding.targetId)
    return binding && targetId ? { ...binding, targetId } : undefined
  }

  sourceElements.forEach((element) => {
    const id = copiedIds.get(element.id)
    if (!id) return
    const moved = moveElement({ ...shallowClone(element), id }, offset, offset)
    if (element.groupId) moved.groupId = groups.get(element.groupId)
    if (moved.type === 'shape') {
      if (moved.startBinding) moved.startBinding = copyBinding(moved.startBinding)
      if (moved.endBinding) moved.endBinding = copyBinding(moved.endBinding)
    }
    const copy = assignToWritableLayer(moved, context)
    if (!copy) return
    ids.push(id)
    elements.push(copy)
  })

  return { elements, ids }
}
