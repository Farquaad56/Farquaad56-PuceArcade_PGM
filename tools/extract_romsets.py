#!/usr/bin/env python3
"""Génère crates/pgm-cart/src/romsets_data.rs depuis ref/mame-pgm/pgm.cpp (MAME 0.287, BSD-3) : tous les ROM_START et les lignes GAME.
Macros sans argument (#define PGM_68K_BIOS, PGM_AUDIO_BIOS, PGM_VIDEO_BIOS, DDP2_*) développées textuellement.
Régions conservées : maincpu, igs023 (tuiles), sprcol (igs023:sprcol, données A), sprmask (igs023:sprmask, données B), ics (échantillons),
sram (NVRAM par défaut), prot (ROM interne ARM, souvent NO_DUMP), user1 (ROM ARM externe), igs022 (données de protection).
ROM_LOAD16_WORD_SWAP_BIOS(n, ...) -> Op::Load avec bios: n ; les autres chargements ont bios: 0xFF (toujours chargés).
Usage : python tools/extract_romsets.py [--check]   (spec: docs/spec/04-romsets-games.md)"""
import re, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "ref/mame-pgm/pgm.cpp"
OUT = ROOT / "crates/pgm-cart/src/romsets_data.rs"
RENAME = {"igs023:sprcol": "sprcol", "igs023:sprmask": "sprmask"}
KEEP = {"maincpu", "igs023", "sprcol", "sprmask", "ics", "sram", "prot", "user1", "igs022"}
LOADS = {"ROM_LOAD": "Load::Byte", "ROM_LOAD16_BYTE": "Load::Byte16", "ROM_LOAD16_WORD_SWAP": "Load::Word16Swap",
         "ROM_LOAD16_WORD_SWAP_BIOS": "Load::Word16Swap"}

def num(s):
    return int(eval(s.strip(), {}, {}))

def macros(src):
    out = {}
    for m in re.finditer(r"^#define\s+(\w+)\s*\\\n((?:.*\\\n)*.*)$", src, flags=re.M):
        out[m.group(1)] = m.group(2).replace("\\\n", "\n")
    return out

def expand(body, defs):
    for _ in range(4):
        for k, v in defs.items():
            body = re.sub(r"^\s*" + k + r"\s*$", v, body, flags=re.M)
    return body

def parse():
    src = SRC.read_text(encoding="utf-8")
    defs = macros(src)
    sets = {}
    for m in re.finditer(r"^ROM_START\(\s*(\w+)\s*\)(.*?)^ROM_END", src, flags=re.S | re.M):
        name, body = m.group(1), re.sub(r"/\*.*?\*/", "", m.group(2), flags=re.S)
        body = expand(re.sub(r"//.*", "", body), defs)
        regions, cur, skipped = [], None, set()
        for line in body.splitlines():
            line = re.sub(r"//.*", "", line).strip()
            if not line or line.startswith("ROM_SYSTEM_BIOS"):
                continue
            r = re.match(r'ROM_REGION(?:16_LE|32_LE)?\s*\(\s*([^,]+),\s*"([\w:]+)"\s*,\s*([^)]*)\)', line)
            if r:
                rn = RENAME.get(r.group(2), r.group(2))
                if rn in KEEP:
                    fill = 0xFF if "ERASEFF" in r.group(3) else 0
                    cur = {"name": rn, "size": num(r.group(1)), "fill": fill, "ops": []}
                    regions.append(cur)
                else:
                    cur = None; skipped.add(rn)
                continue
            if cur is None:
                continue
            l = re.match(r'ROM_LOAD16_WORD_SWAP_BIOS\s*\(\s*(\d+)\s*,\s*"([^"]+)"\s*,\s*([^,]+),\s*([^,]+),\s*CRC\((\w+)\)', line)
            if l:
                cur["ops"].append(f'Op::Load {{ kind: Load::Word16Swap, file: "{l.group(2)}", offset: {hex(num(l.group(3)))}, size: {hex(num(l.group(4)))}, crc: 0x{l.group(5).upper()}, bios: {l.group(1)} }}')
                continue
            l = re.match(r'(ROM_LOAD\w*)\s*\(\s*"([^"]+)"\s*,\s*([^,]+),\s*([^,]+),\s*(?:BAD_DUMP\s*)?(CRC\((\w+)\)|NO_DUMP)', line)
            if l:
                if l.group(5) == "NO_DUMP":
                    cur["ops"].append(f'Op::NoDump {{ file: "{l.group(2)}" }}')
                else:
                    cur["ops"].append(f'Op::Load {{ kind: {LOADS[l.group(1)]}, file: "{l.group(2)}", offset: {hex(num(l.group(3)))}, size: {hex(num(l.group(4)))}, crc: 0x{l.group(6).upper()}, bios: 0xFF }}')
                continue
            l = re.match(r"ROM_CONTINUE\s*\(\s*([^,]+),\s*([^)]+)\)", line)
            if l:
                cur["ops"].append(f"Op::Continue {{ offset: {hex(num(l.group(1)))}, size: {hex(num(l.group(2)))} }}"); continue
            l = re.match(r"ROM_IGNORE\(\s*([^)]+)\)", line)
            if l:
                cur["ops"].append(f"Op::Ignore {{ size: {hex(num(l.group(1)))} }}"); continue
            sys.exit(f"{name} : ligne non reconnue : {line}")
        sets[name] = (regions, sorted(skipped))
    games = []
    for g in re.finditer(r"^GAME\(\s*[^,]+,\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*,\s*\w+\s*,\s*(\w+)\s*,\s*(ROT\d+)\s*,\s*\"([^\"]*)\"\s*,\s*\"((?:[^\"\\\\]|\\\\.)*)\"\s*,\s*([^)]*)\)", src, flags=re.M):
        games.append(g.groups())
    return sets, games

