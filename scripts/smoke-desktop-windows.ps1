# Native annotation QA: briefly moves the cursor and restores it in the driver.
param([ValidateSet('debug','release')][string]$Configuration = 'release', [switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$mindnotesRoot = Split-Path -Parent $PSScriptRoot
if (-not $IsWindows) { throw 'Windows is required for native hit testing.' }
if (-not $SkipBuild) {
    $mindnotesBuildArgs = @('build', '--example', 'desktop_smoke')
    if ($Configuration -eq 'release') { $mindnotesBuildArgs += '--release' }
    & "$PSScriptRoot/cargo.ps1" -CargoArguments $mindnotesBuildArgs
    if ($LASTEXITCODE -ne 0) { throw 'Cannot build the desktop smoke driver.' }
}
$mindnotesRun = Join-Path $mindnotesRoot ('artifacts/desktop-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $mindnotesRun | Out-Null
$mindnotesPreviousData = $env:MINDNOTES_DATA_DIR
$mindnotesProcess = $null
try {
    $env:MINDNOTES_DATA_DIR = $mindnotesRun
    $mindnotesExe = Join-Path $mindnotesRoot ("target/$Configuration/examples/desktop_smoke.exe")
    foreach ($mindnotesPass in @('draw','reload')) {
        $mindnotesStart = @{ FilePath=$mindnotesExe; WindowStyle='Hidden'; PassThru=$true; RedirectStandardError=(Join-Path $mindnotesRun ($mindnotesPass + '-stderr.txt')); RedirectStandardOutput=(Join-Path $mindnotesRun ($mindnotesPass + '-stdout.txt')) }
        if ($mindnotesPass -eq 'reload') { $mindnotesStart.ArgumentList = '--reload' }
        $mindnotesProcess = Start-Process @mindnotesStart
        if (-not $mindnotesProcess.WaitForExit(30000)) { throw "Native desktop $mindnotesPass timed out. See $mindnotesRun" }
        if ($mindnotesProcess.ExitCode -ne 0) { throw "Native desktop $mindnotesPass failed ($($mindnotesProcess.ExitCode)). See $mindnotesRun" }
        $mindnotesReportPath = Join-Path $mindnotesRun $(if ($mindnotesPass -eq 'draw') { 'desktop-pass.json' } else { 'desktop-reload-pass.json' })
        $mindnotesReport = Get-Content -LiteralPath $mindnotesReportPath -Raw | ConvertFrom-Json
        if ($mindnotesReport.status -ne 'PASS') { throw "Invalid native report: $mindnotesReportPath" }
    }
    [pscustomobject]@{Status='PASS'; TransparentGpuFrame='PASS'; NativePointer='PASS'; HitTestingAndPassthrough='PASS'; InteractiveFloatingToolbar='PASS'; IndependentAnnotationRestart='PASS'; Artifacts=$mindnotesRun} | Format-List
} finally {
    $env:MINDNOTES_DATA_DIR = $mindnotesPreviousData
    if ($mindnotesProcess -and -not $mindnotesProcess.HasExited) { Stop-Process -Id $mindnotesProcess.Id -Force }
}
