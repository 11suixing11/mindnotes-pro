<div align="center">
  <img src=".github/cover.svg" width="100%" alt="MindNotes Pro — local-first whiteboard" />
  <p><strong>Draw over a slide, sketch on a blank board, or turn an outline into a mind map.</strong><br />Your work stays on your device. No account required.</p>
  <p>
    <a href="https://11suixing11.github.io/mindnotes-pro/"><img src="https://img.shields.io/badge/Open_web_app-0f7d78?style=for-the-badge" alt="Open web app" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows_x64-514bb8?style=for-the-badge" alt="Download the Windows x64 installer" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/tag/v5.3.0"><img src="https://img.shields.io/badge/All_downloads-v5.3.0-1b4356?style=for-the-badge" alt="All v5.3.0 downloads" /></a>
  </p>
  <p><strong>English</strong> · <a href="README_CN.md">简体中文</a> · <a href="README_JA.md">日本語</a> &nbsp; | &nbsp; <a href="CHANGELOG.md">What's new</a> · <a href="https://github.com/11suixing11/mindnotes-pro/issues">Feedback</a></p>
</div>

## Pick a workspace

| Where you work  | Get started                                                                                                                                                                                                                                                     | What you get                                                                                  |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Browser         | [Open the canvas](https://11suixing11.github.io/mindnotes-pro/)                                                                                                                                                                                                 | Drawing, editable diagrams and offline use after the first load.                              |
| Windows x64     | [Installer](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe) · [Portable](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-portable.exe) | A floating launcher, transparent annotations and a separate always-on-top board.              |
| Linux x64       | [AppImage](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.AppImage)                                                                                                                                                 | Make the file executable before opening. Overlay behavior depends on the desktop environment. |
| Your own server | [Static web build](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.tar.gz)                                                                                                                                           | Extract and serve over HTTPS. No application backend required.                                |

The interface is in Simplified Chinese. The Windows builds are unsigned. Check your download against [SHA256SUMS](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/SHA256SUMS). The portable app saves to the local user profile. To move your work to another computer, export a JSON backup.

## Draw over a presentation

<p align="center"><img src=".github/floating-toolbar.png" width="700" alt="Floating toolbar with display checkboxes, annotation and board modes, drawing tools and a mind map button" /></p>

1. Expand the floating button. The primary display is selected at startup. To change it, check one or more displays under **会话屏幕**, click **应用**, then choose **屏幕批注**.
2. Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>D</kbd> to click through the ink and advance a slide. Press again to draw.
3. Choose **白板** for a resizable board. Its header has just the paper style and background color controls. Use the floating toolbar for drawing, undo and export. **更多** opens layers, templates and pen input settings.
4. Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>W</kbd> to collapse or reopen the workspace. Use the tray menu to quit.

To move one canvas, uncheck its display and check the new one before clicking **应用**. Selecting multiple displays gives each its own canvas. Click a canvas to move the toolbar to that display. After restarting, select the second display again to resume its canvas.

The board and annotation layer keep separate drawings, undo histories and recovery drafts. An export includes your marks. The slide underneath stays out of the file.

## Plan a night under the stars

Choose **思维导图** on the web or **导图** in the floating toolbar. Double-click the center topic to rename it. Select a topic and press <kbd>Tab</kbd> for a child or <kbd>Enter</kbd> for a sibling. To rearrange branches, choose **整理** on the web or **更多 → 整理导图** in the floating toolbar.

<p align="center"><img src=".github/stargazing.png" width="900" alt="MindNotes Pro desktop board with a stargazing plan grouped by when to go, where to go and what to bring" /></p>

**Try it with text.** Copy the three lines below and press <kbd>Ctrl</kbd> + <kbd>V</kbd> on the canvas. If clipboard access is unavailable, open **文件** on the web or **导出当前画布** in the floating toolbar. Choose **粘贴 Mermaid 代码**, paste the code and select **生成到画布**. You can move the resulting shapes and edit their labels.

```text
flowchart LR
  A[Check the sky] --> B{Clear?}
  B -->|Yes| C[Go stargazing]
```

The importer supports a subset of Mermaid flowcharts and mind maps. Native mind maps grow to the right. Branch folding and `.xmind` files are unsupported.

## From sketch to handout

| Task                 | Tools                                                                                                         |
| -------------------- | ------------------------------------------------------------------------------------------------------------- |
| Sketch               | Pen pressure and response, eraser tip and side-button settings on supported tablets, shapes, text and images. |
| Organize             | Layers, grouping, alignment, locking, snap, grids, five built-in templates and custom templates.              |
| Annotate a worksheet | Import a background image and choose cover or tile placement.                                                 |
| Share                | Export the full visible content as transparent PNG, JPEG, PDF or SVG, independent of the current zoom.        |

> [!IMPORTANT]
> **Back up before upgrading or clearing site data.** Choose **文件 → JSON 备份** on the web. On desktop, click each canvas you want to keep and choose **导出当前画布 → JSON 备份** in the floating toolbar. The browser keeps one board per origin in IndexedDB. Desktop data is separate. Importing replaces the current board after validation. There is no account, hosted sync or drawing analytics.

<details>
<summary><strong>Run from source and verify a build</strong></summary>

Use Node.js 22.22.2 or newer and npm.

```bash
git clone https://github.com/11suixing11/mindnotes-pro.git
cd mindnotes-pro
npm ci --include=dev
npm run dev
```

Open [localhost:3000](http://localhost:3000) or use `npm run dev:desktop` to start Vite and Electron together.

| Command                                    | Purpose                                                                                 |
| ------------------------------------------ | --------------------------------------------------------------------------------------- |
| `npm run check`                            | Lint, type checks, dependency boundaries, unit tests and production web build           |
| `npx playwright install chromium`          | Install the browser for the first E2E run                                               |
| `npm run test:e2e`                         | Build and exercise browser workflows                                                    |
| `npm run test:desktop`                     | Verify native window order, input passthrough and recovery on Windows with PowerShell 7 |
| `npm run build:desktop -- --publish never` | Package the current platform into `release/`                                            |

The desktop test uses `temp/desktop-qa/`, briefly moves the pointer and restores it. For unit tests use `NODE_ENV=test`. On Node 26 set `NODE_OPTIONS=--no-experimental-webstorage` to avoid conflicts with jsdom.

</details>

<details>
<summary><strong>Storage, migration and recovery</strong></summary>

The current database is `mindnotes-pro-v5`. On first use, v5 can read the old v4 database without deleting it. An empty installation can also recover earlier `mindnotes-drawing-data` content when available. JSON import accepts v5 backups and supported legacy formats. Malformed files produce a visible error. Keep a separate backup before replacing a board.

</details>

## Project

[Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
