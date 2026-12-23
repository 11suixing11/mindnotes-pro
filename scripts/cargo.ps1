# Reproducible project-local Windows build environment; does not edit the user's PATH.
param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArguments)
$ErrorActionPreference = 'Stop'
$mindnotesRoot = Split-Path -Parent $PSScriptRoot
$mindnotesCargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
$mindnotesCargo = if ($mindnotesCargoCommand) { $mindnotesCargoCommand.Source } else { Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe' }
$mindnotesRustc = Join-Path (Split-Path -Parent $mindnotesCargo) 'rustc.exe'
if (-not (Test-Path -LiteralPath $mindnotesCargo)) { throw 'Rust is missing. Install Rust with rustup first.' }
$mindnotesPreviousPath = $env:PATH
$mindnotesPreviousLinker = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER
Push-Location -LiteralPath $mindnotesRoot
try {
    $mindnotesSysroot = (& $mindnotesRustc --print sysroot).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve the Rust toolchain.' }
    $env:PATH = (Split-Path -Parent $mindnotesCargo) + ';' + $env:PATH
    if ($mindnotesSysroot -like '*windows-gnu*') {
        $mindnotesBinutils = Join-Path $mindnotesRoot '.tools/mingw/mingw64/bin'
        if (-not (Test-Path -LiteralPath (Join-Path $mindnotesBinutils 'as.exe'))) { & "$PSScriptRoot/setup-windows.ps1" }
        $mindnotesSelfContained = Join-Path $mindnotesSysroot 'lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained'
        $env:PATH = $mindnotesBinutils + ';' + $mindnotesSelfContained + ';' + $env:PATH
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = Join-Path $mindnotesSelfContained 'x86_64-w64-mingw32-gcc.exe'
    }
    & $mindnotesCargo @CargoArguments
    $mindnotesExitCode = $LASTEXITCODE
} finally {
    $env:PATH = $mindnotesPreviousPath
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $mindnotesPreviousLinker
    Pop-Location
}
exit $mindnotesExitCode
