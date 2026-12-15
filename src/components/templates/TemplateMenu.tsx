import { memo, useCallback, useEffect, useMemo, useState } from 'react'
import { useShallow } from 'zustand/react/shallow'
import {
  createTemplateFromElements,
  deleteCustomTemplate,
  getBuiltInTemplates,
  loadCustomTemplates,
  saveCustomTemplate,
  type CanvasTemplate,
} from '../../templates/canvasTemplates'
import { useAppStore } from '../../store/appStore'
import { useToastStore } from '../../store/toastStore'
import { useConfirm } from '../confirm-modal'
import { icons } from '../toolbar/icons'
import TemplatePicker from './TemplatePicker'
import { insertTemplateIntoCanvas } from './templateInsertion'
import { OPEN_TEMPLATES_EVENT } from '../../appEvents'

const TemplateMenu = memo(function TemplateMenu({ onDismiss }: { onDismiss?: () => void }) {
  const toast = useToastStore((state) => state.show)
  const confirm = useConfirm()
  const [showTemplates, setShowTemplates] = useState(Boolean(onDismiss))
  const [customTemplates, setCustomTemplates] = useState(() => loadCustomTemplates())
  const builtInTemplates = useMemo(() => getBuiltInTemplates(), [])
  const { elements, selectedIds } = useAppStore(
    useShallow((state) => ({
      elements: state.elements,
      selectedIds: state.selectedIds,
    }))
  )

  useEffect(() => {
    if (showTemplates) setCustomTemplates(loadCustomTemplates())
  }, [showTemplates])

  useEffect(() => {
    const openTemplates = () => setShowTemplates(true)
    window.addEventListener(OPEN_TEMPLATES_EVENT, openTemplates)
    return () => window.removeEventListener(OPEN_TEMPLATES_EVENT, openTemplates)
  }, [])

  const getTemplateSourceElements = useCallback(() => {
    const state = useAppStore.getState()
    if (state.selectedIds.length > 0) {
      const selected = new Set(state.selectedIds)
      const selectedElements = state.elements.filter((element) => selected.has(element.id))
      if (selectedElements.length > 0) return selectedElements
    }
    return state.elements
  }, [])

  const insertTemplate = useCallback(
    (template: CanvasTemplate) => {
      const inserted = insertTemplateIntoCanvas(template)
      if (inserted.length === 0) {
        toast('模板为空', 'warning')
        return
      }
      if (onDismiss) onDismiss()
      else setShowTemplates(false)
      toast(`已插入并选中 ${template.name}`, 'success')
    },
    [toast, onDismiss]
  )

  const saveTemplate = useCallback(
    (name: string) => {
      const template = createTemplateFromElements(name, getTemplateSourceElements())
      if (!template) {
        toast('没有可保存的元素', 'warning')
        return false
      }

      try {
        setCustomTemplates(saveCustomTemplate(template))
        toast(`已保存 ${template.name}`, 'success')
        return true
      } catch {
        toast('模板保存失败，请检查浏览器存储权限', 'error')
        return false
      }
    },
    [getTemplateSourceElements, toast]
  )

  const removeCustomTemplate = useCallback(
    async (templateId: string) => {
      if (!(await confirm('删除这个模板？'))) return
      try {
        setCustomTemplates(deleteCustomTemplate(templateId))
        toast('已删除模板', 'success')
      } catch {
        toast('模板删除失败，请重试', 'error')
      }
    },
    [confirm, toast]
  )

  const sourceElementCount =
    selectedIds.length > 0
      ? elements.filter((element) => selectedIds.includes(element.id)).length
      : elements.length

  return (
    <>
      {!onDismiss && (
        <button
          type="button"
          onClick={() => setShowTemplates(true)}
          className="pill-btn ghost"
          aria-label="模板库"
          title="插入可编辑模板"
        >
          {icons.file}
          <span>模板</span>
        </button>
      )}
      <TemplatePicker
        isOpen={showTemplates}
        builtInTemplates={builtInTemplates}
        customTemplates={customTemplates}
        sourceElementCount={sourceElementCount}
        onClose={onDismiss ?? (() => setShowTemplates(false))}
        onInsert={insertTemplate}
        onSaveCustom={saveTemplate}
        onDeleteCustom={removeCustomTemplate}
      />
    </>
  )
})

export default TemplateMenu
