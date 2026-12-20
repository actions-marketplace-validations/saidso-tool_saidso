# saidso installer for Windows (PowerShell 5.1 or later).
#
# Downloads a saidso release, checks its SHA-256, and runs `saidso install`. Arguments given to this script
# (or $env:SAIDSO_INSTALL_ARGS when piped into iex) are passed on to `saidso install`, for example:
#
#   irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
#   # system install, from an administrator PowerShell:
#   $env:SAIDSO_INSTALL_ARGS = "--system"; irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
#   # Claude Code plus every other agent found (Codex, Copilot, Cursor):
#   $env:SAIDSO_INSTALL_ARGS = "--agent all"; irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
#
# Environment:
#   SAIDSO_REPO          GitHub "owner/name" to download from (default: saidso-tool/saidso; release copies name their own)
#   SAIDSO_VERSION       release tag to install (default: latest)
#   SAIDSO_ARCHIVE       install from this local .zip instead of downloading
#   SAIDSO_SHA256        expected SHA-256 of SAIDSO_ARCHIVE (strongly recommended with a local archive)
#   SAIDSO_INSTALL_ARGS  extra arguments for `saidso install`, separated by spaces

$ErrorActionPreference = 'Stop'
# The progress bar makes Invoke-WebRequest very slow on Windows PowerShell 5.1.
$ProgressPreference = 'SilentlyContinue'

# Throw rather than `exit`: when this script is piped into `iex`, `exit` would close the user's PowerShell window.
function Stop-Install([string]$Message) {
    throw "saidso installer: $Message"
}

$repo = if ($env:SAIDSO_REPO) { $env:SAIDSO_REPO } else { '__SAIDSO_REPO__' }
if ($repo.StartsWith('__')) { $repo = 'saidso-tool/saidso' }
$version = if ($env:SAIDSO_VERSION) { $env:SAIDSO_VERSION } else { 'latest' }
$archive = $env:SAIDSO_ARCHIVE
$expected = $env:SAIDSO_SHA256
$installArgs = @($args)
if ($env:SAIDSO_INSTALL_ARGS) {
    $installArgs += $env:SAIDSO_INSTALL_ARGS -split '\s+' | Where-Object { $_ }
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("saidso-install-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    if (-not $archive) {
        # 32-bit PowerShell on 64-bit Windows reports x86 here and AMD64 in PROCESSOR_ARCHITEW6432.
        $arch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
        if ($arch -ne 'AMD64') {
            Stop-Install "no prebuilt binary for $arch; build from source: cargo build --release -p saidso"
        }
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $api = if ($version -eq 'latest') {
            "https://api.github.com/repos/$repo/releases/latest"
        } else {
            "https://api.github.com/repos/$repo/releases/tags/$version"
        }
        $release = Invoke-RestMethod -UseBasicParsing -Uri $api
        $asset = $release.assets | Where-Object { $_.name -like '*-windows-x86_64.zip' } | Select-Object -First 1
        if (-not $asset) { Stop-Install "no windows-x86_64 archive found in release $version of $repo" }
        Write-Host "Downloading $($asset.browser_download_url)"
        $archive = Join-Path $tmp 'saidso.zip'
        Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $archive
        $sumFile = Join-Path $tmp 'saidso.sha256'
        Invoke-WebRequest -UseBasicParsing -Uri ($asset.browser_download_url + '.sha256') -OutFile $sumFile
        $expected = ((Get-Content -Raw $sumFile).Trim() -split '\s+')[0]
        # A downloaded release must always be verified: never fall through to the unverified local-archive path.
        if ($expected -notmatch '^[0-9a-fA-F]{64}$') { Stop-Install "the checksum file for $($asset.browser_download_url) is empty or malformed" }
    }

    if (-not (Test-Path -LiteralPath $archive)) { Stop-Install "archive not found: $archive" }
    if ($expected) {
        $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash.ToLowerInvariant()
        if ($actual -ne $expected.Trim().ToLowerInvariant()) {
            Stop-Install "checksum mismatch for $archive (expected $expected, got $actual)"
        }
        Write-Host "Checksum OK ($actual)"
    } else {
        Write-Warning 'saidso installer: no checksum given for the local archive; not verified'
    }

    $extract = Join-Path $tmp 'x'
    Expand-Archive -LiteralPath $archive -DestinationPath $extract -Force
    $bin = Join-Path $extract 'saidso.exe'
    if (-not (Test-Path -LiteralPath $bin)) { Stop-Install 'the archive has no saidso.exe' }
    & $bin install @installArgs
    if ($LASTEXITCODE -ne 0) { Stop-Install "saidso install exited with code $LASTEXITCODE" }
    Write-Host ''
    # Check the result; a problem here is reported but doesn't undo the install.
    & $bin doctor @installArgs
    if ($LASTEXITCODE -ne 0) { Write-Warning 'saidso installer: `saidso doctor` found a problem; see above' }
} finally {
    Remove-Item -Recurse -Force -LiteralPath $tmp -ErrorAction SilentlyContinue
}
