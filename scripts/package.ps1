# Build the Windows release binaries and pack them: dist\goh-VERSION-TARGET.zip (+ .sha256). The counterpart of
# scripts/package.sh: one top-level folder with bin\{goh,gohd,goh-popup}.exe, LICENSE and README.md.
#
#   scripts\package.ps1 v1.2.3
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [string]$Target = 'x86_64-pc-windows-msvc'
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

& cargo build --release --locked --target $Target -p goh-daemon -p goh-popup
if ($LASTEXITCODE -ne 0) { throw 'the build failed' }

$name = "goh-$($Version -replace '^v', '')-$Target"
$stage = "dist\$name"
$zip = "dist\$name.zip"
Remove-Item $stage, $zip, "$zip.sha256" -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$stage\bin" | Out-Null
foreach ($b in 'goh', 'gohd', 'goh-popup') { Copy-Item "target\$Target\release\$b.exe" "$stage\bin\" }
Copy-Item LICENSE, README.md $stage
Compress-Archive -Path $stage -DestinationPath $zip
Remove-Item $stage -Recurse -Force

# The same line format as sha256sum, with a Unix newline: the release joins these files into SHA256SUMS.
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path (Get-Location) "$zip.sha256"), "$hash  $name.zip`n")
Write-Output $zip
