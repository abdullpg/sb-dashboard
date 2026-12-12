# Build from source and create a vault. Usage: .\setup.ps1 <folder> [--lang en|id] [--autostart]
$ErrorActionPreference = "Stop"
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Install Rust first: https://rustup.rs" }
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot "target"
cargo build --release --manifest-path (Join-Path $PSScriptRoot "Cargo.toml")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& (Join-Path $PSScriptRoot "target\release\sb-dashboard.exe") init @args
exit $LASTEXITCODE
