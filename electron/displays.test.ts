import type { Display } from 'electron'
import { describe, expect, it } from 'vitest'
import {
  assignDisplays,
  boardBounds,
  connectedSlots,
  describeDisplays,
  validSelection,
  windowsAnnotationBounds,
} from './displays.mts'

const primary = {
  id: 3403916698,
  label: 'Internal',
  bounds: { x: 0, y: 0, width: 1707, height: 1067 },
  nativeOrigin: { x: 0, y: 0 },
  scaleFactor: 1.5,
} as Display
const secondary = {
  id: 0,
  label: '',
  bounds: { x: 1707, y: 0, width: 2560, height: 1440 },
  nativeOrigin: { x: 2560, y: 0 },
  scaleFactor: 1,
} as Display
const screens = [primary, secondary]

describe('display selection', () => {
  it('defaults to the primary screen and gives unnamed screens a label', () => {
    const slots = connectedSlots([], screens, primary.id)
    expect(describeDisplays(screens, primary.id, slots)).toEqual([
      { id: primary.id, label: 'Internal', primary: true, selected: true, scale: 1.5 },
      { id: secondary.id, label: '显示器 2', primary: false, selected: false, scale: 1 },
    ])
  })

  it('accepts only a nonempty, duplicate-free list of connected IDs', () => {
    expect(validSelection([secondary.id], screens)).toBe(true)
    expect(validSelection([secondary.id, primary.id], screens)).toBe(true)
    for (const value of [null, 0, [], [0, 0], [null], ['0'], [123], [primary.id, 123]]) {
      expect(validSelection(value, screens)).toBe(false)
    }
  })

  it('moves a single canvas and reuses the replaced slot before a hidden one', () => {
    expect(assignDisplays([101], [202])).toEqual([202])
    expect(assignDisplays([null, 202], [101])).toEqual([null, 101])
  })

  it('keeps separate canvases when screens are reordered, deselected and restored', () => {
    const slots = assignDisplays([101], [202, 101])
    expect(slots).toEqual([101, 202])
    const hidden = assignDisplays(slots, [202])
    expect(hidden).toEqual([null, 202])
    expect(assignDisplays(hidden, [202, 101])).toEqual(slots)
    expect(assignDisplays(slots, [303, 101])).toEqual([101, 303])
  })

  it('retains connected canvases and falls back to primary only when none remain', () => {
    expect(connectedSlots([123, 0], screens, primary.id)).toEqual([null, 0])
    expect(connectedSlots([null, 123], screens, primary.id)).toEqual([null, primary.id])
    expect(connectedSlots([0], screens, primary.id)).toEqual([0])
  })
})

describe('workspace geometry', () => {
  it('centers and clamps a board in a smaller work area with negative coordinates', () => {
    const area = { x: -900, y: -130, width: 900, height: 670 }
    const board = boardBounds({ x: 150, y: 100, width: 1180, height: 600 }, area)
    expect(board).toEqual({ x: -900, y: -95, width: 900, height: 600 })
    const moved = { ...board, y: -80 }
    expect(boardBounds(moved, area)).toEqual(moved)
  })

  it('keeps a fractional-scale overlay out of the next screen on the right or below', () => {
    const below = { ...secondary, nativeOrigin: { x: -250, y: 1600 } }
    expect(windowsAnnotationBounds(primary, screens)).toEqual({ ...primary.bounds, width: 1706 })
    expect(windowsAnnotationBounds(primary, [primary, below])).toEqual({
      ...primary.bounds,
      height: 1066,
    })
  })

  it('leaves isolated and exact-pixel boundaries alone', () => {
    const exact = { ...primary, bounds: { ...primary.bounds, width: 1600 } }
    const adjacent = { ...secondary, nativeOrigin: { x: 2400, y: 0 } }
    expect(windowsAnnotationBounds(primary, [primary])).toEqual(primary.bounds)
    expect(windowsAnnotationBounds(secondary, screens)).toEqual(secondary.bounds)
    expect(windowsAnnotationBounds(exact, [exact, adjacent])).toEqual(exact.bounds)
  })
})
