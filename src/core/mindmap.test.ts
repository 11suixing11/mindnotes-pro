import { describe, expect, it } from 'vitest'
import {
  createMindmapTopic,
  getMindmapTopics,
  getSelectedMindmapTopic,
  layoutMindmap,
} from './mindmap'
import type { CanvasElement, ShapeElement } from './model'

describe('editable mindmap layout', () => {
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

  it('rejects cyclic parent relationships without changing the input', () => {
    const first = createMindmapTopic('one', '一', 20, 30)
    const second = createMindmapTopic('two', '二', 300, 30, getMindmapTopics(first)[0])
    const reverse: ShapeElement = {
      ...(second[0] as ShapeElement),
      id: 'reverse',
      startBinding: { targetId: 'mindmap-topic-two', anchorX: 1, anchorY: 0.5 },
      endBinding: { targetId: 'mindmap-topic-one', anchorX: 0, anchorY: 0.5 },
    }
    const input = [...first, ...second, reverse]
    expect(layoutMindmap(input, 'mindmap-topic-one')).toBe(input)
  })
})
