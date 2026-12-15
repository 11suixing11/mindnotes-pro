<div align="center">
  <img src=".github/cover.svg" width="100%" alt="MindNotes Pro 本地优先白板" />
  <p><strong>在课件上圈重点，在白板上推演，把零散想法整理成思维导图。</strong><br />打开就能画，无需账号，内容保存在自己的设备上。</p>
  <p>
    <a href="https://11suixing11.github.io/mindnotes-pro/"><img src="https://img.shields.io/badge/打开在线白板-0f7d78?style=for-the-badge" alt="打开在线白板" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows_x64_安装版-514bb8?style=for-the-badge" alt="下载 Windows x64 安装版" /></a>
    <a href="https://github.com/11suixing11/mindnotes-pro/releases/tag/v5.3.0"><img src="https://img.shields.io/badge/全部下载-v5.3.0-1b4356?style=for-the-badge" alt="查看 v5.3.0 全部下载" /></a>
  </p>
  <p><a href="README.md">English</a> · <strong>简体中文</strong> · <a href="README_JA.md">日本語</a> &nbsp; | &nbsp; <a href="CHANGELOG.md">更新日志</a> · <a href="https://github.com/11suixing11/mindnotes-pro/issues">反馈问题</a></p>
</div>

## 选一种打开方式

