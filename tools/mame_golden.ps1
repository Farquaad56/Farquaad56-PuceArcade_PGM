# Génère les captures de référence (golden frames) avec MAME 0.287.
# Exemple : powershell tools/mame_golden.ps1 -Game espgal -Frames 120,600,1500,3000 -Out tests-data/golden/espgal
param(
  [Parameter(Mandatory=$true)][string]$Game,
  [Parameter(Mandatory=$true)][int[]]$Frames,
  [Parameter(Mandatory=$true)][string]$Out,
  [string]$Mame = "X:\Mame_0287\mame.exe",
  [string]$RomPath = "",          # dossier des ROMs ; par défaut : celui de pgm.toml (paths.roms_dir)
  [switch]$Show                   # retire -video none si les captures sortent vides
)
$ErrorActionPreference = "Stop"
if (-not (Test-Path $Mame)) { throw "MAME introuvable : $Mame" }
if ($RomPath -eq "" -and (Test-Path "pgm.toml")) {
  $m = Select-String -Path "pgm.toml" -Pattern '^\s*roms_dir\s*=\s*"(.*)"' | Select-Object -First 1
  if ($m) { $RomPath = $m.Matches[0].Groups[1].Value }
}
if ($RomPath -eq "") { throw "Indiquer -RomPath ou renseigner paths.roms_dir dans pgm.toml" }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$outAbs = (Resolve-Path $Out).Path
$env:CPS_PREFIX = "f"
$lua = (Resolve-Path "tools/mame_snap.lua").Path
# Démarrage à froid reproductible : configuration et NVRAM MAME vierges (la NVRAM par défaut du romset est alors utilisée), hors du dossier
# de l'utilisateur. Une exécution MAME par capture (une capture en cours de route perturbe l'émulation de MAME).
$ErrorActionPreference = "Continue"
foreach ($frame in $Frames) {
  $fresh = Join-Path ([System.IO.Path]::GetTempPath()) ("mame_fresh_" + $Game)
  if (Test-Path $fresh) { Remove-Item -Recurse -Force $fresh }
  New-Item -ItemType Directory -Force -Path (Join-Path $fresh "nvram"), (Join-Path $fresh "cfg") | Out-Null
  $env:CPS_FRAMES = "$frame"
  $args = @($Game, "-rompath", $RomPath, "-sound", "none", "-nothrottle", "-skip_gameinfo",
            "-nvram_directory", (Join-Path $fresh "nvram"), "-cfg_directory", (Join-Path $fresh "cfg"),
            "-snapshot_directory", $outAbs, "-snapname", "%i", "-autoboot_script", $lua)
  if (-not $Show) { $args += @("-video", "none") }
  & $Mame @args 2>&1 | Out-Null
}
$ErrorActionPreference = "Stop"
# MAME range les captures dans <snapshot_directory>/<jeu>/ : les remonter.
Get-ChildItem -Path (Join-Path $outAbs $Game) -Filter "*.png" -ErrorAction SilentlyContinue |
  ForEach-Object { Move-Item -Force $_.FullName (Join-Path $outAbs $_.Name) }
Get-ChildItem $outAbs -Filter "f*.png" | Select-Object Name, Length
