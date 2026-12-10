# Session-only build environment for FolderHue (DEV_SETUP.md, AGENTS.md).
#
# Dot-source from a terminal already opened in the workspace root:
#
#     . .\scripts\dev-env.ps1
#
# It changes variables for the current PowerShell session only. It installs
# nothing, uses no network, and does not read or print the environment.

$root = (Get-Location).Path
if (-not (Test-Path -LiteralPath (Join-Path $root 'AGENTS.md'))) {
    throw 'Run this from the FolderHue workspace root (AGENTS.md not found here).'
}

$rootItem = Get-Item -LiteralPath $root
if ($rootItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
    throw 'The workspace root is a link or junction. Open the real folder instead.'
}

$localDirectories = @(
    '.local',
    '.local\cargo',
    '.local\npm-cache',
    '.local\tmp',
    '.local\tools',
    '.local\webview2'
)
foreach ($relativePath in $localDirectories) {
    New-Item -ItemType Directory -Force -Path (Join-Path $root $relativePath) | Out-Null
}

# Rust: registry, git checkouts and build output stay in the workspace.
$env:CARGO_HOME = Join-Path $root '.local\cargo'
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:CARGO_BUILD_JOBS = '2'

# npm: workspace cache and a workspace-local user config, so no personal
# npm configuration or token is read. No update checks or funding/audit calls.
$env:npm_config_cache = Join-Path $root '.local\npm-cache'
$env:npm_config_userconfig = Join-Path $root '.local\npmrc'
$env:npm_config_update_notifier = 'false'
$env:npm_config_fund = 'false'
$env:npm_config_audit = 'false'

# Temporary files.
$env:TEMP = Join-Path $root '.local\tmp'
$env:TMP = $env:TEMP

# WebView2 profile data for development runs and measurements stays in the
# workspace instead of the user profile.
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $root '.local\webview2'

# FolderHue's own data (undo journal) for development runs.
$env:FOLDERHUE_DATA_DIR = Join-Path $root '.local\appdata'