def main():
    sets, games = parse()
    out = ["// Fichier GÉNÉRÉ par tools/extract_romsets.py depuis ref/mame-pgm/pgm.cpp — NE PAS MODIFIER À LA MAIN.",
           "// license:BSD-3-Clause (données MAME, copyright-holders: David Haywood, ElSemi)",
           "//! Romsets PGM (régions maincpu, igs023, sprcol, sprmask, ics, sram, prot, user1, igs022) et table des jeux. spec: docs/spec/04", "",
           "use crate::romset::{GameInfo, Load, Op, RegionDef, RomSetDef};", ""]
    for name, (regions, skipped) in sets.items():
        regs = []
        for r in regions:
            ops = "".join(f"\n            {o}," for o in r["ops"])
            regs.append(f'        RegionDef {{ name: "{r["name"]}", size: {hex(r["size"])}, fill: {hex(r["fill"])}, ops: &[{ops}\n        ] }},')
        out.append(f"/// Régions ignorées : {', '.join(skipped) or '(aucune)'}")
        out.append(f"pub const RS_{name.upper()}: RomSetDef = RomSetDef {{ name: \"{name}\", regions: &[\n" + "\n".join(regs) + "\n] };")
    out.append("")
    out.append("/// Lignes GAME de pgm.cpp, dans l'ordre : (nom, parent, config machine, ports d'entrée, init, rotation, constructeur, titre, drapeaux).")
    out.append("pub static GAMES: &[GameInfo] = &[")
    n = 0
    for name, parent, machine, inp, init, rot, maker, title, flags in games:
        if name not in sets:
            continue
        n += 1
        title = title.replace('\\"', "'")
        out.append(f'    GameInfo {{ name: "{name}", parent: "{"" if parent == "0" else parent}", machine: "{machine}", input: "{inp}", init: "{init}", '
                   f'rotation: {rot[3:]}, maker: "{maker}", title: "{title}", not_working: {"true" if "NOT_WORKING" in flags else "false"}, romset: &RS_{name.upper()} }},')
    out.append("];")
    text = "\n".join(out) + "\n"
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text(encoding="utf-8") == text else f"{OUT.name} n'est pas à jour")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{OUT.relative_to(ROOT)} : {len(sets)} romsets, {n} lignes GAME")

if __name__ == "__main__":
    main()
