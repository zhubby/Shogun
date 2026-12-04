[CmdletBinding()]
param(
    [ValidateSet('release', 'debug')]
    [string]$BuildProfile = 'release',
    [switch]$SkipBuild,
    [string]$BinaryPath
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    throw 'Run this script on Windows.'
}
if ($BinaryPath -and -not $SkipBuild) {
    throw '-BinaryPath requires -SkipBuild.'
}

$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$manifestText = [IO.File]::ReadAllText((Join-Path $projectRoot 'Cargo.toml'))
$versionMatch = [regex]::Match($manifestText, '(?m)^version\s*=\s*"([0-9A-Za-z.+-]+)"\s*$')
if (-not $versionMatch.Success) { throw 'Cannot read the package version.' }
$version = $versionMatch.Groups[1].Value

if (-not $SkipBuild) {
    $cargoArgs = @('build', '--bin', 'shogun', '--locked', '-j', '1', '--message-format=json-render-diagnostics')
    if ($BuildProfile -eq 'release') { $cargoArgs += '--release' }
    Push-Location -LiteralPath $projectRoot
    try {
        # Cargo writes progress to stderr even on success. Check its exit code.
        $ErrorActionPreference = 'Continue'
        $buildLines = & cargo @cargoArgs
        $buildExit = $LASTEXITCODE
        $ErrorActionPreference = 'Stop'
        if ($buildExit -ne 0) { throw "Cargo build failed with exit code $buildExit." }
    }
    finally {
        $ErrorActionPreference = 'Stop'
        Pop-Location
    }
    $artifacts = @($buildLines | Where-Object { $_ } | ForEach-Object { $_ | ConvertFrom-Json } |
        Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'shogun' -and $_.executable })
    if ($artifacts.Count -eq 0) { throw 'Cargo did not report the game executable.' }
    $BinaryPath = $artifacts[-1].executable
}
elseif (-not $BinaryPath) {
    $BinaryPath = Join-Path $projectRoot "target/$BuildProfile/shogun.exe"
}

$binary = (Resolve-Path -LiteralPath $BinaryPath).Path
$suffix = if ($BuildProfile -eq 'debug') { '-debug' } else { '' }
$packageName = "shogun-$version$suffix"
$dist = Join-Path $projectRoot 'dist'
# A fresh staging directory avoids mixing old assets or deleting previous builds.
$runId = [DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss') + '-' + [Guid]::NewGuid().ToString('N').Substring(0, 8)
$stage = Join-Path $dist "windows/$runId/$packageName"
$archive = Join-Path $dist "shogun-$version-windows$suffix.zip"
New-Item -ItemType Directory -Path $stage -Force | Out-Null
Copy-Item -LiteralPath $binary -Destination (Join-Path $stage 'shogun.exe')
foreach ($file in @('LICENSE', 'packaging/windows/Shogun.ico', 'packaging/PLAYING.zh-CN.md', 'packaging/ASSET-SOURCES.zh-CN.md', 'packaging/windows/start-compatible.cmd', 'packaging/THIRD-PARTY-NOTICES.zh-CN.md')) {
    Copy-Item -LiteralPath (Join-Path $projectRoot $file) -Destination $stage
}
Copy-Item -LiteralPath (Join-Path $projectRoot 'vendor/winit/LICENSE') -Destination (Join-Path $stage 'winit-LICENSE.txt')
Copy-Item -LiteralPath (Join-Path $projectRoot 'vendor/winit/SHOGUN-PATCH.md') -Destination (Join-Path $stage 'winit-SHOGUN-PATCH.md')
function Invoke-ShogunUtility([string]$Arguments) {
    $processInfo = New-Object Diagnostics.ProcessStartInfo
    $processInfo.FileName = Join-Path $stage 'shogun.exe'
    $processInfo.Arguments = $Arguments
    $processInfo.WorkingDirectory = [IO.Path]::GetTempPath()
    $processInfo.UseShellExecute = $false
    $processInfo.CreateNoWindow = $true
    $processInfo.RedirectStandardOutput = $true
    $processInfo.RedirectStandardError = $true
    $process = New-Object Diagnostics.Process
    $process.StartInfo = $processInfo
    try {
        [void]$process.Start()
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(30000)) {
            $process.Kill()
            $process.WaitForExit()
            throw 'Game packaging utility timed out.'
        }
        if ($process.ExitCode -ne 0) { throw "Game packaging utility failed: $($stderr.Result)" }
        return $stdout.Result | ConvertFrom-Json
    }
    finally { $process.Dispose() }
}

# The built game and installation audit share packaging/runtime-assets.json.
# Only runtime images and notices are copied; authoring originals stay in source.
$assetSource = Join-Path $projectRoot 'assets'
$assetDestination = Join-Path $stage 'assets'
$stagedAssets = Invoke-ShogunUtility ('--stage-runtime-assets "{0}" "{1}"' -f $assetSource, $assetDestination)

# Smoke-test from outside the repository without touching player data.
$check = Invoke-ShogunUtility '--verify-installation'
$expectedAssets = (Resolve-Path -LiteralPath $assetDestination).Path
$checkedAssets = $check.assets_dir
if ($checkedAssets.StartsWith('\\?\UNC\')) { $checkedAssets = '\\' + $checkedAssets.Substring(8) }
elseif ($checkedAssets.StartsWith('\\?\')) { $checkedAssets = $checkedAssets.Substring(4) }
if ($check.status -ne 'ok' -or [IO.Path]::GetFullPath($checkedAssets) -ne [IO.Path]::GetFullPath($expectedAssets)) {
    throw 'The staged game did not load its own bundled assets.'
}
foreach ($property in @('files', 'bytes', 'officer_portraits', 'terrain_present')) {
    if ($stagedAssets.$property -ne $check.runtime_assets.$property) {
        throw "Runtime asset audit differs from staging: $property"
    }
}

$files = @(Get-ChildItem -LiteralPath $stage -File -Recurse | Sort-Object FullName | ForEach-Object {
    [ordered]@{
        path = $_.FullName.Substring($stage.Length + 1).Replace('\', '/')
        bytes = $_.Length
        sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    }
})
$packageManifest = [ordered]@{
    version = $version
    profile = $BuildProfile
    created_utc = [DateTime]::UtcNow.ToString('o')
    scenarios_checked = $check.scenarios_checked
    selectable_starts_checked = $check.selectable_starts_checked
    languages_checked = $check.languages_checked
    translation_messages_checked = $check.translation_messages_checked
    runtime_assets = $check.runtime_assets
    files = $files
}
$utf8 = New-Object Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $stage 'package-manifest.json'), ($packageManifest | ConvertTo-Json -Depth 6), $utf8)
# Windows PowerShell's Compress-Archive opens each source with FileShare.None.
# A recently verified executable can still have shared readers, even after its
# process exits. ZipFile reads with normal sharing. Publish only a complete ZIP.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archiveCandidate = Join-Path $dist "shogun-$version-windows$suffix-$runId.zip"
[IO.Compression.ZipFile]::CreateFromDirectory(
    $stage, $archiveCandidate, [IO.Compression.CompressionLevel]::Optimal, $true)
Move-Item -LiteralPath $archiveCandidate -Destination $archive -Force
$archiveHash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText("$archive.sha256", "$archiveHash  $([IO.Path]::GetFileName($archive))`n", $utf8)
Write-Output "Package: $archive"
Write-Output "Staging: $stage"
Write-Output "SHA256: $archiveHash"
