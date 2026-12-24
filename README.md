<div align="center">

# MindNotes Pro

**A local-first whiteboard and screen annotation tool, rebuilt in native Rust.**

[![Rust](https://img.shields.io/badge/Rust-native-000000?logo=rust)](https://www.rust-lang.org/) [![Windows](https://img.shields.io/badge/Windows-x64-0078D4?logo=windows)](https://github.com/11suixing11/mindnotes-pro/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-2f6fdb.svg)](LICENSE)

[Download the installer](https://github.com/11suixing11/mindnotes-pro/releases/latest) · [Download portable ZIP](https://github.com/11suixing11/mindnotes-pro/releases/latest) · [Migration notes](MIGRATION.md)

</div>

![MindNotes Pro native Rust release](docs/images/hero.png)

![MindNotes native whiteboard with Mermaid flowchart and rich text](docs/images/whiteboard.png)

MindNotes keeps drawing, editable diagrams, presentations and screen ink in one desktop workspace. The Rust edition replaces the browser and Electron runtime with a native egui / eframe / WGPU application. Your boards stay on your machine and the app works offline after download.

## Get started

### Windows installer

Download MindNotes-Pro-6.0.3-windows-x64-setup.exe, run it, and choose whether to create Start menu and desktop shortcuts. The installer adds the whiteboard and floating pen entries, registers an uninstaller, and keeps your boards when you remove the program.

### Portable edition

Download MindNotes-Pro-6.0.3-windows-x64-portable.zip, extract it anywhere, and run mindnotes-rs.exe. mindnotes-pen.exe opens the floating pen directly. No Node.js, browser, Rust toolchain or administrator rights are needed.

## What you can do

- Draw on an infinite canvas with nine brushes, pressure response, smooth strokes, shapes, arrows and local or whole-stroke erasing.
- Add Chinese and Latin text with bold, italic, underline, alignment and background styles. Insert PNG, JPEG and WebP images from files, drag and drop or the clipboard.
- Select, transform, rotate, group, lock, align and distribute elements. Organize content across layers and export the whole document as SVG, PNG, JPEG or PDF.
- Build editable mind maps and import the common Mermaid mindmap, flowchart and graph subset. Rectangles, circles, diamonds, branch labels, directions and cycles remain ordinary editable elements.
- Annotate any desktop app with the floating pen. Expand the small launcher, choose a brush, draw over slides or videos, switch to mouse-through mode with Ctrl+Alt+P, then collapse to save and restore the session.
- Recover work after a restart. Atomic saves, .bak recovery files, per-screen annotation files, file locks and persisted undo/redo history protect local sessions.

![MindNotes floating pen with brush controls](docs/images/floating-pen.png)

## Shortcuts

| Action | Default shortcut |
| --- | --- |
| Select, pen, eraser, pan, text | V, B, E, H, T |
| Undo / redo | Ctrl+Z / Ctrl+Y |
| Save / import / export JSON | Ctrl+S / Ctrl+O / Ctrl+Shift+S |
| Clear the current canvas | Ctrl+Shift+Delete |
| Fit content / reset view | F / 0 |
| Show or hide the board | Ctrl+Alt+M |
| Toggle screen annotation | Ctrl+Alt+D |
| Toggle mouse-through mode | Ctrl+Alt+P |
| Expand or collapse floating pen | Ctrl+Alt+W |

All in-app shortcuts can be rebound in Settings.

## Migration from the original MindNotes Pro

In the original app, export a v4 or v5 JSON backup. In Rust MindNotes, choose the document title menu -> 导入 JSON. The source file is never modified. Native session history starts on the first save in the Rust app, so undo history that was already discarded by the old app cannot be reconstructed.

The current Rust edition is a Windows x64 desktop release. The migration matrix records the remaining platform and hardware work, including per-screen whiteboards, pen-tail eraser support, physical multi-display and tablet validation, installers on other platforms, and code signing.

## Local data and privacy

By default, data lives in %LOCALAPPDATA%\MindNotes-RS\. Set MINDNOTES_DATA_DIR to use an isolated folder for tests or a portable workflow. The program does not upload board contents. JSON import and export are explicit local actions.

The app writes a temporary file, flushes it, and replaces the target. If a board is damaged but its .bak is valid, the damaged original is retained and the backup is restored. A second process cannot overwrite a locked board.

## Build and verify

    ./scripts/cargo.ps1 test --all-targets
    ./scripts/cargo.ps1 fmt --check
    ./scripts/cargo.ps1 -CargoArguments @('clippy', '--all-targets', '--', '-D', 'warnings')
    ./scripts/cargo.ps1 build --release --bins --examples
    ./scripts/smoke-windows.ps1
    ./scripts/smoke-desktop-windows.ps1
    ./scripts/smoke-pen-windows.ps1
    ./scripts/package-windows.ps1

The checked-in scripts prepare the local GNU linker inside .tools/ without changing the system PATH. The verified environment is Windows x64, Rust 1.100.1 and the x86_64-pc-windows-gnu target.

## Project layout

    src/model.rs, geometry.rs, transforms.rs   document model and geometry
    src/workspace/                             transactions, selection and history
    src/storage.rs, preferences.rs             atomic persistence, recovery and settings
    src/templates.rs, mindmap/                 templates, mind maps and Mermaid
    src/render.rs, svg.rs, export.rs            native rendering and export
    src/app/                                   board, floating pen and desktop orchestration
    scripts/                                   reproducible build, smoke and packaging commands

MindNotes Pro v5.3.0 remains the compatibility reference at the original repository https://github.com/11suixing11/mindnotes-pro. This repository contains the native Rust implementation and is licensed under MIT.

