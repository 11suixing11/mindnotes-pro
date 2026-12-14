import { importMermaidDiagram } from '../../core/mermaidImport'
import { useToastStore } from '../../store/toastStore'
import { insertTemplateIntoCanvas } from '../templates/templateInsertion'
import type { CanvasTemplate } from '../../templates/canvasTemplates'

export function insertMermaidDiagram(source: string): string | null {
  const outcome = importMermaidDiagram(source)
  if (!outcome.ok) {
    useToastStore.getState().show(outcome.error, 'warning')
    return outcome.error
  }
  const template: CanvasTemplate = {
    id: 'mermaid-paste',
    name: 'Mermaid 导入',
    description: 'AI 生成的图表',
    category: 'diagram',
    width: outcome.result.width,
    height: outcome.result.height,
    elements: outcome.result.elements,
    createdAt: Date.now(),
  }
  const inserted = insertTemplateIntoCanvas(template)
  if (inserted.length === 0) {
    const error = '这张图没有可绘制的内容'
    useToastStore.getState().show(error, 'warning')
    return error
  }
  useToastStore.getState().show(`已从 Mermaid 生成 ${outcome.result.nodeCount} 个节点`, 'success')
  return null
}
