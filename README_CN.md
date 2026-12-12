<div align="center">
  <img src="public/icons/icon-192x192.png" width="88" alt="MindNotes Pro 图标" />
  <h1>MindNotes Pro</h1>
  <p><strong>随时呼出的桌面悬浮白板，支持屏幕批注、自由绘图和思维导图。</strong></p>
  <p>不要求账号，不依赖云端工作区，不分析画布内容。打开就能画。</p>
  <p>
    <a href="https://11suixing11.github.io/mindnotes-pro"><strong>打开在线版</strong></a>
    ·
    <a href="README.md">English</a>
    ·
    <a href="README_JA.md">日本語</a>
  </p>
  <p>
    <a href="https://github.com/11suixing11/mindnotes-pro/actions/workflows/ci.yml"><img src="https://github.com/11suixing11/mindnotes-pro/actions/workflows/ci.yml/badge.svg" alt="CI 状态" /></a>
    <img src="https://img.shields.io/badge/version-5.1.2-0f766e" alt="版本 5.1.2" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2563eb" alt="MIT 许可证" /></a>
    <img src="https://img.shields.io/badge/storage-local--first-16a34a" alt="本地优先存储" />
  </p>
</div>

<p align="center">
  <img src=".github/floating-toolbar.png" width="700" alt="包含屏幕批注、白板、绘图与思维导图入口的悬浮工具栏" />
</p>

<p align="center">
  <img src=".github/mindmap-board.png" width="900" alt="独立桌面白板中的可编辑思维导图与主题操作条" />
</p>

## 桌面悬浮白板

桌面端启动后显示一个置顶悬浮按钮，点击展开工具栏。拖动工具栏标题区域或悬浮按钮右下角的拖动柄可以移动位置。

- **屏幕批注**：在当前显示器上使用透明画布书写，底下的网页、课件或 IDE 保持可见。
- **操作桌面**：笔迹继续显示，鼠标穿过批注层操作下方软件；点击“继续批注”恢复书写。
- **独立白板**：打开可调整大小的置顶白板，使用完整的绘图、模板、图层和导出工具。
- **思维导图**：创建中心主题，选中主题后按 `Tab` 添加子主题、按 `Enter` 添加同级主题；双击修改文字，点击“整理”重新排列分支。
- **收起与退出**：`Ctrl+Alt+W` 呼出/收起；`Ctrl+Alt+D` 切换批注层的鼠标穿透。白板内无弹窗、未编辑文字时也可按 `Esc` 收起。托盘菜单可打开白板、批注或退出。

屏幕批注和独立白板使用不同的 Electron 存储会话，各自保存笔迹、撤销历史和恢复草稿。切换模式不会覆盖另一边的内容，正常退出前会尝试提交当前文字与保存画板。导出的是白板/批注内容，不会截取下方软件的画面。

这版借鉴 Excalidraw 的自由画布和对象编辑方式、XMind 的主题/分支操作；目前导图使用向右树形布局，不支持 `.xmind` 文件和折叠分支。屏幕批注覆盖进入该模式时鼠标所在的显示器，多显示器同时批注、激光笔和截图批注尚未实现。

上述悬浮工作区与思维导图属于尚未发布的开发预览，已发布版本仍为 5.1.2。

```bash
npm ci --include=dev
npm run dev:desktop
```

Windows 构建：`npm run build:desktop`。浏览器版仍可使用绘图和导图；桌面置顶和鼠标穿透由 Electron 提供。

Windows 原生冒烟检查可运行 `npm run test:desktop`，会使用项目 `temp/desktop-qa/` 下的独立测试资料目录，创建测试窗口并短暂移动鼠标验证穿透，结束后恢复鼠标位置。报告和截图保存在同目录，不读取日常白板数据。Node 26 下运行单元测试时，可通过环境变量 `NODE_OPTIONS=--no-experimental-webstorage` 避开原生 Web Storage 与 jsdom 的冲突；React 测试应使用 `NODE_ENV=test`。

## v5 现在能完成什么

MindNotes Pro 首次打开就是一张可以直接使用的空白画布。v5 的目标不是继续堆演示功能，而是把少量核心流程做完整。

