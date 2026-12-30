[CmdletBinding(SupportsShouldProcess)]
param(
    [string]$Version,
    [ValidateSet('major', 'minor', 'patch')]
    [string]$Bump
)

$ErrorActionPreference = 'Stop'
$repositoryRoot = Split-Path -Parent $PSScriptRoot
$semverPattern = '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$'

$cargoTomlPath = Join-Path $repositoryRoot 'Cargo.toml'
$packageJsonPath = Join-Path $repositoryRoot 'ui/package.json'
$tauriConfPath = Join-Path $repositoryRoot 'ui/src-tauri/tauri.conf.json'

function Invoke-ReleaseGit {
    $output = git -C $repositoryRoot @args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($args -join ' ') failed with exit code $LASTEXITCODE."
    }
    $output
}

function Read-Utf8Text([string]$Path) {
    return [System.IO.File]::ReadAllText($Path, [System.Text.UTF8Encoding]::new($false))
}

function Write-Utf8Text([string]$Path, [string]$Text) {
    [System.IO.File]::WriteAllText($Path, $Text, [System.Text.UTF8Encoding]::new($false))
}

if (-not [string]::IsNullOrWhiteSpace($Version) -and -not [string]::IsNullOrWhiteSpace($Bump)) {
    throw 'Specify only one of -Version or -Bump, not both.'
}

if ((Invoke-ReleaseGit branch --show-current) -cne 'main') {
    throw 'Check out main before tagging a release.'
}
if (Invoke-ReleaseGit status --porcelain --untracked-files=no) {
    throw 'Commit or restore tracked changes before tagging a release.'
}

$commit = Invoke-ReleaseGit rev-parse HEAD
$remoteMain = Invoke-ReleaseGit ls-remote --exit-code origin refs/heads/main
if ($commit -cne ($remoteMain -split '\s+')[0]) {
    throw 'Local main must match origin/main. Sync main and try again.'
}

$cargoContent = Read-Utf8Text $cargoTomlPath
$cargoMatch = [regex]::Match($cargoContent, '(?ms)(\[workspace\.package\][^\[]*?version\s*=\s*")([^"]+)(")')
if (-not $cargoMatch.Success) {
    throw 'Could not find [workspace.package] version in Cargo.toml.'
}
$cargoVersion = $cargoMatch.Groups[2].Value
$pkgContent = Read-Utf8Text $packageJsonPath
$pkgVersion = ($pkgContent | ConvertFrom-Json).version
$tauriContent = Read-Utf8Text $tauriConfPath
$tauriVersion = ($tauriContent | ConvertFrom-Json).version

$shouldBump = (-not [string]::IsNullOrWhiteSpace($Version)) -or (-not [string]::IsNullOrWhiteSpace($Bump))
if ($shouldBump) {
    if (-not [string]::IsNullOrWhiteSpace($Bump)) {
        $parts = [regex]::Match($tauriVersion, '^(\d+)\.(\d+)\.(\d+)')
        if (-not $parts.Success) {
            throw "Current app version '$tauriVersion' is not valid semver."
        }
        $major = [int]$parts.Groups[1].Value
        $minor = [int]$parts.Groups[2].Value
        $patch = [int]$parts.Groups[3].Value
        switch ($Bump) {
            'major' { $major++; $minor = 0; $patch = 0 }
            'minor' { $minor++; $patch = 0 }
            'patch' { $patch++ }
        }
        $targetVersion = "$major.$minor.$patch"
    } else {
        $targetVersion = $Version.TrimStart('v', 'V')
    }
} else {
    if ($cargoVersion -cne $tauriVersion -or $pkgVersion -cne $tauriVersion) {
        throw "Version mismatch across manifests: Cargo.toml=$cargoVersion, ui/package.json=$pkgVersion, ui/src-tauri/tauri.conf.json=$tauriVersion."
    }
    $targetVersion = $tauriVersion
}

if ($targetVersion -cnotmatch $semverPattern) {
    throw "Invalid app version '$targetVersion'. Expected semver (e.g. 1.0.0)."
}

$tag = "v$targetVersion"
$tagRef = "refs/tags/$tag"
if (Invoke-ReleaseGit ls-remote --refs origin $tagRef) {
    throw "Tag $tag already exists on origin."
}

$localTag = Invoke-ReleaseGit tag --list $tag
if (-not $shouldBump -and $localTag -and ((Invoke-ReleaseGit rev-parse "$tagRef^{commit}") -cne $commit)) {
    throw "Local tag $tag points to a different commit."
}
if ($shouldBump -and $localTag) {
    throw "Local tag $tag already exists."
}

if ($shouldBump) {
    if ($PSCmdlet.ShouldProcess("origin/$tag", "Bump app version to $targetVersion, push main, and push release tag $tag")) {
        $newCargo = [regex]::Replace(
            $cargoContent,
            '(?ms)(\[workspace\.package\][^\[]*?version\s*=\s*")([^"]+)(")',
            ('${1}' + $targetVersion + '${3}'),
            1
        )
        $newPkg = [regex]::Replace($pkgContent, '("version"\s*:\s*")([^"]+)(")', ('${1}' + $targetVersion + '${3}'), 1)
        $newTauri = [regex]::Replace($tauriContent, '("version"\s*:\s*")([^"]+)(")', ('${1}' + $targetVersion + '${3}'), 1)

        Write-Utf8Text $cargoTomlPath $newCargo
        Write-Utf8Text $packageJsonPath $newPkg
        Write-Utf8Text $tauriConfPath $newTauri

        Push-Location $repositoryRoot
        try {
            cargo metadata --format-version 1 > $null
            if ($LASTEXITCODE -ne 0) {
                throw "cargo metadata failed while updating Cargo.lock."
            }
        } finally {
            Pop-Location
        }

        Invoke-ReleaseGit add Cargo.toml Cargo.lock ui/package.json ui/src-tauri/tauri.conf.json
        Invoke-ReleaseGit commit -m "Release $tag"
        $commit = Invoke-ReleaseGit rev-parse HEAD
        Invoke-ReleaseGit push origin main
        Invoke-ReleaseGit tag --annotate $tag $commit --message "Release $tag"
        Invoke-ReleaseGit push origin $tagRef
        Write-Output "Bumped version to $targetVersion and pushed $tag. Open the Release build workflow in GitHub Actions to track the installers."
    }
} elseif ($PSCmdlet.ShouldProcess("origin/$tag", "Push the release tag for $commit and start the build")) {
    if (-not $localTag) {
        Invoke-ReleaseGit tag --annotate $tag $commit --message "Release $tag"
    }
    Invoke-ReleaseGit push origin $tagRef
    Write-Output "Pushed $tag. Open the Release build workflow in GitHub Actions to track the installers."
}
