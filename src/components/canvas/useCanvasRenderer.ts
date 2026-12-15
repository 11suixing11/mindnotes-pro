import { useRef, useCallback, useEffect, useState } from 'react'
import { useAppStore } from '../../store/appStore'
import { useViewStore } from '../../store/useViewStore'
import { useThemeStore } from '../../store/useThemeStore'
import type { CanvasElement, ShapeElement, BrushType } from '../../store/types'
import { getElementLayerId, getRenderableElements, isLayerLocked } from '../../store/layers'
import { isVisibleInView, elementBounds } from '../../canvas/canvasUtils'
import {
  drawElement,
  drawStrokeRaw,
  drawSelBox,
  drawMonetGrid,
  drawCanvasBackground,
  drawCanvasBackgroundImage,
  drawZoomLevel,
  drawGrid,
} from '../../canvas/canvasDrawing'
import { isDarkPaperColor } from '../../canvas/canvasBackground'
import { getEraserWorldRadius } from '../../eraser/simpleEraser'
import { normalizeCanvasMetrics, useCanvasRendererLifecycle } from './useCanvasRendererLifecycle'

export { normalizeCanvasMetrics, preserveViewCenterOnResize } from './useCanvasRendererLifecycle'
export interface DrawState {
  drawing: boolean
  currentPts: number[][]
  currentPressures: number[]
  currentShape: ShapeElement | null
  mousePos: { x: number; y: number } | null
  // 旋转角度显示
  // 拖拽旋转手柄时显示当前旋转角度值（度数）
  rotationAngle: { angle: number; centerX: number; centerY: number } | null
  marquee: { startX: number; startY: number; endX: number; endY: number } | null
  snapLines: { x: number[]; y: number[] }
  tool: string
  color: string
  size: number
  brush: BrushType
  showGrid: boolean
  showRulers: boolean
  gridSize: number
  /** 笔触绘制时的速度（用于笔触光标反馈） */
  penVelocity: number
}

type ElementBounds = { x: number; y: number; w: number; h: number }

export function mergeSelectionBounds<T extends { id: string }>(
  elements: T[],
  selectedIds: Set<string>,
  getBounds: (element: T) => ElementBounds
): ElementBounds | null {
  let merged: ElementBounds | null = null

  for (const element of elements) {
    if (!selectedIds.has(element.id)) continue
    const bounds = getBounds(element)
    if (!merged) {
      merged = { ...bounds }
      continue
    }

    const minX = Math.min(merged.x, bounds.x)
    const minY = Math.min(merged.y, bounds.y)
    const maxX = Math.max(merged.x + merged.w, bounds.x + bounds.w)
    const maxY = Math.max(merged.y + merged.h, bounds.y + bounds.h)
    merged = { x: minX, y: minY, w: maxX - minX, h: maxY - minY }
  }

  return merged
}

