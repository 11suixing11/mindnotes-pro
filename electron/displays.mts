import type { Display, Rectangle } from 'electron'
import type { DesktopDisplay } from '../src/application/ports/desktopBridge.js'

export type DisplaySlots = (number | null)[]

export function describeDisplays(displays: Display[], primaryId: number, slots: DisplaySlots) {
  return displays.map<DesktopDisplay>((display, index) => ({
    id: display.id,
    label: display.label || `显示器 ${index + 1}`,
    primary: display.id === primaryId,
    selected: slots.includes(display.id),
    scale: display.scaleFactor,
  }))
}

export function validSelection(ids: unknown, displays: Display[]): ids is number[] {
  return (
    Array.isArray(ids) &&
    ids.length > 0 &&
    ids.length <= displays.length &&
    new Set(ids).size === ids.length &&
    ids.every((id) => displays.some((display) => display.id === id))
  )
}

export function assignDisplays(previous: DisplaySlots, ids: number[]): DisplaySlots {
  const slots = previous.map((id) => (id !== null && ids.includes(id) ? id : null))
  for (const id of ids) {
    if (slots.includes(id)) continue
    const replaced = slots.findIndex((slot, index) => slot === null && previous[index] !== null)
    const available = replaced >= 0 ? replaced : slots.indexOf(null)
    if (available < 0) slots.push(id)
    else slots[available] = id
  }
  return slots
}

export function connectedSlots(previous: DisplaySlots, displays: Display[], primaryId: number) {
  const remaining = previous.filter(
    (id): id is number => id !== null && displays.some((display) => display.id === id)
  )
  return assignDisplays(previous, remaining.length ? remaining : [primaryId])
}

type DisplayGeometry = Pick<Display, 'bounds' | 'nativeOrigin' | 'scaleFactor'>

export function windowsAnnotationBounds(display: DisplayGeometry, displays: DisplayGeometry[]) {
  const { bounds, nativeOrigin, scaleFactor } = display
  const adjusted = { ...bounds }
  if (!nativeOrigin || Number.isInteger(scaleFactor)) return adjusted
  for (const neighbor of displays) {
    if (!neighbor.nativeOrigin) continue
    const offsetX = neighbor.nativeOrigin.x - nativeOrigin.x
    const offsetY = neighbor.nativeOrigin.y - nativeOrigin.y
    if (
      Math.floor(offsetX / scaleFactor) === bounds.width - 1 &&
      offsetY < bounds.height * scaleFactor &&
      offsetY + neighbor.bounds.height * neighbor.scaleFactor > 0
    )
      adjusted.width = bounds.width - 1
    if (
      Math.floor(offsetY / scaleFactor) === bounds.height - 1 &&
      offsetX < bounds.width * scaleFactor &&
      offsetX + neighbor.bounds.width * neighbor.scaleFactor > 0
    )
      adjusted.height = bounds.height - 1
  }
  return adjusted
}

export function boardBounds(previous: Rectangle, area: Rectangle): Rectangle {
  const width = Math.min(previous.width, area.width)
  const height = Math.min(previous.height, area.height)
  const fits =
    previous.x >= area.x &&
    previous.x + width <= area.x + area.width &&
    previous.y >= area.y &&
    previous.y + height <= area.y + area.height
  return {
    x: fits ? previous.x : area.x + Math.floor((area.width - width) / 2),
    y: fits ? previous.y : area.y + Math.floor((area.height - height) / 2),
    width,
    height,
  }
}
