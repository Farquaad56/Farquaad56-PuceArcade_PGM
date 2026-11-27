$ErrorActionPreference = "Stop"
function Step($cmd) { Invoke-Expression $cmd; if ($LASTEXITCODE -ne 0) { Write-Host "GATE FAIL : $cmd"; exit 1 } }
Step "cargo fmt --all --check"
Step "cargo clippy --workspace --all-targets -- -D warnings"
Step "cargo test --workspace"
# Fichiers générés : doivent correspondre exactement à leur générateur (jamais édités à la main)
if (Test-Path crates/pgm-cart/src/romsets_data.rs) { Step "python tools/extract_romsets.py --check" }
if (Test-Path crates/pgm-cart/src/crypt_tables.rs) { Step "python tools/gen_crypt_tables.py --check" }
if (Test-Path tools/check_metrics.ps1) { Step "powershell -NoProfile -File tools/check_metrics.ps1" }
Write-Host "GATE OK"
