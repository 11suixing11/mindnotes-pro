# Build a self-contained portable directory and ZIP. No user data is packaged.
param([switch]$SkipBuild, [string]$Version = '6.0.3')
$ErrorActionPreference = 'Stop'
$mindnotesRoot = Split-Path -Parent $PSScriptRoot
if (-not $SkipBuild) {
    & "$PSScriptRoot/cargo.ps1" build --release --bin mindnotes-rs --bin mindnotes-pen
    if ($LASTEXITCODE -ne 0) { throw 'Release board build failed.' }
    & "$PSScriptRoot/cargo.ps1" build --release --features installer --bin mindnotes-setup
    if ($LASTEXITCODE -ne 0) { throw 'Release installer build failed.' }
}
$mindnotesStamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$mindnotesName = 'MindNotes-RS-windows-x64-' + $mindnotesStamp
$mindnotesDist = Join-Path $mindnotesRoot 'dist'
$mindnotesPackage = Join-Path $mindnotesDist $mindnotesName
New-Item -ItemType Directory -Path $mindnotesPackage | Out-Null
Copy-Item -LiteralPath (Join-Path $mindnotesRoot 'target/release/mindnotes-rs.exe') -Destination $mindnotesPackage
Copy-Item -LiteralPath (Join-Path $mindnotesRoot 'target/release/mindnotes-pen.exe') -Destination $mindnotesPackage
foreach ($mindnotesFile in @('README.md','MIGRATION.md','CHANGELOG.md','LICENSE')) { Copy-Item -LiteralPath (Join-Path $mindnotesRoot $mindnotesFile) -Destination $mindnotesPackage }
$mindnotesPackageImages = Join-Path $mindnotesPackage 'docs/images'
New-Item -ItemType Directory -Path $mindnotesPackageImages -Force | Out-Null
foreach ($mindnotesImage in @('hero.png','whiteboard.png','floating-pen.png')) { Copy-Item -LiteralPath (Join-Path $mindnotesRoot ('docs/images/' + $mindnotesImage)) -Destination $mindnotesPackageImages }
Copy-Item -LiteralPath (Join-Path $mindnotesRoot 'examples/sample-board.json') -Destination $mindnotesPackage
$mindnotesUsage = @'
MindNotes RS 原生桌面版 · 历史恢复与绘图补齐

双击同目录 mindnotes-rs.exe 启动，不需要安装 Node.js、浏览器组件或 Rust。
双击 mindnotes-pen.exe 直接启动悬浮笔，只显示可拖动的小按钮；主白板内也能从显示器菜单打开。

悬浮笔使用：点小按钮展开 → 点画笔或荧光笔，即可在网页、课件等普通窗口上标记。
点鼠标图标或 Ctrl+Alt+P，笔迹保留并允许点击下面的窗口；再次点画笔恢复标记。
减号或 Ctrl+Alt+W 收起为按钮，保存并隐藏笔迹；再次展开恢复。拖动握柄可移动位置。
支持橡皮、颜色、粗细、撤销重做、可撤销清屏；更多菜单提供屏幕选择、图层、模板和导出。
颜色面板的“笔刷”可切换全部九种笔刷。白板与每屏批注从本版开始保存撤销 / 重做历史，退出重启可继续撤销。
悬浮笔与主白板的内容、历史和笔色独立；Esc 可从绘图切回鼠标模式。

上方悬浮工具组切换工具，下方调整颜色、粗细和笔刷；空白页可点模板直接开始。
左上角白板标题可导入、备份与重命名；右上角省略号菜单内有画纸、设置和帮助。
文字菜单支持中英文粗体；Mermaid 导入保留常用节点形状、分支标签与布局方向。
桌面批注：右上角显示器图标选择屏幕并开启。Ctrl+Alt+P 切换穿透，独立悬浮栏可恢复输入。
Ctrl+Alt+M 显示 / 收起白板；Ctrl+Alt+D 开关批注；托盘可恢复窗口或保存退出。
点击工具栏垃圾桶可一键清屏，清屏后可以用 Ctrl+Z 撤销；键盘快捷键为 Ctrl+Shift+Delete。

日常数据默认保存在本机用户目录的 MindNotes-RS 文件夹中，不保存在此 ZIP。
换电脑前请分别导出白板和各屏批注的 JSON。导入不会修改原来的备份文件。

MIGRATION.md 列出已迁移能力和仍需补齐的差异；README.md 是源码说明。
'@
Set-Content -LiteralPath (Join-Path $mindnotesPackage '开始使用.txt') -Value $mindnotesUsage -Encoding utf8
$mindnotesFiles = @(Get-ChildItem -LiteralPath $mindnotesPackage -File -Recurse | Sort-Object FullName | ForEach-Object { [ordered]@{name=[IO.Path]::GetRelativePath($mindnotesPackage,$_.FullName).Replace('\','/'); bytes=$_.Length; sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()} })
[ordered]@{application='MindNotes RS'; target='x86_64-pc-windows-gnu'; builtAt=(Get-Date).ToString('o'); files=$mindnotesFiles} | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $mindnotesPackage 'manifest.json') -Encoding utf8
$mindnotesArchive = Join-Path $mindnotesDist ($mindnotesName + '.zip')
Compress-Archive -LiteralPath $mindnotesPackage -DestinationPath $mindnotesArchive
$mindnotesHash = (Get-FileHash -LiteralPath $mindnotesArchive -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath ($mindnotesArchive + '.sha256') -Value ($mindnotesHash + '  ' + [IO.Path]::GetFileName($mindnotesArchive)) -Encoding ascii
$mindnotesReleaseArchive = Join-Path $mindnotesDist ('MindNotes-Pro-' + $Version + '-windows-x64-portable.zip')
Copy-Item -LiteralPath $mindnotesArchive -Destination $mindnotesReleaseArchive -Force
$mindnotesReleaseHash = (Get-FileHash -LiteralPath $mindnotesReleaseArchive -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath ($mindnotesReleaseArchive + '.sha256') -Value ($mindnotesReleaseHash + '  ' + [IO.Path]::GetFileName($mindnotesReleaseArchive)) -Encoding ascii
$mindnotesInstaller = Join-Path $mindnotesDist ('MindNotes-Pro-' + $Version + '-windows-x64-setup.exe')
Copy-Item -LiteralPath (Join-Path $mindnotesRoot 'target/release/mindnotes-setup.exe') -Destination $mindnotesInstaller -Force
$mindnotesInstallerHash = (Get-FileHash -LiteralPath $mindnotesInstaller -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath ($mindnotesInstaller + '.sha256') -Value ($mindnotesInstallerHash + '  ' + [IO.Path]::GetFileName($mindnotesInstaller)) -Encoding ascii
[pscustomobject]@{Executable=(Join-Path $mindnotesPackage 'mindnotes-rs.exe'); FloatingPen=(Join-Path $mindnotesPackage 'mindnotes-pen.exe'); Archive=$mindnotesReleaseArchive; Installer=$mindnotesInstaller; Bytes=(Get-Item -LiteralPath $mindnotesReleaseArchive).Length; SHA256=$mindnotesReleaseHash; InstallerSHA256=$mindnotesInstallerHash} | Format-List