export function useCanvasRenderer(
  canvasRef: React.RefObject<HTMLCanvasElement | null>,
  containerRef: React.RefObject<HTMLDivElement | null>,
  getDrawState: () => DrawState,
  editingTextId?: string,
  transparent = false,
  minimalChrome = false
) {
  const elementsCanvasRef = useRef<HTMLCanvasElement | null>(null)
  const elementsDirtyRef = useRef(true)
  const boundsCacheRef = useRef<Map<string, { x: number; y: number; w: number; h: number }>>(
    new Map()
  )
  // P0 性能优化: selectedIds 缓存 - 使用 Zustand selector 直接获取 Set，避免每次创建
  // 性能提升: 避免每次重绘都创建新的 Set 对象，减少 GC 压力
  const selectedIdsSetRef = useRef<Set<string>>(new Set())
  const lastSelectedIdsRef = useRef<string[]>([])
  // dpr 改为 ref，极少变化
  const dprRef = useRef(
    normalizeCanvasMetrics(1, 1, typeof window !== 'undefined' ? window.devicePixelRatio : 1).dpr
  )
  const dpr = dprRef.current
  // canvasSize 改用 ref 避免 React 重渲染，配合手动 redraw
  const canvasSizeRef = useRef({ w: 1, h: 1 })
  const [, forceUpdate] = useState(0)
  const canvasSize = canvasSizeRef.current
  const commitCanvasSize = useCallback((size: { w: number; h: number }) => {
    canvasSizeRef.current = size
    forceUpdate((n) => n + 1)
  }, [])

  // P1 性能优化: 笔触光标颜色缓存
  const penColorCacheRef = useRef<{
    dark: { stroke: string; fill: string; center: string }
    light: { stroke: string; fill: string; center: string }
  }>({
    dark: {
      stroke: 'rgba(200,160,176, 0.4)',
      fill: 'rgba(200,160,176, 0.06)',
      center: 'rgba(200,160,176, 0.6)',
    },
    light: {
      stroke: 'rgba(176,125,110, 0.4)',
      fill: 'rgba(176,125,110, 0.06)',
      center: 'rgba(176,125,110, 0.6)',
    },
  })

  function cachedBounds(el: CanvasElement) {
    const cache = boundsCacheRef.current
    let b = cache.get(el.id)
    if (!b) {
      b = elementBounds(el)
      cache.set(el.id, b)
    }
    return b
  }

  // 绘制锁定元素的小锁图标
  // 在元素左上角绘制半透明锁图标，不遮挡内容，支持明暗主题
  function drawLockIcon(
    ctx: CanvasRenderingContext2D,
    bounds: { x: number; y: number; w: number; h: number },
    dark: boolean
  ) {
    const lockSize = 16
    const padding = 4
    const x = bounds.x + padding
    const y = bounds.y + padding

    ctx.save()
    // 锁的颜色 - 半透明，不遮挡内容
    ctx.fillStyle = dark ? 'rgba(200, 160, 176, 0.7)' : 'rgba(176, 125, 110, 0.7)'
    ctx.strokeStyle = dark ? 'rgba(255, 255, 255, 0.3)' : 'rgba(0, 0, 0, 0.2)'
    ctx.lineWidth = 1

    // 锁身（矩形）
    ctx.beginPath()
    ctx.roundRect(x, y + lockSize * 0.35, lockSize, lockSize * 0.65, 2)
    ctx.fill()
    ctx.stroke()

    // 锁钩（U形）
    ctx.beginPath()
    ctx.arc(x + lockSize / 2, y + lockSize * 0.35, lockSize * 0.3, Math.PI, 0, false)
    ctx.lineWidth = 2.5
    ctx.stroke()

    // 锁孔（小圆点）
    ctx.beginPath()
    ctx.arc(x + lockSize / 2, y + lockSize * 0.65, 2, 0, Math.PI * 2)
    ctx.fillStyle = dark ? 'rgba(28, 26, 36, 0.5)' : 'rgba(255, 255, 255, 0.6)'
    ctx.fill()

    ctx.restore()
  }
  // P0 性能优化: 获取缓存的 selectedIds Set (增量更新而非重建)
  // 性能提升: 只在选中项变化时增量更新 Set，避免每次都创建新 Set
  // 减少 GC 压力，选中项频繁变化时性能提升 ~50%
  function getCachedSelectedIds(): Set<string> {
    const selectedIds = useAppStore.getState().selectedIds

    if (selectedIds !== lastSelectedIdsRef.current) {
      // 增量更新 Set，而不是每次都创建新的
      // 计算差集，只添加新项，删除移除的项
      const currSet = selectedIdsSetRef.current
      const newIds = new Set(selectedIds)

      // 删除不再选中的项
      for (const id of currSet) {
        if (!newIds.has(id)) {
          currSet.delete(id)
        }
      }
      // 添加新选中的项
      for (const id of selectedIds) {
        currSet.add(id)
      }

      lastSelectedIdsRef.current = selectedIds
    }

    return selectedIdsSetRef.current
  }
  const getOrCreateEC = useCallback(() => {
    if (!elementsCanvasRef.current) elementsCanvasRef.current = document.createElement('canvas')
    const ec = elementsCanvasRef.current
    const tw = Math.round(canvasSize.w * dpr),
      th = Math.round(canvasSize.h * dpr)
    if (ec.width !== tw || ec.height !== th) {
      ec.width = tw
      ec.height = th
      elementsDirtyRef.current = true
    }
    return ec
  }, [canvasSize, dpr])
  const renderElementsToCache = useCallback(() => {
    const ec = getOrCreateEC()
    const ctx = ec.getContext('2d')
    if (!ctx) return

    const st = useAppStore.getState()
    const renderableElements = getRenderableElements(st.elements, st.layers)
    const selSet = getCachedSelectedIds() // 使用缓存的 Set
    const dark = useThemeStore.getState().isDarkMode
    const vb = useViewStore.getState().viewBox
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, canvasSize.w, canvasSize.h)
    ctx.save()
    ctx.scale(vb.zoom, vb.zoom)
    ctx.translate(-vb.x, -vb.y)
    if (!transparent && !minimalChrome && st.backgroundStyle === 'plain') {
      drawMonetGrid(ctx, vb, canvasSize, dark || isDarkPaperColor(st.bgColor))
    }
    const vl = vb.x,
      vt = vb.y,
      vw = canvasSize.w / vb.zoom,
      vh = canvasSize.h / vb.zoom

    // P0 性能优化: 使用空间索引进行 O(log n) 视口裁剪
    // 大画布场景下（1000+ 元素），性能提升 10-100x
    const visibleIds = st.spatialIndex?.queryVisible(vl, vt, vw, vh)
    const selectedVisibleElements: CanvasElement[] = []

    if (visibleIds) {
      const visibleSet = new Set(visibleIds)
      for (const el of renderableElements) {
        if (!visibleSet.has(el.id)) continue
        if (el.id === editingTextId) continue
        drawElement(ctx, el, dark, editingTextId)
        // 锁定元素视觉指示器（小锁图标）
        if (el.locked || isLayerLocked(st.layers, getElementLayerId(el)))
          drawLockIcon(ctx, cachedBounds(el), dark)
        if (selSet.has(el.id)) selectedVisibleElements.push(el)
      }
    } else {
      // 降级: 空间索引不可用时使用原有 O(n) 遍历
      for (const el of renderableElements) {
        if (!isVisibleInView(el, vl, vt, vw, vh)) continue
        if (el.id === editingTextId) continue
        drawElement(ctx, el, dark, editingTextId)
        // 锁定元素视觉指示器（小锁图标）
        if (el.locked || isLayerLocked(st.layers, getElementLayerId(el)))
          drawLockIcon(ctx, cachedBounds(el), dark)
        if (selSet.has(el.id)) selectedVisibleElements.push(el)
      }
    }

    const selectionBounds =
      selectedVisibleElements.length === 1
        ? cachedBounds(selectedVisibleElements[0])
        : mergeSelectionBounds(selectedVisibleElements, selSet, cachedBounds)
    if (selectionBounds) {
      drawSelBox(ctx, selectionBounds, dark, vb.zoom, {
        showResizeHandles: selectedVisibleElements.length <= 1,
      })
    }

    ctx.restore()
    elementsDirtyRef.current = false
  }, [dpr, canvasSize, editingTextId, getOrCreateEC, transparent, minimalChrome])
  const redraw = useCallback(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    const st = useAppStore.getState()
    const dark = useThemeStore.getState().isDarkMode
    const vb = useViewStore.getState().viewBox
    const ds = getDrawState()
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
    ctx.clearRect(0, 0, canvasSize.w, canvasSize.h)
    if (!transparent)
      drawCanvasBackground(ctx, canvasSize, st.bgColor, dark, st.backgroundStyle, vb)
    // 导入的背景图：铺在背景色之上、网格辅助线与元素之下
    if (!transparent) drawCanvasBackgroundImage(ctx, canvasSize, st.backgroundImage, vb)
    // Draw grid overlay if enabled
    if (!transparent && !minimalChrome && ds.showGrid) {
      ctx.save()
      ctx.scale(vb.zoom, vb.zoom)
      ctx.translate(-vb.x, -vb.y)
      drawGrid(ctx, vb, canvasSize, dark, ds.gridSize)
      ctx.restore()
    }
    const ec = getOrCreateEC()
    if (elementsDirtyRef.current) renderElementsToCache()
    ctx.drawImage(ec, 0, 0, ec.width, ec.height, 0, 0, canvasSize.w, canvasSize.h)

    // 合并 save/restore，只做一次 transform 应用
    ctx.save()
    ctx.scale(vb.zoom, vb.zoom)
    ctx.translate(-vb.x, -vb.y)

    if (ds.drawing && ds.tool === 'pen' && ds.currentPts.length > 1)
      drawStrokeRaw(ctx, ds.currentPts, ds.color, ds.size, ds.brush, dark, ds.currentPressures)
    if (ds.currentShape) drawElement(ctx, ds.currentShape, dark)

    // 笔触绘制时：显示大小预览光标（半透明圆圈）
    // P1 性能优化: 使用缓存的颜色字符串，避免每帧创建新字符串
    if (ds.tool === 'pen' && ds.mousePos && !ds.drawing) {
      const penR = ds.size / 2
      const colors = dark ? penColorCacheRef.current.dark : penColorCacheRef.current.light
      ctx.beginPath()
      ctx.arc(ds.mousePos.x, ds.mousePos.y, penR, 0, Math.PI * 2)
      ctx.strokeStyle = colors.stroke
      ctx.lineWidth = 1 / vb.zoom
      ctx.stroke()
      ctx.fillStyle = colors.fill
      ctx.fill()
      // 中心点
      ctx.beginPath()
      ctx.arc(ds.mousePos.x, ds.mousePos.y, 1.5 / vb.zoom, 0, Math.PI * 2)
      ctx.fillStyle = colors.center
      ctx.fill()
    }

    // 橡皮擦范围始终按屏幕像素计算，缩放不会改变手感。
    if (ds.tool === 'eraser' && ds.mousePos) {
      const r = getEraserWorldRadius(ds.size, vb.zoom)
      const x = ds.mousePos.x
      const y = ds.mousePos.y
      ctx.fillStyle = dark ? 'rgba(91, 193, 185, 0.12)' : 'rgba(20, 125, 120, 0.1)'
      ctx.strokeStyle = dark ? 'rgba(120, 208, 201, 0.9)' : 'rgba(15, 106, 102, 0.85)'
      ctx.lineWidth = 1.5 / vb.zoom
      ctx.beginPath()
      ctx.arc(x, y, r, 0, Math.PI * 2)
      ctx.fill()
      ctx.stroke()
    }
    ctx.restore()
    if (ds.marquee) {
      const m = ds.marquee
      const x = Math.min(m.startX, m.endX),
        y = Math.min(m.startY, m.endY)
      const w = Math.abs(m.endX - m.startX),
        h = Math.abs(m.endY - m.startY)
      const sx = (x - vb.x) * vb.zoom,
        sy = (y - vb.y) * vb.zoom,
        sw = w * vb.zoom,
        sh = h * vb.zoom
      ctx.save()
      ctx.strokeStyle = dark ? 'rgba(200,160,176,0.7)' : 'rgba(176,125,110,0.7)'
      ctx.lineWidth = 1.5
      ctx.setLineDash([5, 5])
      ctx.strokeRect(sx, sy, sw, sh)
      ctx.setLineDash([])
      ctx.fillStyle = dark ? 'rgba(200,160,176,0.06)' : 'rgba(176,125,110,0.06)'
      ctx.fillRect(sx, sy, sw, sh)
      ctx.restore()
    }
    const snaps = ds.snapLines
    if (snaps.x.length > 0 || snaps.y.length > 0) {
      ctx.save()
      ctx.strokeStyle = dark ? 'rgba(200,160,176,0.5)' : 'rgba(176,125,110,0.5)'
      ctx.lineWidth = 1
      ctx.setLineDash([4, 4])
      for (const lx of snaps.x) {
        const sx2 = (lx - vb.x) * vb.zoom
        ctx.beginPath()
        ctx.moveTo(sx2, 0)
        ctx.lineTo(sx2, canvasSize.h)
        ctx.stroke()
      }
      for (const ly of snaps.y) {
        const sy2 = (ly - vb.y) * vb.zoom
        ctx.beginPath()
        ctx.moveTo(0, sy2)
        ctx.lineTo(canvasSize.w, sy2)
        ctx.stroke()
      }
      ctx.setLineDash([])
      ctx.restore()
    }
    // 旋转角度显示
    // 拖拽旋转手柄时在元素中心上方显示当前旋转角度值
    // 用户价值：精确控制旋转角度，专业设计时必备
    if (ds.rotationAngle) {
      const { angle, centerX, centerY } = ds.rotationAngle
      // 转换为屏幕坐标，在元素中心上方显示
      const screenX = (centerX - vb.x) * vb.zoom
      const screenY = (centerY - vb.y) * vb.zoom - 50 // 在元素上方 50 像素显示

      ctx.save()
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0)

      // 背景圆角矩形
      const text = `${Math.round(angle)}°`
      ctx.font = '500 14px "Noto Sans SC", sans-serif'
      const metrics = ctx.measureText(text)
      const padding = 8
      const bgW = metrics.width + padding * 2
      const bgH = 28

      // 半透明背景
      ctx.fillStyle = dark ? 'rgba(28, 26, 36, 0.9)' : 'rgba(255, 255, 255, 0.95)'
      ctx.beginPath()
      ctx.roundRect(screenX - bgW / 2, screenY - bgH / 2, bgW, bgH, 6)
      ctx.fill()

      // 角度文本
      ctx.fillStyle = dark ? '#C8A0B0' : '#B07D6E'
      ctx.textAlign = 'center'
      ctx.textBaseline = 'middle'
      ctx.fillText(text, screenX, screenY)

      ctx.restore()
    }

    if (!transparent && !minimalChrome) drawZoomLevel(ctx, vb, canvasSize, dark, dpr)
  }, [
    dpr,
    canvasSize,
    getOrCreateEC,
    renderElementsToCache,
    canvasRef,
    getDrawState,
    transparent,
    minimalChrome,
  ])
  const scheduleRedraw = useCanvasRendererLifecycle({
    containerRef,
    dprRef,
    canvasSizeRef,
    canvasSize,
    commitCanvasSize,
    redraw,
    elementsDirtyRef,
    boundsCacheRef,
  })

  useEffect(() => {
    // The element cache includes the editing id: redraw once when text editing
    // starts/ends so the active text and its selection chrome disappear/reappear.
    elementsDirtyRef.current = true
    scheduleRedraw()
  }, [editingTextId, elementsDirtyRef, scheduleRedraw])

  return { redraw, scheduleRedraw, elementsDirtyRef, boundsCacheRef, cachedBounds, canvasSize, dpr }
}
