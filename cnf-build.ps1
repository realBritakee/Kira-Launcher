# Builds CNF ("larp", by the author "cnf" on Fluxer) from the author's own src.zip and
# packs it for Kira's "CNF Original" card (launcher\target\cnf\cnf-<date>.zip).
# Nothing of the author's prebuilt larp.zip is used: larp.exe and its replacement
# shaders come from src.zip, SDL3.dll from SDL's GitHub release, D3D12Core.dll from
# Microsoft's Agility SDK package on nuget.org (both pinned by checksum).
#
#   .\launcher\cnf-build.ps1 -Source C:\Users\me\Downloads\src.zip -Posted "2026-12-06 00:18"
#
# -Posted is the date and time of the author's Fluxer post (there is no other version).
# The build runs in -Work (default %TEMP%\cnf-build), outside the repository.
# A build script that differs from the reviewed ones stops the run: read it, then
# run again with -AcceptBuildScripts (and add its hash to $reviewed below).
# Needs: Rust (rustup takes the version src.zip pins), Visual Studio's C++ tools,
# the Windows Kits' dxc (or DXC naming one).
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][string]$Posted,
    [string]$Work = (Join-Path $env:TEMP 'cnf-build'),
    # Default launcher\target\cnf, set below ($PSScriptRoot is empty here in Windows PowerShell 5.1).
    [string]$Out = '',
    [switch]$AcceptBuildScripts
)
# Not 'Stop': Windows PowerShell 5.1 turns cargo's progress lines on stderr into
# terminating errors. Native tools are checked by $LASTEXITCODE, cmdlets by -ErrorAction Stop.
$ErrorActionPreference = 'Continue'
Add-Type -AssemblyName System.IO.Compression.FileSystem

# Build scripts read and found harmless (path in src.zip -> sha256).
$reviewed = @{
    'apps/larp/build.rs'       = 'd38e2002390dc89ee65ec6092ce23a4e297f890b9d932d63f03e8557685a7f93'  # 2026-12-06 00:18
    'crates/larp-gpu/build.rs' = 'a4515273537285a89f800aa4c6b65181c13b8e4f5ea32eb286777cdc140a5aa9'  # 2026-12-06 00:18
    '.cargo/config.toml'       = '43a5878e8ca992af9e069b76f5e314fecbe2d55ecce610338cd6605d45609d5a'  # 2026-12-06 00:18
}

# SDL 3.4.20: the SDL3.dll CNF AMD optimized ships; sha256 as GitHub publishes it.
$sdl = @{
    Version = '3.4.20'
    Url     = 'https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-3.4.20-win32-x64.zip'
    Sha256  = '368bed8b24e44ad9ea372990814f2343fcfb9e468abb7f8f4a3bc146c7304752'
}

# Agility SDK 1.620.2: larp.exe asks for SDK version 620 from .\D3D12\ (apps/larp/src/agility.rs).
# Same package and SHA-512 as Kira's LarpCity install (launcher/src/runtimes.rs).
$d3d12 = @{
    Version = '1.620.2'
    Url     = 'https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg'
    Sha512  = 'd683ff7f5726906c3f43d299f6cdd4b1cad22f8329ccd27b3492d0a1413d9904102b8d543419bec3b3545c86bf49f6a500ebf42d95c999aa0969e5d693032735'
    Entry   = 'build/native/bin/x64/D3D12Core.dll'
}

function Get-Hash([string]$Path, [string]$Algorithm = 'SHA256') {
    (Get-FileHash -LiteralPath $Path -Algorithm $Algorithm -ErrorAction Stop).Hash.ToLowerInvariant()
}

function Get-EntryHash($Entry) {
    $sha = [Security.Cryptography.SHA256]::Create()
    $stream = $Entry.Open()
    try { (($sha.ComputeHash($stream)) | ForEach-Object { $_.ToString('x2') }) -join '' }
    finally { $stream.Dispose(); $sha.Dispose() }
}

function Write-Text([string]$Path, [string]$Text) {
    [IO.File]::WriteAllText($Path, $Text, (New-Object Text.UTF8Encoding($false)))
}

# Checks every entry (no absolute path, no '..'), the source tree's marker files and
# the build scripts against $reviewed. Returns the build scripts' hashes.
function Test-Source([string]$Zip) {
    $archive = [IO.Compression.ZipFile]::OpenRead($Zip)
    try {
        $names = @($archive.Entries | ForEach-Object { $_.FullName })
        $bad = $names | Where-Object { $_ -match '(^|[\\/])\.\.([\\/]|$)' -or $_ -match '^([\\/]|[A-Za-z]:)' }
        if ($bad) { throw "src.zip has entries that leave its folder: $($bad -join ', ')" }
        foreach ($need in '.larp-root', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'apps/larp/Cargo.toml') {
            if ($names -notcontains $need) { throw "src.zip has no $need at its top: not larp's source tree." }
        }
        $scripts = [ordered]@{}
        $archive.Entries | Where-Object { $_.FullName -match '(^|/)build\.rs$' -or $_.FullName -eq '.cargo/config.toml' } |
            Sort-Object FullName | ForEach-Object { $scripts[$_.FullName] = Get-EntryHash $_ }
        return $scripts
    } finally { $archive.Dispose() }
}

