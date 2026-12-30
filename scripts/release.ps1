[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'
$repositoryRoot = Split-Path -Parent $PSScriptRoot

function Invoke-ReleaseGit {
    $output = git -C $repositoryRoot @args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($args -join ' ') failed with exit code $LASTEXITCODE."
    }
    $output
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

$config = Get-Content -Raw -LiteralPath (Join-Path $repositoryRoot 'ui/src-tauri/tauri.conf.json') | ConvertFrom-Json
if ($config.version -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$') {
    throw 'Set a valid app version in ui/src-tauri/tauri.conf.json before tagging a release.'
}

$tag = "v$($config.version)"
$tagRef = "refs/tags/$tag"
if (Invoke-ReleaseGit ls-remote --refs origin $tagRef) {
    throw "Tag $tag already exists on origin."
}

$localTag = Invoke-ReleaseGit tag --list $tag
if ($localTag -and ((Invoke-ReleaseGit rev-parse "$tagRef^{commit}") -cne $commit)) {
    throw "Local tag $tag points to a different commit."
}

if ($PSCmdlet.ShouldProcess("origin/$tag", "Push the release tag for $commit and start the build")) {
    if (-not $localTag) {
        Invoke-ReleaseGit tag --annotate $tag $commit --message "Release $tag"
    }
    Invoke-ReleaseGit push origin $tagRef
    Write-Output "Pushed $tag. Open the Release build workflow in GitHub Actions to track the installers."
}
