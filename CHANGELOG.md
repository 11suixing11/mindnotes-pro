# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [6.0.3] - 2026-12-24

- Added one click clear for the main whiteboard and screen annotations.
- Clear uses the existing undo history and is also available as Ctrl+Shift+Delete.
- The floating pen trash button now clears the active screen immediately.

## [6.0.2] - 2026-12-24

- Unified release filenames and package version metadata for the native Rust Windows installer and portable ZIP.

## [6.0.1] - 2026-12-24

- Reproducible Windows packaging now builds the self-contained setup executable alongside the portable ZIP.
- The installer writes Start menu shortcuts and an uninstall script while preserving local board data.

## [6.0.0] - 2026-12-24

- First public native Rust desktop release with installer and portable Windows x64 packages.
- Added floating pen, screen annotation, persisted history, Mermaid diagrams, templates, layered editing and SVG/PNG/JPEG/PDF export.
- Replaced the browser/Electron runtime with egui, eframe and WGPU.

## [5.3.0] - 2026-12-15

**多屏会话与纯白板** · 在悬浮栏的「会话屏幕」中勾选显示器，点「应用」即可切换。启动时默认选中主屏。要移动当前画布，请先取消原屏、勾选目标屏，再一次性应用。多屏同时开启时，每块屏幕都能独立书写和撤销。

白板顶部只保留材质与底色。绘图、导图、撤销和导出集中在悬浮栏，图层、模板库和笔输入设置在「更多」里。升级前请分别导出重要画布的 JSON 备份。

### Added

- Select one or more displays for whiteboards and screen annotations. Click a canvas to bring the floating toolbar to that display.
- Work on independent canvases with separate undo histories and local saves. The first canvas keeps the existing board and annotation storage. To resume a second canvas after restarting, select both displays again.

### Changed

- The desktop board opens on plain white paper. Its header offers a background color and five paper styles. Drawing tools, brushes, export and editing commands now share a single floating toolbar.

### Fixed

- Switching between displays with different scale factors now refreshes canvas resolution and keeps windows within the selected workspace. On Windows, the annotation overlay no longer intercepts clicks at the adjacent display's edge.
- Escape closes a dialog even when pressed immediately after it opens.
- After recovering a hidden canvas that failed to save, switching back restores the previous display assignment without restarting.
- Grids enabled with Shift+G or Shift+S remain visible on the minimal desktop board.

## [5.2.0] - 2026-12-14

**悬浮白板与思维导图** · 桌面端启动后点击悬浮按钮，选择「屏幕批注」或「白板」。按 `Ctrl+Alt+W` 呼出或收起，批注时按 `Ctrl+Alt+D` 操作下方应用。网页版也能创建导图、粘贴 Mermaid 图表和导入背景图。升级前请先导出 JSON 备份。

### Added

- Windows x64 installer and portable executable alongside the Linux AppImage and static web archive, with SHA-256 checksums for all four downloads.
- Floating desktop launcher and toolbar with transparent screen annotations, native mouse passthrough, an independent always-on-top board, tray controls, and global show/collapse shortcuts.
- Separate persistent Electron sessions for annotations and the board, with save checkpoints on collapse, workspace changes, and normal quit.
- Editable mind-map topics with child/sibling commands, Tab/Enter canvas shortcuts, bound branches, automatic tree layout, undo/redo, and existing JSON backup compatibility.
- A redesigned empty-canvas quick-start experience.
- Background image import with cover and tile placement.
- Paste support for Mermaid diagrams as editable canvas elements.
- Pen settings for pressure response, eraser tips, and side-button panning or erasing on supported devices.

### Changed

- Centralized document save scheduling in a store subscription so slices no longer coordinate persistence directly.
- Added dependency-cruiser boundary rules and resolved the existing layer violations.

### Fixed

- The canvas paste shortcut now recognizes Mermaid text. Pasting into the import dialog leaves the code available for editing until you confirm.
- The Mermaid import function now lives in one shared module for keyboard paste, direct canvas paste, and the import dialog.
- Left-to-right Mermaid diagrams now keep siblings apart and handle loops when assigning ranks.
- Persistent toolbar, status, and first-use surfaces no longer use live backdrop blur, avoiding Chromium repaint flashes over the canvas.
- Canvas shortcuts remain available immediately after a dialog or chrome control closes.
- The accessibility element list no longer fires global shortcuts twice.
- Remaining English history action labels are now localized.

### Security

