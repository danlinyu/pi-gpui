# Builds the Windows release in target/release:
#   pi-gpui.app\
#     bin\pi-gpui.exe
#     share\pi-gpui\            plugins and licenses
#   pi-gpui-<version>-<arch>-windows.zip
# The updater replaces the whole pi-gpui.app folder, as on Linux.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$version = [regex]::Match(
    (Get-Content Cargo.toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$hostLine = (& rustc -vV | Select-String '^host:').ToString()
$arch = ($hostLine -replace '^host: ', '') -replace '-.*$', ''
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$release = Join-Path $target 'release'
$app = Join-Path $release 'pi-gpui.app'

if (Test-Path $app) { Remove-Item $app -Recurse -Force }
New-Item -ItemType Directory -Force -Path `
    (Join-Path $app 'bin'), (Join-Path $app 'share\pi-gpui') | Out-Null
Copy-Item (Join-Path $release 'pi-gpui.exe') (Join-Path $app 'bin\pi-gpui.exe')
if (Test-Path plugins) {
    Copy-Item plugins (Join-Path $app 'share\pi-gpui\plugins') -Recurse
}
& bash script/copy-host-programs.sh (Join-Path $app 'share\pi-gpui\host').Replace('\', '/')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item LICENSE (Join-Path $app 'share\pi-gpui\LICENSE')
# The bundled JetBrains Mono font is distributed under this license.
Copy-Item assets\fonts\OFL.txt (Join-Path $app 'share\pi-gpui\JetBrainsMono-OFL.txt')

# Writes the Rust crates' licenses and appends the syntax definitions' ones.
& bash script/third-party-licenses.sh `
    (Join-Path $app 'bin\pi-gpui.exe') `
    (Join-Path $app 'share\pi-gpui\THIRD_PARTY_LICENSES.txt')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# "windows" comes last: a name ending in -<arch>.zip is what the Mac app's
# updater looks for, and an Intel Mac must not be handed this zip.
$asset = Join-Path $release "pi-gpui-$version-$arch-windows.zip"
if (Test-Path $asset) { Remove-Item $asset -Force }
Compress-Archive -Path $app -DestinationPath $asset
Write-Output $asset
