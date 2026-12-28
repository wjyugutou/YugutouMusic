#Requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [string]$Version,

    [int]$Build = 0,

    [switch]$Retag,

    [switch]$Push,

    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-Git {
    param([Parameter(Mandatory)][string[]]$Arguments)

    $output = & git @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "git $($Arguments -join ' ') failed with exit code $LASTEXITCODE"
    }
    return $output
}

function Replace-ExactlyOnce {
    param(
        [Parameter(Mandatory)][string]$Content,
        [Parameter(Mandatory)][string]$Pattern,
        [Parameter(Mandatory)][string]$Replacement,
        [Parameter(Mandatory)][string]$Label
    )

    $regex = [regex]::new($Pattern)
    $count = $regex.Matches($Content).Count
    if ($count -ne 1) {
        throw "Expected exactly 1 match for $Label, found $count"
    }
    return $regex.Replace($Content, $Replacement, 1)
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    $ver = $Version.Trim() -replace '^v', ''
    if ($ver -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
        throw "Invalid version '$Version'. Expected format like 0.2.0 or v0.2.0."
    }
    $tag = "v$ver"

    $status = Invoke-Git -Arguments @('status', '--porcelain')
    if (-not $DryRun -and $status) {
        throw "Working tree is not clean. Please commit or stash changes before releasing.`n$($status -join "`n")"
    }

    & git rev-parse -q --verify "refs/tags/$tag" | Out-Null
    $localTagExists = ($LASTEXITCODE -eq 0)
    if ($localTagExists -and -not $Retag) {
        throw "Tag '$tag' already exists locally. Use a newer version or pass -Retag to move it."
    }

    $nshPath = Join-Path $repoRoot 'nsh.json'
    $rootCargoPath = Join-Path $repoRoot 'Cargo.toml'
    $coreCargoPath = Join-Path $repoRoot 'crates/yugutou-music-core/Cargo.toml'
    $lockPath = Join-Path $repoRoot 'Cargo.lock'

    $nshText = [IO.File]::ReadAllText($nshPath)
    $rootCargoText = [IO.File]::ReadAllText($rootCargoPath)
    $coreCargoText = [IO.File]::ReadAllText($coreCargoPath)
    $lockText = [IO.File]::ReadAllText($lockPath)

    $nshJson = $nshText | ConvertFrom-Json
    $oldVersion = [string]$nshJson.version
    $oldBuild = [int]$nshJson.build
    $newBuild = $Build -gt 0 ? $Build : $oldBuild + 1

    # Preserve original formatting, indentation, and line endings
    $newNshText = Replace-ExactlyOnce $nshText '("version"\s*:\s*")[^"]+(")' "`${1}$ver`${2}" 'nsh.json version'
    $newNshText = Replace-ExactlyOnce $newNshText '("build"\s*:\s*)\d+' "`${1}$newBuild" 'nsh.json build'
    $newRootCargoText = Replace-ExactlyOnce $rootCargoText '(?ms)(\[package\].*?^version\s*=\s*")[^"]+(")' "`${1}$ver`${2}" 'Cargo.toml [package].version'
    $newCoreCargoText = Replace-ExactlyOnce $coreCargoText '(?ms)(\[package\].*?^version\s*=\s*")[^"]+(")' "`${1}$ver`${2}" 'crates/yugutou-music-core/Cargo.toml [package].version'
    $newLockText = Replace-ExactlyOnce $lockText '(?m)(^name\s*=\s*"yugutou_music"\r?\nversion\s*=\s*")[^"]+(")' "`${1}$ver`${2}" 'Cargo.lock yugutou_music version'
    $newLockText = Replace-ExactlyOnce $newLockText '(?m)(^name\s*=\s*"yugutou-music-core"\r?\nversion\s*=\s*")[^"]+(")' "`${1}$ver`${2}" 'Cargo.lock yugutou-music-core version'

    $branch = [string](Invoke-Git -Arguments @('branch', '--show-current'))
    $branch = $branch ? $branch.Trim() : 'HEAD'

    Write-Host "Release plan:"
    Write-Host "  nsh.json                   version: $oldVersion -> $ver, build: $oldBuild -> $newBuild"
    Write-Host "  Cargo.toml                 version: -> $ver"
    Write-Host "  crates/yugutou-music-core/Cargo.toml version: -> $ver"
    Write-Host "  Cargo.lock                 yugutou_music & yugutou-music-core -> $ver"
    Write-Host "  Git commit                 chore: release $tag (on $branch)"
    Write-Host "  Git tag                    $tag$(($localTagExists -and $Retag) ? ' (retag)' : '')"
    Write-Host "  Push to origin             $($Push ? 'yes' : 'no')"

    if ($DryRun) {
        Write-Host "`n[DryRun] No files or git refs were modified."
        return
    }

    [IO.File]::WriteAllText($nshPath, $newNshText)
    [IO.File]::WriteAllText($rootCargoPath, $newRootCargoText)
    [IO.File]::WriteAllText($coreCargoPath, $newCoreCargoText)
    [IO.File]::WriteAllText($lockPath, $newLockText)

    $filesToStage = @('nsh.json', 'Cargo.toml', 'crates/yugutou-music-core/Cargo.toml', 'Cargo.lock')
    Invoke-Git -Arguments (@('add', '--') + $filesToStage) | Out-Null

    & git diff --cached --quiet
    if ($LASTEXITCODE -ne 0) {
        Invoke-Git -Arguments @('commit', '-m', "chore: release $tag") | Out-Null
        Write-Host "Created commit: chore: release $tag"
    } else {
        Write-Host "Version files already match $ver (build $newBuild); skipped empty commit."
    }

    if ($Retag) {
        Invoke-Git -Arguments @('tag', '-f', $tag) | Out-Null
        Write-Host "Moved tag: $tag"
    } else {
        Invoke-Git -Arguments @('tag', $tag) | Out-Null
        Write-Host "Created tag: $tag"
    }

    if ($Push) {
        Invoke-Git -Arguments @('push', 'origin', 'HEAD') | Out-Null
        if ($Retag) {
            $remoteTag = & git ls-remote --tags origin "refs/tags/$tag"
            if ($LASTEXITCODE -eq 0 -and $remoteTag) {
                Invoke-Git -Arguments @('push', 'origin', ":refs/tags/$tag") | Out-Null
            }
        }
        Invoke-Git -Arguments @('push', 'origin', "refs/tags/$tag") | Out-Null
        Write-Host "Pushed commit and tag $tag to origin."
    } else {
        Write-Host "`nNext steps to trigger GitHub Actions release:"
        Write-Host "  git push origin HEAD"
        if ($Retag) {
            Write-Host "  git push origin :refs/tags/$tag"
        }
        Write-Host "  git push origin refs/tags/$tag"
    }
} finally {
    Pop-Location
}