- Updated the desktop runtime to Electron 43.8.1 and DOMPurify to 3.5.1.
- Updated the vulnerable transitive development dependencies `js-yaml`, `joi`, and `undici` to patched releases.

## [5.1.2] - 2026-09-25

### Added

- Selection style editing for the current selection: alignment, distribution, grouping, and layer-order actions in the arrange menu and context menu, text style controls, and dedicated mobile selection actions.

### Fixed

- Canvas shortcuts (undo, copy, delete, tool switches) work again immediately after closing a dialog or menu: keyboard focus now returns to the canvas instead of staying on the trigger button.
- Double-clicking a shape node edits the text label it contains instead of creating a misplaced new text on top of it.
- Inserting a template steers the drop point away from existing canvas content, so template lines no longer land on top of strokes already on the board.
- The element context menu no longer offers the clear-canvas action while elements are selected; it remains available when right-clicking blank canvas.
- Sidebar undo, redo, and clear-canvas buttons gained hover tooltips matching their accessible names, plus explicit button types.
- Context menus clamped to the bottom of the viewport no longer overshoot the margin by the menu border width.
- E2E journeys are back in sync with the reworked toolbar; the full Playwright baseline is green again (45/45).

## [5.1.1] - 2026-09-06

### Fixed

- Right-button menus no longer flash when right-drag panning on platforms where `contextmenu` fires at pointer-down time (Linux). The canvas menu is now decided on the right-pointer-up path: a plain right-click opens it, a right-drag pans without a menu, consistently on every platform.

### Security

