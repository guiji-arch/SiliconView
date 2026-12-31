# Run with a regular PowerShell session. Requires Rust MSVC, Python 3.11+ and NSIS 3.
param([string]$Makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe")
$ErrorActionPreference='Stop'
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location $PSScriptRoot
try {
    $registry=if($env:CARGO_HOME){$env:CARGO_HOME}else{Join-Path $HOME '.cargo'}
    $env:CARGO_ENCODED_RUSTFLAGS=@(
        '-C','target-feature=+crt-static',
        "--remap-path-prefix=$PSScriptRoot=/siliconview",
        "--remap-path-prefix=$registry=/cargo",
        "--remap-path-prefix=$HOME=/user"
    ) -join [char]31
    New-Item -ItemType Directory -Force 'dist' | Out-Null
    cargo test --locked --release
    if ($LASTEXITCODE) {throw 'Rust tests failed'}
    cargo build --locked --release
    if ($LASTEXITCODE) {throw 'Cargo build failed'}
    Copy-Item -LiteralPath target\release\siliconview.exe -Destination dist\SiliconView.exe -Force
    python notices.py
    if ($LASTEXITCODE) {throw 'Notices failed'}
    $page=Get-Content -LiteralPath docs\index.html -Raw -Encoding utf8
    $css=Get-Content -LiteralPath docs\font.css -Raw -Encoding utf8
    $ofl=Get-Content -LiteralPath docs\OFL.txt -Raw -Encoding utf8
    $page=$page.Replace('<link rel="stylesheet" href="font.css">',"<style>$css/*$ofl*/</style>")
    foreach ($asset in @("icon.png","terrace.svg","crop.png","viewer.png")) {
        $mime=if ($asset.EndsWith('.svg')) {'image/svg+xml'} else {'image/png'}
        $data=[Convert]::ToBase64String([IO.File]::ReadAllBytes((Resolve-Path "docs\$asset").Path))
        $page=$page.Replace('"' + $asset + '"','"data:'+$mime+';base64,'+$data+'"')
    }
    [IO.File]::WriteAllText((Join-Path $PWD 'dist\SiliconView.html'),$page,[Text.UTF8Encoding]::new($false))
    & $Makensis /INPUTCHARSET UTF8 /V3 installer\SiliconView.nsi
    if ($LASTEXITCODE) { throw 'Installer build failed' }
    $files=@("SiliconView.exe","SiliconView-Setup-x64.exe","SiliconView.html")
    $lines=foreach ($name in $files) {
        $digest=(Get-FileHash -LiteralPath "dist\$name" -Algorithm SHA256).Hash.ToLowerInvariant()
        "$digest  $name"
    }
    $lines | Set-Content -LiteralPath 'dist\SHA256SUMS.txt' -Encoding ascii
    Get-ChildItem -LiteralPath dist | Format-Table Name,Length
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS=$oldFlags
    Pop-Location
}
