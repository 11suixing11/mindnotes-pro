# Real native floating pen QA: moves the pointer briefly, then restores it.
param([ValidateSet('debug','release')][string]$Configuration='release',[switch]$SkipBuild)
$ErrorActionPreference='Stop'
$mindnotesRoot=Split-Path -Parent $PSScriptRoot
if(-not $IsWindows){throw 'Windows is required.'}
if(-not $SkipBuild){
 $mindnotesBuild=@('build','--example','pen_smoke')
 if($Configuration -eq 'release'){$mindnotesBuild+='--release'}
 & "$PSScriptRoot/cargo.ps1" -CargoArguments $mindnotesBuild
 if($LASTEXITCODE -ne 0){throw 'Pen driver build failed.'}
}
$mindnotesRun=Join-Path $mindnotesRoot ('artifacts/pen-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $mindnotesRun | Out-Null
$mindnotesOldData=$env:MINDNOTES_DATA_DIR
$mindnotesProcess=$null
try{
 $env:MINDNOTES_DATA_DIR=$mindnotesRun
 $mindnotesProcess=Start-Process -FilePath (Join-Path $mindnotesRoot ("target/$Configuration/examples/pen_smoke.exe")) -WindowStyle Hidden -PassThru -RedirectStandardError (Join-Path $mindnotesRun 'stderr.txt') -RedirectStandardOutput (Join-Path $mindnotesRun 'stdout.txt')
 if(-not $mindnotesProcess.WaitForExit(55000)){throw "Pen smoke timed out. See $mindnotesRun"}
 if($mindnotesProcess.ExitCode -ne 0){Get-Content -LiteralPath (Join-Path $mindnotesRun 'stderr.txt');throw "Pen smoke failed ($($mindnotesProcess.ExitCode)). See $mindnotesRun"}
 $mindnotesReport=Get-Content -LiteralPath (Join-Path $mindnotesRun 'pen-pass.json') -Raw | ConvertFrom-Json
 if($mindnotesReport.status -ne 'PASS'){throw 'Invalid pen report.'}
 $mindnotesReport | Add-Member -NotePropertyName Artifacts -NotePropertyValue $mindnotesRun
 $mindnotesReport | Format-List
}finally{
 $env:MINDNOTES_DATA_DIR=$mindnotesOldData
 if($mindnotesProcess -and -not $mindnotesProcess.HasExited){Stop-Process -Id $mindnotesProcess.Id -Force}
}
