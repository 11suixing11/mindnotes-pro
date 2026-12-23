# The GNU Rust distribution ships a linker and dlltool, but needs a GNU assembler.
# Install only local binutils and its runtime DLLs, from the official MSYS2 repository.
$ErrorActionPreference = 'Stop'
$mindnotesRoot = Split-Path -Parent $PSScriptRoot
$mindnotesTools = Join-Path $mindnotesRoot '.tools'
$mindnotesExtract = Join-Path $mindnotesTools 'mingw'
New-Item -ItemType Directory -Path $mindnotesExtract -Force | Out-Null
$mindnotesPackages = @(
    'binutils-2.47-5-any',
    'gettext-runtime-1.0-1-any',
    'libwinpthread-git-12.0.0.r747.g1a99f8514-1-any',
    'zlib-ng-compat-2.3.3-5-any',
    'zstd-1.6.0-1-any',
    'libiconv-1.19.1-1-any'
)
foreach ($mindnotesPackage in $mindnotesPackages) {
    $mindnotesFilename = 'mingw-w64-x86_64-' + $mindnotesPackage + '.pkg.tar.zst'
    $mindnotesArchive = Join-Path $mindnotesTools $mindnotesFilename
    if (-not (Test-Path -LiteralPath $mindnotesArchive)) {
        Write-Host "Downloading $mindnotesFilename"
        Invoke-WebRequest -Uri ('https://repo.msys2.org/mingw/mingw64/' + $mindnotesFilename) -OutFile $mindnotesArchive -TimeoutSec 120
    }
    & tar -xf $mindnotesArchive -C $mindnotesExtract
    if ($LASTEXITCODE -ne 0) { throw "Cannot extract $mindnotesFilename" }
}
& (Join-Path $mindnotesExtract 'mingw64/bin/as.exe') --version
if ($LASTEXITCODE -ne 0) { throw 'The local GNU assembler cannot start.' }
