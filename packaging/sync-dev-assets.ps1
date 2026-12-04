[CmdletBinding()]
param(
    [string]$Workspace,
    [string]$Remote = 'shogun:',
    [string]$Rclone = 'rclone',
    [switch]$ReplaceExisting
)

$ErrorActionPreference = 'Stop'
if (!$Workspace) { $Workspace = Split-Path -Parent $PSScriptRoot }
$workspacePath = (Resolve-Path -LiteralPath $Workspace).Path
$assetLock = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'dev-assets.lock.json') -Raw | ConvertFrom-Json
if ($assetLock.sha256 -cnotmatch '\A[0-9a-f]{64}\z') {
    throw 'Invalid SHA-256 in dev-assets.lock.json.'
}

$cache = Join-Path ([IO.Path]::GetTempPath()) 'shogun-dev-assets'
[IO.Directory]::CreateDirectory($cache) | Out-Null
$archivePath = Join-Path $cache ($assetLock.sha256 + '.zip')
if (!(Test-Path -LiteralPath $archivePath -PathType Leaf)) {
    if ($Rclone -eq 'rclone' -and !(Get-Command $Rclone -ErrorAction SilentlyContinue) -and $env:LOCALAPPDATA) {
        $localRclone = Join-Path $env:LOCALAPPDATA 'Programs/rclone/rclone.exe'
        if (Test-Path -LiteralPath $localRclone -PathType Leaf) { $Rclone = $localRclone }
    }
    $download = Join-Path $cache ([guid]::NewGuid().ToString() + '.part')
    try {
        & $Rclone copyto ($Remote.TrimEnd('/') + $assetLock.object) $download | Out-Host
        if ($LASTEXITCODE -ne 0) { throw 'rclone could not download the development resource archive.' }
        if ((Get-FileHash -LiteralPath $download).Hash -ine $assetLock.sha256) {
            throw 'The downloaded resource archive did not match the locked SHA-256.'
        }
        try { [IO.File]::Move($download, $archivePath) }
        catch [IO.IOException] {
            if (!(Test-Path -LiteralPath $archivePath -PathType Leaf)) { throw }
        }
    } finally {
        if (Test-Path -LiteralPath $download) { Remove-Item -LiteralPath $download }
    }
}
if ((Get-FileHash -LiteralPath $archivePath).Hash -ine $assetLock.sha256) {
    throw "The cached archive failed SHA-256 verification. Remove '$archivePath' and run the script again."
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($archivePath)
try {
    $files = @{}
    $updates = @(
        foreach ($entry in $archive.Entries) {
            if ($entry.FullName.EndsWith('/')) { continue }
            if ($entry.FullName -cnotmatch '\A(?:assets|packaging)(?:/[A-Za-z0-9_-][A-Za-z0-9_.-]*)+\z' -or
                $files.ContainsKey($entry.FullName)) {
                throw "Invalid or duplicate archive path '$($entry.FullName)'."
            }
            $files[$entry.FullName] = $true
            $destination = Join-Path $workspacePath $entry.FullName
            $exists = Test-Path -LiteralPath $destination
            if ($exists) {
                $content = $entry.Open()
                try { $expected = (Get-FileHash -InputStream $content).Hash }
                finally { $content.Dispose() }
                if ((Get-FileHash -LiteralPath $destination).Hash -eq $expected) { continue }
            }
            [pscustomobject]@{ Entry = $entry; Destination = $destination; Exists = $exists }
        }
    )
    $conflicts = @($updates | Where-Object { $_.Exists } | ForEach-Object { $_.Entry.FullName })
    if ($conflicts.Count -gt 0 -and !$ReplaceExisting) {
        throw "Local resources differ from the locked version. Review these files before using -ReplaceExisting:`n$($conflicts -join "`n")"
    }
    foreach ($update in $updates) {
        $directory = Split-Path -Parent $update.Destination
        [IO.Directory]::CreateDirectory($directory) | Out-Null
        $temporaryFile = Join-Path $directory ([guid]::NewGuid().ToString() + '.part')
        try {
            [IO.Compression.ZipFileExtensions]::ExtractToFile($update.Entry, $temporaryFile, $false)
            if ($update.Exists) {
                [IO.File]::Replace($temporaryFile, $update.Destination, [NullString]::Value)
            } else {
                [IO.File]::Move($temporaryFile, $update.Destination)
            }
        } finally {
            if (Test-Path -LiteralPath $temporaryFile) { Remove-Item -LiteralPath $temporaryFile }
        }
    }
} finally {
    $archive.Dispose()
}

Write-Output "Shogun asset bundle $($assetLock.version) is ready ($($updates.Count) updated files)."