function Assert-Reviewed($Scripts) {
    $new = @($Scripts.Keys | Where-Object { $reviewed[$_] -ne $Scripts[$_] })
    if (-not $new) { return }
    $list = ($new | ForEach-Object { "  $_  sha256 $($Scripts[$_])" }) -join "`n"
    if ($AcceptBuildScripts) { Write-Host "Build scripts accepted without a pinned hash:`n$list"; return }
    throw "These build scripts are new or changed since the last review:`n$list`nRead them first, then run again with -AcceptBuildScripts."
}

function Expand-Source([string]$Zip, [string]$Hash, [string]$Dir) {
    $marker = Join-Path $Dir '.cnf-build-source'
    if ((Test-Path -LiteralPath $marker) -and ((Get-Content -LiteralPath $marker -Raw).Trim() -eq $Hash)) {
        Write-Host "Source already unpacked in $Dir (build continues from there)."
        return
    }
    if (Test-Path -LiteralPath $Dir) { throw "$Dir exists but holds another source: remove it or pick another -Work." }
    Write-Host "Unpacking src.zip into $Dir ..."
    [IO.Compression.ZipFile]::ExtractToDirectory($Zip, $Dir)
    Write-Text $marker $Hash
}

function Find-Dxc {
    if ($env:DXC) {
        if (-not (Test-Path -LiteralPath $env:DXC)) { throw "DXC names $env:DXC, which does not exist." }
        return $env:DXC
    }
    $kits = 'C:\Program Files (x86)\Windows Kits\10\bin'
    $found = Get-ChildItem -LiteralPath $kits -Directory -ErrorAction SilentlyContinue |
        ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path -LiteralPath $_ } | Sort-Object
    if ($found) { return @($found)[-1] }
    $onPath = Get-Command dxc.exe -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    throw 'No dxc found (Windows Kits 10 or DXC): install the Windows SDK.'
}

# Downloads $Url into $Cache once; every run checks the file's checksum.
function Get-Pinned([string]$Url, [string]$Cache, [string]$Algorithm, [string]$Expected) {
    $file = Join-Path $Cache ([IO.Path]::GetFileName($Url))
    if (-not (Test-Path -LiteralPath $file)) {
        Write-Host "Downloading $Url ..."
        $part = "$file.part"
        curl.exe -fsSL --retry 2 -o $part $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed: $Url" }
        Move-Item -LiteralPath $part -Destination $file -Force -ErrorAction Stop
    }
    $have = Get-Hash $file $Algorithm
    if ($have -ne $Expected) {
        Remove-Item -LiteralPath $file -ErrorAction SilentlyContinue
        throw "$([IO.Path]::GetFileName($file)): $Algorithm $have, expected $Expected (file removed)."
    }
    return $file
}

function Copy-ZipEntry([string]$Zip, [string]$Entry, [string]$To) {
    $archive = [IO.Compression.ZipFile]::OpenRead($Zip)
    try {
        $found = $archive.Entries | Where-Object { $_.FullName -eq $Entry } | Select-Object -First 1
        if (-not $found) { throw "$([IO.Path]::GetFileName($Zip)) has no $Entry." }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($found, $To, $true)
    } finally { $archive.Dispose() }
}

function Invoke-Build([string]$Dir) {
    Write-Host 'Building larp.exe (cargo build --release --locked -p larp) ...'
    $oldFlags = $env:RUSTFLAGS
    # Static C runtime: no MSVC DLLs needed beside larp.exe.
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    Push-Location -LiteralPath $Dir
    try {
        cargo build --release --locked -p larp
        if ($LASTEXITCODE -ne 0) { throw 'The larp build failed.' }
        # Inside the source tree, so rustup answers with the version src.zip pins.
        $script:rust = (rustc --version) -join ''
    } finally {
        Pop-Location
        $env:RUSTFLAGS = $oldFlags
    }
}

