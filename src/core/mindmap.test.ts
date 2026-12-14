import { describe, expect, it } from 'vitest'
import {
  createMindmapTopic,
  getMindmapTopics,
  getSelectedMindmapTopic,
  layoutMindmap,
} from './mindmap'
import type { CanvasElement, ShapeElement } from './model'

describe('editable mindmap layout', () => {
  it('allows for a resized parent and multiline child labels', () => {
    const root = createMindmapTopic('root', 'Root', 0, 0)
    const parent = getMindmapTopics(root)[0]
    parent.shape.w = 400
    const first = createMindmapTopic('first', 'First', 260, 0, parent)
    getMindmapTopics(first)[0].text.height = 136
    const second = createMindmapTopic('second', 'Second', 260, 88, parent)
    const result = layoutMindmap([...root, ...first, ...second], parent.shape.id)
    const [, tall, sibling] = getMindmapTopics(result)
    expect(tall.shape.x).toBe(496)
    expect(tall.shape.h).toBeGreaterThanOrEqual(152)
    expect(sibling.shape.y).toBeGreaterThan(tall.shape.y + tall.shape.h)
    expect(layoutMindmap(result, parent.shape.id)).toBe(result)
  })

  it('repairs a detached branch without replacing stationary topics', () => {
    const root = createMindmapTopic('root', 'Root', 0, 0)
    const parent = getMindmapTopics(root)[0]
    const child = createMindmapTopic('child', 'Child', 260, 0, parent)
    const branch = getMindmapTopics(child)[0].connector!
    branch.x += 10
    const result = layoutMindmap([...root, ...child], parent.shape.id)
    expect(getMindmapTopics(result)[1].connector?.x).toBe(164)
    expect(result[0]).toBe(root[0])
    expect(result[4]).toBe(child[2])
    expect(layoutMindmap(result, parent.shape.id)).toBe(result)
  })

  it('keeps a deep branch clear of its siblings and reconnects all endpoints', () => {
    const root = createMindmapTopic('root', '中心主题', 100, 200)
    const rootTopic = getMindmapTopics(root)[0]
    const first = createMindmapTopic('first', '分支一', 360, 200, rootTopic, 0)
    const second = createMindmapTopic('second', '分支二', 360, 200, rootTopic, 1)
    const firstTopic = getMindmapTopics(first)[0]
    const children = Array.from({ length: 4 }, (_, index) =>
      createMindmapTopic(`leaf${index}`, '子主题', 620, 200, firstTopic)
    ).flat()
    const freehand: CanvasElement = {
      type: 'stroke',
      id: 'freehand',
      points: [
        [0, 0],
        [20, 30],
      ],
      color: '#000000',
      size: 4,
      brush: 'pen',
    }
    const input = [freehand, ...root, ...first, ...second, ...children]
    const output = layoutMindmap(input, firstTopic.shape.id)
    const topics = getMindmapTopics(output)
    expect(output[0]).toBe(freehand)
    expect(getMindmapTopics(input)[0].shape.y).toBe(200)
    const leaves = topics.filter((topic) => topic.parentId === firstTopic.shape.id)
    for (let index = 1; index < leaves.length; index++)
      expect(leaves[index].shape.y).toBeGreaterThan(
        leaves[index - 1].shape.y + leaves[index - 1].shape.h
      )
    const sibling = topics.find((topic) => topic.shape.id === 'mindmap-topic-second')!
    expect(sibling.shape.y).toBeGreaterThan(leaves[leaves.length - 1].shape.y + leaves[0].shape.h)
    for (const topic of topics) {
      if (!topic.parentId) continue
      const parent = topics.find((candidate) => candidate.shape.id === topic.parentId)!
      const line = topic.connector!
      expect([line.x, line.y]).toEqual([
        parent.shape.x + parent.shape.w,
        parent.shape.y + parent.shape.h / 2,
      ])
      expect([line.x + line.w, line.y + line.h]).toEqual([
        topic.shape.x,
        topic.shape.y + topic.shape.h / 2,
      ])
    }
  })

  it('selects a topic by its text and retains another mindmap unchanged', () => {
    const root = createMindmapTopic('first', '一', 20, 30)
    const other = createMindmapTopic('other', '二', 800, 300)
    const selected = getSelectedMindmapTopic(root, ['mindmap-topic-first-text'])!
    expect(selected.shape.id).toBe('mindmap-topic-first')
    const result = layoutMindmap([...root, ...other], selected.shape.id)
    expect(result.slice(-2)).toEqual(other)
    expect(result[result.length - 1]).toBe(other[other.length - 1])
  })

  it('keeps ordinary lines out of the tree and reconnects both ends of moved arrows', () => {
    const root = createMindmapTopic('root', 'Root', 100, 200)
    const parent = getMindmapTopics(root)[0]
    const child = createMindmapTopic('child', 'Child', 360, 200, parent)
    const sibling = createMindmapTopic('sibling', 'Sibling', 360, 200, parent)
    const ordinary: ShapeElement = {
      ...(child[0] as ShapeElement),
      id: 'ordinary-line',
      startBinding: { targetId: 'other', anchorX: 1, anchorY: 0.5 },
    }
    const arrow: ShapeElement = {
      ...ordinary,
      id: 'arrow',
      kind: 'arrow',
      startBinding: { targetId: child[1].id, anchorX: 1, anchorY: 1 },
      endBinding: { targetId: sibling[1].id, anchorX: 0.5, anchorY: 0 },
    }
    const input = [...root, ...child, ...sibling, ordinary, arrow]
    expect(getMindmapTopics(input)[1].connector).toBe(child[0])
    const result = layoutMindmap(input, parent.shape.id)
    const [, first, second] = getMindmapTopics(result)
    const line = result[result.length - 2] as ShapeElement
    expect([line.x, line.y]).toEqual([ordinary.x, ordinary.y])
    expect(line.y + line.h).toBe(first.shape.y + first.shape.h / 2)
    const moved = result[result.length - 1] as ShapeElement
    expect([moved.x, moved.y]).toEqual([
      first.shape.x + first.shape.w,
      first.shape.y + first.shape.h,
    ])
    expect([moved.x + moved.w, moved.y + moved.h]).toEqual([
      second.shape.x + second.shape.w / 2,
      second.shape.y,
    ])
    expect(layoutMindmap(result, parent.shape.id)).toBe(result)
  })

  it('rejects cyclic parent relationships without changing the input', () => {
    const first = createMindmapTopic('one', '一', 20, 30)
    const second = createMindmapTopic('two', '二', 300, 30, getMindmapTopics(first)[0])
    const reverse: ShapeElement = {
      ...(second[0] as ShapeElement),
      id: 'mindmap-topic-one-branch',
      startBinding: { targetId: 'mindmap-topic-two', anchorX: 1, anchorY: 0.5 },
      endBinding: { targetId: 'mindmap-topic-one', anchorX: 0, anchorY: 0.5 },
    }
    const input = [...first, ...second, reverse]
    expect(layoutMindmap(input, 'mindmap-topic-one')).toBe(input)
  })
})