- Pinned transitive development dependencies: fast-uri 3.1.7, @xmldom/xmldom 0.8.15, and browserslist 4.28.9 (#154, #155, #156).

## [5.1.0] - 2026-09-06

### Added

- First-use notice explaining local-only storage, plus empty-canvas entry actions for starting, templates, and backup import.
- Mobile toolbar with direct tool access, touch-sized targets, and dedicated selection actions.
- Screen-reader canvas summary, a main landmark, and dialog focus management.
- Clear-canvas and import confirmations before destructive or document-replacing actions.
- Save failures are now visible in the status bar with a manual retry and a recovery-backup export.
- Repeatable 100/1,000/5,000-element performance benchmarks with a comparison runner.
- VPS publish and verification scripts with an atomic-rollback static layout.

### Changed

- Text and naming inputs preserve spaces, and focused controls keep normal Space activation.
- Layers, shortcut help, and template flows are reorganized for touch and keyboard use.
- Reduced-motion preferences now disable non-essential animation.

## [5.0.1] - 2026-08-24

### Fixed

- Removed `Math.random()` from persisted text session ID generation; IDs now prefer Web Crypto, with collision-checked fallbacks when it is unavailable.

## [5.0.0] - 2026-08-24

### Added

- Dependency-free core models, geometry, and arrangement transforms
- A `DocumentRepository` application port with an IndexedDB v5 adapter
- Read-only v4 database import with validation, atomic v5 writes, and failure recovery tests

### Changed

- The primary workspace now exposes one board instead of a user-visible document collection.
- JSON import replaces the current board in place; legacy document collections remain readable only for migration compatibility.
- The minimap is removed from the focused single-board workspace.
- Documents now persist in the isolated `mindnotes-pro-v5` database
- v5 JSON backups remain compatible with v4, v3, and supported legacy imports
- Recovery drafts and custom templates migrate forward without deleting the v4 database
- Element collection mutations now share one synchronization boundary for runtime indexes
- Canvas coordinate conversion, grid snapping, and hit testing now live behind tested pure modules
- Pan, pinch, drag-threshold, geometry-change, and marquee-selection calculations now live behind tested pure modules
- Selection resize, drag snapping, rotation, and drag-anchor calculations now live behind a tested pure module
- Pointer-session contracts, cancellation restoration, and selection undo snapshot decisions now live behind a tested pure module
- Pen sampling, shape endpoint binding, and eraser-session commit decisions now live behind a tested pure module
- Group-selection presses, selection bounds, and rotation-session initialization now live behind tested pure helpers
- Alt/Option-drag duplication now derives a pure copy-and-restore plan before applying Store mutations
- Selected-element PNG rendering and system clipboard writes now live behind a tested canvas boundary
- Canvas wheel, keyboard, context-menu, double-click, blur, and visibility bindings now share a tested lifecycle boundary
- Auxiliary canvas wheel, Space-pan, context-menu, and double-click decisions now live behind a focused tested handler boundary
- Canvas redraw scheduling, resize observation, store and image invalidation subscriptions, and bounds-cache synchronization now share a focused tested lifecycle boundary
- Select-tool drag, resize, rotate, marquee, duplication, cancellation, and undo orchestration now live behind a focused hook and tests
- Pen, shape, and eraser pointer-session coordination now lives behind a focused hook with direct tests
- Shape, text, and image renderers now live behind a tested canvas renderer module, with a shared bounded LRU/TTL cache primitive
- Selection-box handles and the zoom indicator now live behind a focused overlay renderer while retaining the existing canvas drawing exports
- Canvas backgrounds and decorative grids now live behind a focused renderer with explicit cache invalidation while retaining the existing canvas drawing exports
- Minimap rendering and aggregate-bounds caching now live behind a focused renderer while retaining the existing canvas drawing exports
- Brush-specific stroke rendering, perfect-freehand outline caching, and calligraphy pooling now live behind a focused renderer while retaining the existing canvas drawing exports
- Canvas element editability, selection eligibility, writable-layer assignment, and bound-arrow history decisions now live behind tested pure rules
- Canvas element maps, position indexes, and spatial-index synchronization now share a tested collection boundary
- Copy, paste, and duplicate element planning now share a tested clipboard boundary with independent stroke samples
- Canvas clipboard command coordination now lives behind a focused store boundary while pure copy plans remain independently tested
- Grouping and element lock metadata now use tested pure transforms that produce explicit history payloads
- Canvas metadata command coordination now lives behind a focused store boundary while pure transforms remain independently tested
- Alignment and distribution now derive tested plans with complete before/after document snapshots
- Canvas arrangement command coordination now lives behind a focused store boundary while pure plans remain independently tested
- Move, resize, and rotation now derive tested element plans, including bound-arrow synchronization and snapshot-versus-delta move history
- Layer deletion, visibility, locking, reordering, and element reassignment now derive tested plans outside the Zustand slice
- Canvas layer action coordination now lives behind a focused store boundary while pure layer plans remain independently tested
- Element add, update, remove, and clear operations now use tested plans and shared runtime-index synchronization
- Canvas mutation command coordination now lives behind a focused store boundary while pure mutation plans remain independently tested
- Canvas geometry command coordination now lives behind a focused store boundary while deterministic plans remain independently tested
- Canvas eraser commits and transient snapshot restoration now share a focused store coordination boundary
- Element commits now share tested selection filtering, bounded undo history, and redo-clear decisions
- Undo and redo element transitions now live in a pure, tested history-transition boundary; the history slice retains runtime synchronization, viewport focus, feedback, and save coordination
- Document and folder record construction, schema normalization, ordering, duplication, and import transforms now live in a tested helper boundary; document management retains hydration, recovery, search-history, and persistence coordination
- Recovery-draft reconciliation now lives in a tested pure boundary; document management retains localStorage cleanup and recovery feedback coordination
- Recent document search parsing, persistence, and bounded deduplication now live in a tested helper boundary
- Runtime element-map and spatial-index rebuilding now lives in a tested helper boundary
- Current document workspace projection now lives in a tested helper boundary, keeping document management focused on workflow coordination
- Document persistence bootstrap, legacy migration, recovery reconciliation, and fallback preparation now share a tested initialization boundary
- Context-menu selection capabilities and viewport positioning now live behind a tested model, with reusable menu primitives separated from Store coordination
- Sidebar document search, snippets, and sorting now use a tested projection model, with list rendering separated from document workflow coordination
- Export menu formatting and reusable format controls now live behind focused model and view boundaries while document rendering and file workflows remain coordinated in the menu
- Template category projection, preview cards, and gallery sections now live behind focused boundaries while the picker retains modal focus and custom-template workflow coordination
- Keyboard paste workflows and Store-backed shortcut commands now live behind focused boundaries while the keyboard hook retains dispatch priority and listener lifecycle
- App bootstrap, save/install/shortcut lifecycle, and status-bar rendering now live behind focused component boundaries while `App.tsx` retains shell composition
- The shared stylesheet audit removed unreferenced legacy rules without changing active canvas, sidebar, export, template, modal, or responsive selectors
- The v5 architecture audit now records the remaining large modules as intentional composition roots and removes the last malformed UTF-8 test label

### Fixed

- Built-in and custom template instances now unlock and expose each element as an independently editable object.
- Generated bundle-analysis output containing build-machine paths is no longer tracked.
- Alignment and distribution undo now restore exact document snapshots
- View and theme stores no longer depend cyclically on the application store

## [4.0.0] - 2026-08-01

### Added

- Versioned v4 document schema with layers, IndexedDB persistence, and validated JSON backups
- Five built-in editable templates and reusable custom templates
- Full-document JPEG export and content-bound PNG, PDF, and SVG exports
- Playwright coverage for critical drawing, erasing, template, import/export, persistence, and responsive workflows
- Sandboxed Electron desktop entry and Linux AppImage packaging

### Changed

- First launch now opens a blank, immediately usable document
- Resizing between desktop and mobile preserves the visible canvas center
- JSON import creates a separate editable document and accepts v4, v3, and supported legacy data
- The primary workspace and shortcut interfaces now use consistent Chinese labels
- PWA updates activate through the normal service-worker lifecycle without a reload banner

### Fixed

- Replaced unstable simulated erasing with deterministic geometric partial-stroke erasing
- Eraser gestures now create one coherent undo operation
- Templates receive fresh IDs, remain selectable, and can be edited after insertion
- Export output no longer clips content outside the current viewport
- Product branding remains visible in the mobile toolbar
- Electron no longer enables Node.js integration or exposes the removed screen-pen overlay

### Removed

- Physics, particle, audio, wear, and preset behavior from the active eraser workflow
- Misleading Word export
- Experimental screen-pen and update-banner interfaces

## [3.3.0] - 2026-06-18

### Added

- Experimental pressure- and speed-aware eraser behavior backed by a spatial index
- Experimental Electron screen-pen overlay
- Release promotion automation and expanded unit and end-to-end coverage

### Changed

- Extended canvas and eraser performance work across rendering, hit testing, caching, and element lookup
- Expanded product and release documentation for the experimental eraser workflow

## [3.2.0] - 2026-06-12

### Added

- ESLint recommended rules for TypeScript and React (consistent-type-imports, no-explicit-any, react-hooks)
- Vitest coverage thresholds raised to 60% with lcov reporter
- Husky + lint-staged pre-commit hooks (eslint --fix + prettier --write on commit)
- CODEOWNERS for automatic code review assignment
- Dependabot configuration (weekly npm + GitHub Actions dependency updates)
- Bilingual PR template with detailed checklist (8 change types, 6 test items, 7 self-check items)
- Enhanced issue templates with severity/priority dropdowns and confirmation checklists
- Keyboard shortcuts section in README
- "Who is this for?" section in README targeting students, designers, developers, note-takers

### Changed

- Rewrote README.md, README_CN.md, README_JA.md with compelling copy focused on emotional appeal
- CONTRIBUTING.md expanded with code review process, branch protection policy, and release process
- Upgraded coverage reporter to include lcov for Codecov integration
- All source files formatted with Prettier (CRLF -> LF normalization)

### Fixed

- ESLint consistent-type-imports errors across source files
- Empty catch block lint warning in usePointerEngine

## [3.1.0] - 2026-06-04

### Fixed

- Canvas sizing and hit test accuracy
- Critical bugs in canvas rendering pipeline
- Stroke visibility with stale closure and pen fallback to `quadraticCurveTo`
- `handleEnd` check order for tool vs. drawing state
- Eraser using stale size from closure (now uses `sizeRef`)
- Stroke loss, dark mode toggle disappearance, and event handler stability

### Changed

- Restructured component directory layout
- Added project documentation and architecture docs
- Cleaned up taskplane runtime artifacts

## [3.0.0] - 2026-05-15

### Added

- Frame selection (multi-select) with bounding box
- Alignment guides / snapping
- Copy & paste support
- Shape fill options
- Eraser partial stroke erasure

### Changed

- Full Monet impressionist style UI rewrite
- Watercolor gradient backgrounds with glassmorphism effects
- Paper texture on canvas

## [2.2.0] - 2026-05-08

### Added

- Visual homepage with SVG banners and design philosophy
- Project metrics dashboard

## [2.1.4] - 2026-05-06

### Fixed

- Export dropdown clipped by `backdrop-filter` (moved outside topbar)

## [2.1.3] - 2026-05-06

### Fixed

- Export download reliability (`toBlob` + `createObjectURL` + DOM mount)

## [2.1.0] - 2026-05-05

### Changed

- Updated HTML meta tags to match warm-tone design

### Removed

- Invalid manifest reference

## [2.0.0] - 2026-05-02

### Changed

- UX overhaul: eraser cursor, text input, selection highlight improvements

## [1.3.1] - 2026-03-22

### Added

- Toast notification system integration
- Component lifecycle tests

## [1.3.0] - 2026-03-22

### Added

- Release notes and version management

## [1.2.2] - 2026-03-21

### Changed

- Version bump with stability improvements

## [1.2.1] - 2026-03-21

### Changed

- Canvas background visual optimization

## [1.2.0] - 2026-03-20

### Changed

- Full architecture refactoring and cleanup
- Dead code removal
- Project structure optimization

## [1.1.6] - 2026-03-20

### Added

- Release documentation

## [1.1.5] - 2026-03-20

### Changed

- Simplified CI release workflow

## [1.1.4] - 2026-03-19

### Added

- Keyboard shortcut system
- Export functionality improvements

## [1.1.3] - 2026-03-19

### Fixed

- Android APK build and upload pipeline

## [1.1.2] - 2026-03-19

### Added

- Cross-platform packaging configuration

## [1.1.1] - 2026-03-19

### Added

- Floating notes component (browser extension prototype)

## [1.1.0] - 2026-03-19

### Added

- Project introduction and contact information

## [1.0.0] - 2026-03-18

### Added

- Initial release of MindNotes Pro
- Freehand drawing with perfect-freehand
- Basic canvas with undo/redo
- LocalStorage persistence

[Unreleased]: https://github.com/11suixing11/mindnotes-pro/compare/v6.0.3...HEAD
[6.0.3]: https://github.com/11suixing11/mindnotes-pro/compare/v6.0.2...v6.0.3
[6.0.2]: https://github.com/11suixing11/mindnotes-pro/compare/v6.0.1...v6.0.2
[6.0.1]: https://github.com/11suixing11/mindnotes-pro/compare/v6.0.0...v6.0.1
[6.0.0]: https://github.com/11suixing11/mindnotes-pro/compare/v5.3.0...v6.0.0
[5.3.0]: https://github.com/11suixing11/mindnotes-pro/compare/v5.2.0...v5.3.0
[5.2.0]: https://github.com/11suixing11/mindnotes-pro/compare/v5.1.2...v5.2.0
[5.1.2]: https://github.com/11suixing11/mindnotes-pro/compare/v5.1.1...v5.1.2
[5.1.1]: https://github.com/11suixing11/mindnotes-pro/compare/v5.1.0...v5.1.1
[5.1.0]: https://github.com/11suixing11/mindnotes-pro/compare/v5.0.1...v5.1.0
[5.0.1]: https://github.com/11suixing11/mindnotes-pro/compare/v5.0.0...v5.0.1
[5.0.0]: https://github.com/11suixing11/mindnotes-pro/compare/v4.0.0...v5.0.0
[4.0.0]: https://github.com/11suixing11/mindnotes-pro/compare/v3.3.0...v4.0.0
[3.3.0]: https://github.com/11suixing11/mindnotes-pro/compare/v3.2.0...v3.3.0
[3.2.0]: https://github.com/11suixing11/mindnotes-pro/compare/v3.1.0...v3.2.0
[3.1.0]: https://github.com/11suixing11/mindnotes-pro/compare/v3.0.0...v3.1.0
[3.0.0]: https://github.com/11suixing11/mindnotes-pro/compare/v2.2.0...v3.0.0
[2.2.0]: https://github.com/11suixing11/mindnotes-pro/compare/v2.1.4...v2.2.0
[2.1.4]: https://github.com/11suixing11/mindnotes-pro/compare/v2.1.3...v2.1.4
[2.1.3]: https://github.com/11suixing11/mindnotes-pro/compare/v2.1.0...v2.1.3
[2.1.0]: https://github.com/11suixing11/mindnotes-pro/compare/v2.0.0...v2.1.0
[2.0.0]: https://github.com/11suixing11/mindnotes-pro/compare/v1.3.1...v2.0.0
[1.3.1]: https://github.com/11suixing11/mindnotes-pro/compare/v1.3.0...v1.3.1
[1.3.0]: https://github.com/11suixing11/mindnotes-pro/compare/v1.2.2...v1.3.0
[1.2.2]: https://github.com/11suixing11/mindnotes-pro/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/11suixing11/mindnotes-pro/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.6...v1.2.0
[1.1.6]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.5...v1.1.6
[1.1.5]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.4...v1.1.5
[1.1.4]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.3...v1.1.4
[1.1.3]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.2...v1.1.3
[1.1.2]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.1...v1.1.2
[1.1.1]: https://github.com/11suixing11/mindnotes-pro/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/11suixing11/mindnotes-pro/compare/v1.0.0...v1.1.0




