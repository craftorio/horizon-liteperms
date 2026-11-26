#!/usr/bin/env python3
"""Writes a mod's Cargo.lock from the game's: Cargo resolves the mod's crates starting from the game's pins and
keeps each of them where it can, so a native build does not move the game's versions.
align-lock.py <mod folder> <game Cargo.lock>"""
import re, shutil, subprocess, sys, tempfile
from pathlib import Path

mod, game_lock = Path(sys.argv[1]), Path(sys.argv[2])
work = Path(tempfile.mkdtemp())
manifest = (mod / "Cargo.toml").read_text()
# the inert copy: the SDK's API is not a registry crate
manifest = re.sub(r'^horizon-mod-api = .*\n', '', manifest, flags=re.M)
(work / "Cargo.toml").write_text(manifest + "\n[workspace]\n")
(work / "src").mkdir()
(work / "src/lib.rs").write_text("")
shutil.copy(game_lock, work / "Cargo.lock")
# resolving keeps the locked versions that still fit and drops the game's crates the mod does not use
subprocess.run(["cargo", "metadata", "--format-version", "1", "--quiet"], cwd=work, check=True, stdout=subprocess.DEVNULL)
shutil.copy(work / "Cargo.lock", mod / "Cargo.lock")
print("the mod's lock starts from the game's pins")
