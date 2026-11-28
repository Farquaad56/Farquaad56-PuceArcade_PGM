#!/usr/bin/env python3
"""Génère crates/pgm-cart/src/crypt_tables.rs depuis ref/mame-pgm/pgmcrypt.cpp (MAME 0.287, BSD-3) :
toutes les tables `static const (unsigned char|uint8_t) <nom>[_tab][256]` -> `pub const <NOM>_TAB: [u8; 256]` (pstar n'a pas de suffixe _tab).
Usage : python tools/gen_crypt_tables.py [--check]   (spec: docs/spec/04-romsets-games.md §Déchiffrement)"""
import re, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "ref/mame-pgm/pgmcrypt.cpp"
OUT = ROOT / "crates/pgm-cart/src/crypt_tables.rs"

def main():
    src = SRC.read_text(encoding="utf-8")
    out = ["// Fichier GÉNÉRÉ par tools/gen_crypt_tables.py depuis ref/mame-pgm/pgmcrypt.cpp — NE PAS MODIFIER À LA MAIN.",
           "// license:BSD-3-Clause (données MAME, copyright-holders: David Haywood, ElSemi)",
           "//! Tables XOR (octet haut) des chiffrements IGS027A. spec: docs/spec/04 §Déchiffrement", ""]
    n = 0
    for m in re.finditer(r"static const (?:unsigned char|uint8_t)\s+(\w+?)(?:_tab)?\[256\]\s*=\s*\{(.*?)\};", src, flags=re.S):
        body = re.sub(r"//.*", "", m.group(2))
        vals = [int(v, 16) for v in re.findall(r"0x[0-9a-fA-F]+", body)]
        if len(vals) != 256:
            sys.exit(f"{m.group(1)} : {len(vals)} valeurs")
        rows = ["    " + ", ".join(f"0x{v:02X}" for v in vals[i:i + 16]) + "," for i in range(0, 256, 16)]
        out.append(f"pub const {m.group(1).upper()}_TAB: [u8; 256] = [\n" + "\n".join(rows) + "\n];")
        n += 1
    text = "\n".join(out) + "\n"
    if "--check" in sys.argv:
        sys.exit(0 if OUT.exists() and OUT.read_text(encoding="utf-8") == text else f"{OUT.name} n'est pas à jour")
    OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{OUT.relative_to(ROOT)} : {n} tables")

if __name__ == "__main__":
    main()
