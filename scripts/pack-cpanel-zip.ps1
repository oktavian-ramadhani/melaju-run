param(
    [switch]$SkipBuild,
    [string]$OutputPath = "dist\melaju-cpanel-deploy.zip"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $repoRoot

if (-not $SkipBuild) {
    Write-Host "[1/3] Running frontend typecheck (npm run types:check)..."
    npm run types:check
    if ($LASTEXITCODE -ne 0) {
        throw "npm run types:check failed with exit code $LASTEXITCODE"
    }

    Write-Host "[2/3] Building production assets (npm run build)..."
    npm run build
    if ($LASTEXITCODE -ne 0) {
        throw "npm run build failed with exit code $LASTEXITCODE"
    }
} else {
    Write-Host "[1/3] Skipping build (--SkipBuild specified)."
}

$manifestPath = Join-Path $repoRoot "public\build\manifest.json"
if (-not (Test-Path -LiteralPath $manifestPath)) {
    throw "Missing public\build\manifest.json. Run without -SkipBuild first."
}

$absOut = if ([System.IO.Path]::IsPathRooted($OutputPath)) {
    $OutputPath
} else {
    Join-Path $repoRoot $OutputPath
}

$outDir = Split-Path -Parent $absOut
if (-not [string]::IsNullOrWhiteSpace($outDir)) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}

if (Test-Path -LiteralPath $absOut) {
    Remove-Item -LiteralPath $absOut -Force
}

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$rootFiles = @(
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    ".env.example",
    "DEPLOY_CPANEL.md"
)

$includeDirs = @(
    "src",
    "database",
    "resources\views",
    "public",
    "scripts"
)

$excludedExact = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
[void]$excludedExact.Add("public/hot")
[void]$excludedExact.Add("scripts/pack-cpanel-zip.ps1")

function Test-ShouldInclude([string]$relPosix) {
    if ($excludedExact.Contains($relPosix)) {
        return $false
    }
    $parts = $relPosix.Split('/')
    foreach ($part in $parts) {
        if ($part -eq ".DS_Store" -or $part -eq "Thumbs.db" -or $part -eq "__pycache__") {
            return $false
        }
    }
    if ($relPosix.EndsWith(".pyc", [System.StringComparison]::OrdinalIgnoreCase) -or
        $relPosix.EndsWith(".log", [System.StringComparison]::OrdinalIgnoreCase)) {
        return $false
    }
    return $true
}

Write-Host "[3/3] Creating Linux-safe ZIP archive at $absOut ..."

$entryCount = 0
$zip = [System.IO.Compression.ZipFile]::Open($absOut, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($fileRel in $rootFiles) {
        $fullPath = Join-Path $repoRoot $fileRel
        if (-not (Test-Path -LiteralPath $fullPath -PathType Leaf)) {
            throw "Required root file not found: $fileRel"
        }
        $entryName = $fileRel.Replace('\', '/')
        [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip,
            $fullPath,
            $entryName,
            [System.IO.Compression.CompressionLevel]::Optimal
        )
        $entryCount++
    }

    foreach ($dirRel in $includeDirs) {
        $dirFull = Join-Path $repoRoot $dirRel
        if (-not (Test-Path -LiteralPath $dirFull -PathType Container)) {
            continue
        }
        $files = Get-ChildItem -LiteralPath $dirFull -File -Recurse
        foreach ($file in $files) {
            $relRaw = $file.FullName.Substring($repoRoot.Length).TrimStart('\', '/')
            $relPosix = $relRaw.Replace('\', '/')
            if (-not (Test-ShouldInclude $relPosix)) {
                continue
            }
            [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $zip,
                $file.FullName,
                $relPosix,
                [System.IO.Compression.CompressionLevel]::Optimal
            )
            $entryCount++
        }
    }

    $emptyKeepEntries = @(
        "storage/app/public/.gitkeep",
        "storage/logs/.gitkeep"
    )
    foreach ($keepEntry in $emptyKeepEntries) {
        $entry = $zip.CreateEntry($keepEntry, [System.IO.Compression.CompressionLevel]::Optimal)
        $stream = $entry.Open()
        $stream.Dispose()
        $entryCount++
    }
} finally {
    $zip.Dispose()
}

$zipInfo = Get-Item -LiteralPath $absOut
$sizeMb = [Math]::Round($zipInfo.Length / 1MB, 2)
Write-Host ("Done! Created {0} ({1} entries, {2} MB)" -f $absOut, $entryCount, $sizeMb)
