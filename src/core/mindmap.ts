import type { CanvasElement, ShapeElement, TextElement } from './model'
import { moveElement, reconnectShape } from './geometry'

const TOPIC_PREFIX = 'mindmap-topic-'
export const TOPIC_WIDTH = 164
export const TOPIC_HEIGHT = 56
const HORIZONTAL_GAP = 96
const VERTICAL_GAP = 32
const BRANCH_COLORS = ['#0091ff', '#8e4ec6', '#30a46c', '#e5484d', '#e5a000']

export interface MindmapTopic {
  shape: ShapeElement
  text: TextElement
  parentId: string | null
  connector?: ShapeElement
}

export function getMindmapTopics(elements: CanvasElement[]): MindmapTopic[] {
  const texts = new Map<string, TextElement>()
  const connectors = new Map<string, ShapeElement>()
  for (const element of elements) {
    if (element.type === 'text' && element.groupId?.startsWith(TOPIC_PREFIX))
      texts.set(element.groupId, element)
    if (
      element.type === 'shape' &&
      element.kind === 'line' &&
      element.startBinding?.targetId.startsWith(TOPIC_PREFIX) &&
      element.endBinding &&
      element.id === `${element.endBinding.targetId}-branch`
    )
      connectors.set(element.endBinding.targetId, element)
  }
  const topics: MindmapTopic[] = []
  for (const element of elements) {
    if (
      element.type !== 'shape' ||
      element.kind !== 'rectangle' ||
      !element.id.startsWith(TOPIC_PREFIX)
    )
      continue
    const text = element.groupId ? texts.get(element.groupId) : undefined
    if (!text) continue
    const connector = connectors.get(element.id)
    topics.push({
      shape: element,
      text,
      connector,
      parentId: connector?.startBinding?.targetId ?? null,
    })
  }
  return topics
}

export function getMindmapCopyIds(elements: CanvasElement[], createId: () => string) {
  const ids = new Map<string, string>()
  for (const topic of getMindmapTopics(elements)) {
    const shapeId = `${TOPIC_PREFIX}${createId()}`
    ids.set(topic.shape.id, shapeId)
    ids.set(topic.text.id, `${shapeId}-text`)
    if (topic.connector) ids.set(topic.connector.id, `${shapeId}-branch`)
  }
  return ids
}

export function getSelectedMindmapTopic(
  elements: CanvasElement[],
  selectedIds: string[]
): MindmapTopic | undefined {
  const selected = new Set(selectedIds)
  return getMindmapTopics(elements).find(
    (topic) => selected.has(topic.shape.id) || selected.has(topic.text.id)
  )
}

export function createMindmapTopic(
  id: string,
  label: string,
  x: number,
  y: number,
  parent?: MindmapTopic,
  branchIndex = 0
): CanvasElement[] {
  const shapeId = `${TOPIC_PREFIX}${id}`
  const root = !parent
  const color = root
    ? '#5b5bd6'
    : parent.parentId
      ? parent.shape.color
      : BRANCH_COLORS[branchIndex % BRANCH_COLORS.length]
  const shape: ShapeElement = {
    type: 'shape',
    id: shapeId,
    groupId: shapeId,
    kind: 'rectangle',
    x,
    y,
    w: TOPIC_WIDTH,
    h: TOPIC_HEIGHT,
    color,
    fillColor: root ? '#eeeefa' : '#ffffff',
    size: root ? 2.5 : 2,
  }
  const text: TextElement = {
    type: 'text',
    id: `${shapeId}-text`,
    groupId: shapeId,
    x: x + 12,
    y: y + 16,
    width: TOPIC_WIDTH - 24,
    height: 26,
    content: label,
    originalContent: label,
    autoResize: false,
    fontSize: root ? 19 : 17,
    color: root ? '#3e3e9c' : '#202020',
    textAlign: 'center',
    fontWeight: root ? 'bold' : 'normal',
  }
  if (!parent) return [shape, text]
  const startX = parent.shape.x + parent.shape.w
  const startY = parent.shape.y + parent.shape.h / 2
  const connector: ShapeElement = {
    type: 'shape',
    id: `${shapeId}-branch`,
    kind: 'line',
    x: startX,
    y: startY,
    w: x - startX,
    h: y + TOPIC_HEIGHT / 2 - startY,
    color,
    size: 2,
    startBinding: { targetId: parent.shape.id, anchorX: 1, anchorY: 0.5 },
    endBinding: { targetId: shape.id, anchorX: 0, anchorY: 0.5 },
  }
  return [connector, shape, text]
}

