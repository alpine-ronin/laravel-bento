# Installs bento-mcp on Windows, the kit in one binary (MCP server + `bento-mcp init`): the binary checked against its
# SHA-256, in %LOCALAPPDATA%\Programs\bento, added to the user's PATH.
#
#   irm https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.ps1 | iex                    latest release
#   $env:BENTO_VERSION = "0.2.0"; irm https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.ps1 | iex
#   $env:BENTO_VERSION = "dev-main"; irm ... | iex                                                       the main branch
#
# BENTO_INSTALL_DIR installs elsewhere. Running the script again updates bento-mcp.

$ErrorActionPreference = 'Stop'

$repository = 'alpine-ronin/laravel-bento'
$asset = 'bento-mcp-windows-x86_64.exe'
$version = if ($env:BENTO_VERSION) { $env:BENTO_VERSION } else { 'latest' }
$directory = if ($env:BENTO_INSTALL_DIR) { $env:BENTO_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\bento' }

if (-not [Environment]::Is64BitOperatingSystem) {
    throw 'No bento-mcp binary for 32-bit Windows: build it with cargo (see the README).'
}

$url = switch -Regex ($version) {
    '^latest$' { "https://github.com/$repository/releases/latest/download/$asset" }
    # Rebuilt on every push to main and published as the pre-release "edge".
    '^(dev-main|main|edge)$' { "https://github.com/$repository/releases/download/edge/$asset" }
    '^v' { "https://github.com/$repository/releases/download/$version/$asset" }
    default { "https://github.com/$repository/releases/download/v$version/$asset" }
}

$temporary = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory -Path $temporary | Out-Null
try {
    Write-Host "Downloading $url"
    $file = Join-Path $temporary $asset
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file
        Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$file.sha256"
    } catch {
        throw "No bento-mcp binary at ${url}: is $version a release of https://github.com/$repository/releases?"
    }

    $expected = ((Get-Content "$file.sha256" -Raw).Trim() -split '\s+')[0]
    $actual = (Get-FileHash -Algorithm SHA256 $file).Hash
    if ($actual -ne $expected) {
        throw "Checksum mismatch for ${asset}: expected $expected, got $actual."
    }

    New-Item -ItemType Directory -Force -Path $directory | Out-Null
    $target = Join-Path $directory 'bento-mcp.exe'
    Move-Item -Force $file $target
} finally {
    Remove-Item -Recurse -Force $temporary -ErrorAction SilentlyContinue
}

$path = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($path -split ';') -notcontains $directory) {
    [Environment]::SetEnvironmentVariable('Path', "$directory;$path", 'User')
    Write-Host "Added $directory to your PATH: open a new terminal to use bento-mcp."
}

Write-Host "Installed $(& $target --version) in $target"
Write-Host "Next, in your Laravel for Rust project: bento-mcp init"
