# Native WGPU smoke with synthetic egui events and framebuffer screenshots.
# Uses the real application in an isolated data directory; requires no desktop focus.
param([ValidateSet('debug','release')][string]$Configuration='release',[switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$mindnotesRoot = Split-Path -Parent $PSScriptRoot
if(-not $SkipBuild) {
    $mindnotesBuild=@('build','--example','native_smoke')
    if($Configuration -eq 'release'){$mindnotesBuild+='--release'}
    & "$PSScriptRoot/cargo.ps1" -CargoArguments $mindnotesBuild
    if ($LASTEXITCODE -ne 0) { throw 'Cannot build the native smoke driver.' }
}
$mindnotesRun = Join-Path $mindnotesRoot ('artifacts/smoke-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $mindnotesRun -Force | Out-Null
$mindnotesPreviousData = $env:MINDNOTES_DATA_DIR
$mindnotesProcess = $null
try {
    $env:MINDNOTES_DATA_DIR = $mindnotesRun
    $mindnotesExecutable = Join-Path $mindnotesRoot "target/$Configuration/examples/native_smoke.exe"
    $mindnotesSample = Join-Path $mindnotesRoot 'examples/sample-board.json'
    foreach ($mindnotesPass in @('draw','reload')) {
        $mindnotesArgument = if ($mindnotesPass -eq 'draw') { '"' + $mindnotesSample + '"' } else { '--reload' }
        $mindnotesProcess = Start-Process -FilePath $mindnotesExecutable -ArgumentList $mindnotesArgument -WindowStyle Hidden -PassThru -RedirectStandardError (Join-Path $mindnotesRun ($mindnotesPass + '-stderr.txt')) -RedirectStandardOutput (Join-Path $mindnotesRun ($mindnotesPass + '-stdout.txt'))
        if (-not $mindnotesProcess.WaitForExit(25000)) { throw "Native $mindnotesPass timed out. See $mindnotesRun" }
        if ($mindnotesProcess.ExitCode -ne 0) { throw "Native $mindnotesPass exited with code $($mindnotesProcess.ExitCode). See $mindnotesRun" }
        $mindnotesBoard = Get-Content -LiteralPath (Join-Path $mindnotesRun 'board.json') -Raw | ConvertFrom-Json
        if ($mindnotesBoard.document.elements.Count -ne 11) { throw "Expected 10 sample elements plus one stroke after undo/redo. Got $($mindnotesBoard.document.elements.Count)." }
        $mindnotesScreenshot = Join-Path $mindnotesRun $(if ($mindnotesPass -eq 'draw') { 'window.png' } else { 'reload.png' })
        if ((Get-Item -LiteralPath $mindnotesScreenshot).Length -lt 10000) { throw "Native screenshot is empty: $mindnotesScreenshot" }
    }
    $mindnotesHistoryReport=Get-Content -LiteralPath (Join-Path $mindnotesRun 'history-restart-pass.json') -Raw | ConvertFrom-Json
    if($mindnotesHistoryReport.status -ne 'PASS'){throw 'History restart verification failed'}
    [pscustomobject]@{ Status='PASS'; Elements=11; PointerAndUndoRedo='PASS'; Restart='PASS'; UndoRedoAfterRestart='PASS'; Screenshot=(Join-Path $mindnotesRun 'window.png'); Artifacts=$mindnotesRun } | Format-List
} finally {
    $env:MINDNOTES_DATA_DIR = $mindnotesPreviousData
    if ($mindnotesProcess -and -not $mindnotesProcess.HasExited) { Stop-Process -Id $mindnotesProcess.Id -Force }
}
