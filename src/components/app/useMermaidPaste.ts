import { useEffect } from 'react'
import { useAppStore } from '../../store/appStore'
import { isInteractiveShortcutTarget } from '../../keyboard/shortcuts'
import { isMermaidDiagramSource } from '../../core/mermaidImport'
import { insertMermaidDiagram } from '../mermaid-import/insertMermaidDiagram'

/** 豆包 / ChatGPT 等生成的图几乎都是 Mermaid：粘贴即导入。 */
export function pasteMermaidDiagram(text: string): boolean {
  if (!isMermaidDiagramSource(text)) return false
  insertMermaidDiagram(text)
  return true
}

/**
 * Global paste listener: pasting Mermaid source anywhere on the canvas
 * inserts the same diagram as editable elements. Skipped while a text
 * element is being edited so normal text paste still works.
 */
export function useMermaidPaste(): void {
  useEffect(() => {
    const onPaste = (event: ClipboardEvent) => {
      if (event.defaultPrevented || isInteractiveShortcutTarget(event.target)) return
      if (useAppStore.getState().activeTextEditingId) return
      const text = event.clipboardData?.getData('text/plain') ?? ''
      if (pasteMermaidDiagram(text)) event.preventDefault()
    }
    window.addEventListener('paste', onPaste)
    return () => window.removeEventListener('paste', onPaste)
  }, [])
}

export default useMermaidPaste