| 平台        | 入口                                                                                                                                                                                                                                                         | 适合的场景                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| 浏览器      | [立即开画](https://11suixing11.github.io/mindnotes-pro/)                                                                                                                                                                                                     | 直接绘图、编辑导图，首次完整加载后可离线使用。                 |
| Windows x64 | [安装版](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-setup.exe) · [免安装版](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0-windows-x64-portable.exe) | 讲课、演示、录屏时呼出悬浮工具栏，在屏幕上批注或打开独立白板。 |
| Linux x64   | [AppImage](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.AppImage)                                                                                                                                              | 添加可执行权限后打开。置顶与鼠标穿透效果取决于桌面环境。       |
| 自行部署    | [网页静态资源包](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/mindnotes-pro-v5.3.0.tar.gz)                                                                                                                                          | 解压后用 HTTPS 静态站点托管，无需应用后端。                    |

Windows 程序尚未进行代码签名，可用 [SHA256SUMS](https://github.com/11suixing11/mindnotes-pro/releases/download/v5.3.0/SHA256SUMS) 核对下载文件。免安装版仍将画板保存在本机用户目录里，换电脑时请带上 JSON 备份。

## 在课件上圈重点，保留笔迹继续翻页

<p align="center"><img src=".github/floating-toolbar.png" width="700" alt="悬浮工具栏，可勾选会话屏幕，切换屏幕批注与白板，选择绘图工具或创建导图" /></p>

1. 展开悬浮按钮，启动时默认勾选主屏。要更换屏幕，在 **会话屏幕** 勾选一块或多块显示器，点 **应用**，再点 **屏幕批注**。
2. 按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>D</kbd> 让鼠标穿过笔迹，点击下方课件翻页。再按一次继续批注。
3. 点击 **白板** 打开可调整大小的置顶画板。白板顶部只保留 **白板材质** 和 **底色**。画笔、颜色、撤销和导出都在悬浮栏，图层、模板库和笔输入设置在 **更多** 里。
4. 按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>W</kbd> 收起或呼出，结束后从托盘菜单退出。

要把当前画布移到另一块屏幕，请在同一次 **应用** 前取消原屏并勾选目标屏。勾选多屏时每块屏幕有独立的画布，点击哪块画布，悬浮栏就跟到哪块屏幕。重启后默认只开主屏，重新勾选副屏可继续使用第二张画布。

批注和白板各自保存内容、撤销历史和恢复草稿。导出批注时只包含画上的内容，不会截取下方课件或桌面。

## 用一张导图安排观星之夜

网页端点 **思维导图**，桌面悬浮栏点 **导图**。双击中心主题改名，选中主题后按 <kbd>Tab</kbd> 添加子主题，按 <kbd>Enter</kbd> 添加同级主题。分支变多时，在网页端点 **整理** 或在悬浮栏选 **更多 → 整理导图** 重新排版。

<p align="center"><img src=".github/stargazing.png" width="900" alt="桌面白板中的观星计划，包含时间、地点、装备三个分支和六个子主题" /></p>

**也可以从一段文字开始。** 复制下面三行，在画布上按 <kbd>Ctrl</kbd> + <kbd>V</kbd>。如果无法直接粘贴，网页端点 **文件**，桌面端点悬浮栏的 **导出当前画布**，再选 **粘贴 Mermaid 代码**，粘贴后点 **生成到画布**。图形可以逐个移动，文字也可以修改。

```text
flowchart LR
  A[查看天气] --> B{晴天吗}
  B -->|是| C[出发观星]
```

支持部分 Mermaid 流程图和思维导图语法。白板内置导图向右展开，目前不支持折叠分支或读写 `.xmind` 文件。

## 把草图变成可以分享的讲义

| 想做的事 | 可以使用的工具                                                                      |
| -------- | ----------------------------------------------------------------------------------- |
| 手写推导 | 在支持的设备上调整钢笔压感、压力响应、笔尾擦除和侧键动作，配合文字、图形和图片。    |
| 整理内容 | 使用图层、组合、对齐、锁定、吸附和网格，也可以从 5 个内置模板开始或保存自定义模板。 |
| 讲解习题 | 把题目图片设为背景，选择覆盖或平铺，在上面标出推导步骤。                            |
| 发给同学 | 按完整可见内容导出透明 PNG、JPEG、PDF 或 SVG，导出范围不受当前缩放影响。            |

> [!IMPORTANT]
> **升级、换设备或清除网站数据前，请先备份。** 网页端点 **文件 → JSON 备份**。桌面端逐一点击要保留的画布，在悬浮栏点 **导出当前画布 → JSON 备份**。网页按站点在 IndexedDB 保存一张画板，与桌面端分开存储。导入通过校验后会替换当前画板。项目没有云同步和多人协作服务，也不分析画布内容。

<details>
<summary><strong>从源码运行与验证</strong></summary>

使用 Node.js 22.22.2 或更高版本和 npm。

```bash
git clone https://github.com/11suixing11/mindnotes-pro.git
cd mindnotes-pro
npm ci --include=dev
npm run dev
```

访问 [localhost:3000](http://localhost:3000)，或使用 `npm run dev:desktop` 同时启动 Vite 和 Electron。

| 命令                                       | 用途                                                          |
| ------------------------------------------ | ------------------------------------------------------------- |
| `npm run check`                            | 代码规范、类型、依赖边界、单测和网页生产构建                  |
| `npx playwright install chromium`          | 首次运行端到端测试前安装浏览器                                |
| `npm run test:e2e`                         | 构建并验证浏览器主要操作                                      |
| `npm run test:desktop`                     | 在 Windows 和 PowerShell 7 上验证窗口层级、鼠标穿透与重启恢复 |
| `npm run build:desktop -- --publish never` | 将当前系统的桌面包输出到 `release/`                           |

桌面测试使用 `temp/desktop-qa/` 中的独立资料目录，会短暂移动鼠标并恢复位置。单测请使用 `NODE_ENV=test`。Node 26 下设置 `NODE_OPTIONS=--no-experimental-webstorage` 可避免与 jsdom 冲突。

</details>

<details>
<summary><strong>存储、迁移与恢复</strong></summary>

当前数据库为 `mindnotes-pro-v5`。首次运行会尝试只读导入旧版 v4 数据，保留原数据库。空数据库也会尝试迁移更早的 `mindnotes-drawing-data` 文档。导入支持 v5 JSON 备份和兼容的历史格式，文件损坏时会显示错误。替换画板前请保留原始备份。

</details>

## 项目资料

[参与贡献](CONTRIBUTING.md) · [项目架构](ARCHITECTURE.md) · [路线图](ROADMAP.md) · [安全反馈](SECURITY.md) · [MIT 许可证](LICENSE)
