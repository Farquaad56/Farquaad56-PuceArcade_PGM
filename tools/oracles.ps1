# Régénère l'oracle ICS2115 (déjà versionné dans tests-data/). Requiert g++ (MSYS2/MinGW) ou WSL.
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path tests-data/ics2115, target/oracles | Out-Null
g++ -O2 -std=c++17 -Itools/ics2115_shim -Iref/mame-sound tools/ics2115_golden.cpp ref/mame-sound/ics2115.cpp -o target/oracles/ics2115_golden.exe
if ($LASTEXITCODE -ne 0) { throw "compilation ics2115_golden" }
& target/oracles/ics2115_golden.exe
Write-Host "Oracle régénéré : vérifier git diff tests-data/ (doit être vide)"
