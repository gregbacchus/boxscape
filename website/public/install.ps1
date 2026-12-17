# Install the boxscape CLI from GitHub Releases (Windows).
#   irm https://gregbacchus.github.io/boxscape/install.ps1 | iex
# Environment:
#   BOXSCAPE_VERSION      release tag to install (default: latest), e.g. v0.1.0
#   BOXSCAPE_INSTALL_DIR  target directory (default: $env:LOCALAPPDATA\boxscape\bin)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo = 'gregbacchus/boxscape'
$dir = if ($env:BOXSCAPE_INSTALL_DIR) { $env:BOXSCAPE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'boxscape\bin' }

if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw "unsupported architecture $env:PROCESSOR_ARCHITECTURE" }
$asset = 'boxscape-x86_64-pc-windows-msvc.zip'
$base = if ($env:BOXSCAPE_VERSION) { "https://github.com/$repo/releases/download/$($env:BOXSCAPE_VERSION)" } else { "https://github.com/$repo/releases/latest/download" }

$tmp = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
  Write-Host "Downloading $asset"
  Invoke-WebRequest "$base/$asset" -OutFile (Join-Path $tmp $asset)
  Invoke-WebRequest "$base/$asset.sha256" -OutFile (Join-Path $tmp "$asset.sha256")
  $expected = ((Get-Content (Join-Path $tmp "$asset.sha256") -Raw).Trim() -split '\s+')[0]
  $actual = (Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash
  if ($expected -ne $actual) { throw "checksum mismatch for $asset" }

  Expand-Archive (Join-Path $tmp $asset) -DestinationPath $tmp -Force
  New-Item -ItemType Directory -Path $dir -Force | Out-Null
  Copy-Item (Join-Path $tmp 'boxscape.exe') (Join-Path $dir 'boxscape.exe') -Force
} finally {
  Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $dir) {
  [Environment]::SetEnvironmentVariable('Path', "$userPath;$dir", 'User')
  Write-Host "Added $dir to your user PATH; restart the terminal to use it."
}
Write-Host "Installed boxscape to $dir\boxscape.exe"