| 范围     | 当前行为                                                                           |
| -------- | ---------------------------------------------------------------------------------- |
| 绘制     | 多种画笔预设、笔压笔迹、矩形、圆形、直线、箭头、文字和图片                         |
| 编辑     | 选择、移动、缩放、旋转、组合、锁定、复制粘贴、撤销重做，以及行为可预测的局部擦除   |
| 工作区   | 单画板、图层、背景、网格、吸附和缩放                                               |
| 模板     | 5 个内置可编辑模板，也可以把当前内容保存为自定义模板                               |
| 持久化   | 当前画板自动保存到 IndexedDB；偏好与自定义模板保存在本地                           |
| 导入导出 | 按完整内容导出 PNG、JPEG、PDF、SVG；严格 v5 JSON 备份；兼容导入 v4、v3 和旧版 JSON |
| 运行方式 | Web / 离线 PWA；Electron 悬浮工具栏、透明屏幕批注和独立白板                        |

## “本地优先”的实际含义

- 当前画板保存在当前浏览器来源的 IndexedDB 数据库 `mindnotes-pro-v5` 中。
- 首次启动会只读导入可用的 v4 数据；原 `mindnotes-pro-v4` 数据库不会被删除。
- 项目不提供账号、托管同步或多人实时协作。
- 清除浏览器站点数据可能删除本地画板。重要内容应定期导出 JSON 备份。
- 导入 JSON 时会替换当前画板，不会打开第二张画板。
- v5 首次启动且数据库为空时，会尽量迁移旧的 `mindnotes-drawing-data` 本地文档。

## 快速开始

环境要求：Node.js `>=22.22.2` 和 npm。

```bash
git clone https://github.com/11suixing11/mindnotes-pro.git
cd mindnotes-pro
npm ci
npm run dev
```

Vite 默认运行在 [http://localhost:3000](http://localhost:3000)。

## 常用命令

| 命令                    | 用途                                          |
| ----------------------- | --------------------------------------------- |
| `npm run dev`           | 启动浏览器开发服务器                          |
| `npm run build`         | 类型检查并构建 Web 应用                       |
| `npm run preview`       | 预览生产构建                                  |
| `npm run test:run`      | 执行一次 Vitest 测试套件                      |
| `npm run test:coverage` | 执行单元与集成测试并检查覆盖率阈值            |
| `npm run test:e2e`      | 构建应用并运行 Chromium 关键用户流程          |
| `npm run test:desktop`  | 构建并验证 Windows 原生悬浮窗口流程           |
| `npm run lint`          | 对应用源码执行 ESLint                         |
| `npm run check`         | 执行 lint、测试、Web 构建和 Electron 类型检查 |
| `npm run dev:desktop`   | 同时启动 Vite 与 Electron 桌面壳              |
| `npm run build:desktop` | 构建 Web 应用并打包当前桌面平台               |

第一次在本地运行 E2E 前需要安装 Playwright 浏览器：

```bash
npx playwright install chromium
```

## 导出与恢复

图片与画板导出使用完整可见内容的边界，不受当前平移和缩放影响。PNG 保留透明背景；JPEG 与 PDF 使用画板背景；SVG 尽量保留矢量内容。

v5 JSON 备份协议是明确且可验证的：

```json
{
  "format": "mindnotes-pro-backup",
  "version": 5,
  "exportedAt": "2026-07-31T00:00:00.000Z",
  "document": {
    "title": "项目画布",
    "elements": [],
    "layers": [],
    "activeLayerId": "layer-default",
    "bgColor": "#ffffff",
    "backgroundStyle": "plain"
  }
}
```

格式损坏或版本不支持时，应用会明确报错；导入失败不会静默丢弃当前文档。

## 代码结构

```text
src/
├── canvas/        渲染、几何、画笔与导出辅助函数
├── components/    React 界面与浏览器交互编排
├── eraser/        简单几何橡皮擦与空间索引
├── keyboard/      快捷键定义与匹配
├── store/         Zustand 切片、IndexedDB、数据协议与备份
└── templates/     内置与自定义可编辑模板

electron/
├── main.mts       悬浮工具栏、屏幕批注、独立白板、托盘和快捷键
└── preload.cts    启用沙箱的受限桌面通信桥

e2e/               Playwright 关键用户流程
```

模块归属规则与当前重构重点见 [ARCHITECTURE.md](ARCHITECTURE.md)。

## 产品边界

当前明确不做托管云存储、账号体系、画布内容遥测和多人实时编辑。这些能力会改变项目的隐私与维护模型，不属于当前目标。

接下来的工程重点是可靠性：缩小指针与渲染模块、继续改善无障碍体验、用数据验证大文档性能，并完善发布自动化。详见 [ROADMAP.md](ROADMAP.md)。

## 参与贡献

欢迎范围清楚的 bug 修复、回归测试、无障碍改进和准确的文档修改。提交 PR 前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

安全问题请按 [SECURITY.md](SECURITY.md) 私下报告；版本变化记录在 [CHANGELOG.md](CHANGELOG.md)。

## 许可证

[MIT](LICENSE)
