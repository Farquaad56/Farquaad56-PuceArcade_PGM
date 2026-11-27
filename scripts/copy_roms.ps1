# Copie dans roms/ les romsets MAME 0.287 utiles au projet (zips non modifiés). Les absents sont signalés.
param([string]$From = "X:\Mame_0287\roms", [string]$To = "H:\__Emulator__\PuceArcade_PGM\roms")
$sets = @("espgal", "ddp3", "ddpdojblk",                                     # P4
          "pgm", "ket", "orlegend", "drgw2", "killbld", "drgw3", "kov", "kovplus", "puzlstar", "py2k2")   # P6
New-Item -ItemType Directory -Force -Path $To | Out-Null
foreach ($s in $sets) {
  $src = Join-Path $From "$s.zip"
  if (Test-Path $src) { Copy-Item $src $To -Force; Write-Host "copié   $s.zip" } else { Write-Host "ABSENT  $s.zip" }
}