# The package's folder: bin\larp.exe, bin\shader-replace\, bin\D3D12\, bin\SDL3.dll, LICENSE.
function New-Package([string]$Dir, [string]$Stage, [string]$SdlZip, [string]$Nupkg) {
    if (Test-Path -LiteralPath $Stage) { Remove-Item -LiteralPath $Stage -Recurse -Force -ErrorAction Stop }
    $bin = Join-Path $Stage 'bin'
    New-Item -ItemType Directory -Path (Join-Path $bin 'D3D12') -Force -ErrorAction Stop | Out-Null
    Copy-Item -LiteralPath (Join-Path $Dir 'target\release\larp.exe') -Destination $bin -ErrorAction Stop
    $shaders = Join-Path $Dir 'target\shader-replace'
    $sources = @(Get-ChildItem -LiteralPath (Join-Path $Dir 'shaders\replace') -Filter '*.hlsl').Count
    $compiled = @(Get-ChildItem -LiteralPath $shaders -Filter '*.dxil').Count
    if ($compiled -ne $sources) { throw "$compiled compiled shaders for $sources sources in $shaders." }
    Copy-Item -LiteralPath $shaders -Destination (Join-Path $bin 'shader-replace') -Recurse -ErrorAction Stop
    Copy-ZipEntry $SdlZip 'SDL3.dll' (Join-Path $bin 'SDL3.dll')
    Copy-ZipEntry $Nupkg $d3d12.Entry (Join-Path $bin 'D3D12\D3D12Core.dll')
    Copy-Item -LiteralPath (Join-Path $Dir 'LICENSE') -Destination $Stage -ErrorAction Stop
    return $compiled
}

function Write-Notes([string]$Stage, [string]$Version, [string]$Hash, $Scripts, [int]$Shaders) {
    Write-Text (Join-Path $Stage 'version.txt') "$Version`r`nsrc.zip sha256 $Hash`r`n"
    $lines = @(
        "CNF (larp) built by Kira from its author's src.zip.",
        "Version: $Version (the author's Fluxer post of $Posted)",
        "src.zip sha256: $Hash",
        "Built: $((Get-Date).ToString('yyyy-MM-dd HH:mm')) with $rust, cargo build --release --locked -p larp, static C runtime",
        "larp.exe sha256: $(Get-Hash (Join-Path $Stage 'bin\larp.exe'))",
        "Replacement shaders: $Shaders (compiled by the Windows Kits' dxc)",
        "SDL3.dll: SDL $($sdl.Version), $($sdl.Url)",
        "D3D12\D3D12Core.dll: Agility SDK $($d3d12.Version), $($d3d12.Url)",
        "Build scripts (sha256):"
    ) + @($Scripts.Keys | ForEach-Object { "  $_ $($Scripts[$_])" }) + @(
        "Nothing of the author's prebuilt larp.zip is in this package.",
        "License: GPL-3.0-or-later (LICENSE); the source is the src.zip named above."
    )
    Write-Text (Join-Path $Stage 'BUILD.txt') (($lines -join "`r`n") + "`r`n")
}

# Windows Defender scans the package without removing anything; a finding stops the run.
function Invoke-DefenderScan([string]$Stage) {
    $mp = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'
    if (-not (Test-Path -LiteralPath $mp)) { throw 'Windows Defender (MpCmdRun.exe) not found: the package was not scanned.' }
    Write-Host 'Windows Defender scans the package ...'
    $report = & $mp -Scan -ScanType 3 -File $Stage -DisableRemediation
    $code = $LASTEXITCODE
    if ($code -eq 2) { throw "Windows Defender flags the package (nothing was removed):`n$($report -join "`n")" }
    if ($code -ne 0) { throw "Windows Defender's scan did not finish (exit $code):`n$($report -join "`n")" }
    if (-not (Test-Path -LiteralPath (Join-Path $Stage 'bin\larp.exe'))) { throw 'larp.exe is gone after the scan.' }
    Write-Host 'Windows Defender found nothing.'
}

if (-not $Out) { $Out = Join-Path $PSScriptRoot 'target\cnf' }
$Source = (Resolve-Path -LiteralPath $Source -ErrorAction Stop).Path
try { $when = [datetime]::ParseExact($Posted, 'yyyy-MM-dd HH:mm', [Globalization.CultureInfo]::InvariantCulture) }
catch { throw "-Posted must look like 2026-12-06 00:18 (the author's post date and time), not '$Posted'." }
$version = 'cnf-' + $when.ToString('yyyy.MM.dd.HHmm')

$hash = Get-Hash $Source
Write-Host "src.zip sha256 $hash"
$scripts = Test-Source $Source
Assert-Reviewed $scripts

$job = Join-Path $Work $hash.Substring(0, 12)
$src = Join-Path $job 'src'
$cache = Join-Path $Work 'downloads'
New-Item -ItemType Directory -Path $cache -Force -ErrorAction Stop | Out-Null
Expand-Source $Source $hash $src
$env:DXC = Find-Dxc
Write-Host "dxc: $env:DXC"

$sdlZip = Get-Pinned $sdl.Url $cache 'SHA256' $sdl.Sha256
$nupkg = Get-Pinned $d3d12.Url $cache 'SHA512' $d3d12.Sha512
Invoke-Build $src

$stage = Join-Path $job 'package'
$shaders = New-Package $src $stage $sdlZip $nupkg
Write-Notes $stage $version $hash $scripts $shaders
Invoke-DefenderScan $stage

New-Item -ItemType Directory -Path $Out -Force -ErrorAction Stop | Out-Null
$zip = Join-Path $Out "$version.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -ErrorAction Stop }
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
Write-Host "Package: $zip"
Write-Host "sha256 $(Get-Hash $zip)"