/** Layout one selected tree, retaining freehand content and all other trees. */
export function layoutMindmap(elements: CanvasElement[], selectedTopicId: string): CanvasElement[] {
  const topics = getMindmapTopics(elements)
  const byId = new Map(topics.map((topic) => [topic.shape.id, topic]))
  let root = byId.get(selectedTopicId)
  if (!root) return elements
  const ancestors = new Set<string>()
  while (root.parentId && byId.has(root.parentId)) {
    if (ancestors.has(root.shape.id)) return elements
    ancestors.add(root.shape.id)
    const parent = byId.get(root.parentId)
    if (!parent) break
    root = parent
  }
  const children = new Map<string, MindmapTopic[]>()
  for (const topic of topics) {
    if (!topic.parentId) continue
    const siblings = children.get(topic.parentId) ?? []
    siblings.push(topic)
    children.set(topic.parentId, siblings)
  }
  const heights = new Map<string, number>()
  const widths: number[] = []
  const topicHeight = (topic: MindmapTopic) =>
    Math.max(topic.shape.h, topic.text.y - topic.shape.y + topic.text.height + 14)
  const visiting = new Set<string>()
  const measure = (topic: MindmapTopic, depth: number): number => {
    if (visiting.has(topic.shape.id)) return TOPIC_HEIGHT
    visiting.add(topic.shape.id)
    widths[depth] = Math.max(widths[depth] ?? 0, topic.shape.w)
    const branches = (children.get(topic.shape.id) ?? []).filter(
      (child) => !visiting.has(child.shape.id)
    )
    const height = Math.max(
      topicHeight(topic),
      branches.reduce((sum, child) => sum + measure(child, depth + 1), 0) +
        Math.max(0, branches.length - 1) * VERTICAL_GAP
    )
    heights.set(topic.shape.id, height)
    return height
  }
  const height = measure(root, 0)
  const columns = [root.shape.x]
  for (const width of widths) columns.push(columns[columns.length - 1] + width + HORIZONTAL_GAP)
  const positions = new Map<string, { x: number; y: number }>()
  const place = (topic: MindmapTopic, depth: number, top: number) => {
    if (positions.has(topic.shape.id)) return
    const subtreeHeight = heights.get(topic.shape.id) ?? TOPIC_HEIGHT
    positions.set(topic.shape.id, {
      x: columns[depth],
      y: top + (subtreeHeight - topicHeight(topic)) / 2,
    })
    let cursor = top
    for (const child of children.get(topic.shape.id) ?? []) {
      place(child, depth + 1, cursor)
      cursor += (heights.get(child.shape.id) ?? TOPIC_HEIGHT) + VERTICAL_GAP
    }
  }
  place(root, 0, root.shape.y + (topicHeight(root) - height) / 2)
  const replacements = new Map<string, CanvasElement>()
  const laidOutShapes = new Map<string, ShapeElement>()
  for (const topic of topics) {
    const position = positions.get(topic.shape.id)
    if (!position) continue
    const dx = position.x - topic.shape.x
    const dy = position.y - topic.shape.y
    const newHeight = topicHeight(topic)
    const shape =
      dx === 0 && dy === 0 && topic.shape.h === newHeight
        ? topic.shape
        : { ...topic.shape, ...position, h: newHeight }
    laidOutShapes.set(shape.id, shape)
    if (shape !== topic.shape) replacements.set(shape.id, shape)
    if (dx !== 0 || dy !== 0) replacements.set(topic.text.id, moveElement(topic.text, dx, dy))
  }
  for (const element of elements) {
    if (element.type !== 'shape' || (element.kind !== 'line' && element.kind !== 'arrow')) continue
    const connected = reconnectShape(element, laidOutShapes)
    if (connected !== element) replacements.set(element.id, connected)
  }
  if (replacements.size === 0) return elements
  return elements.map((element) => replacements.get(element.id) ?? element)
}
