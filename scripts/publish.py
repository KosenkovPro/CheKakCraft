"""Publish the seven packages built by the tag workflow."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def main():
    tag = sys.argv[1]
    if tag != 'v' + json.loads(Path("tauri.conf.json").read_text())["version"]:
        raise ValueError("Tag does not match the desktop version")
    files = sorted(p for p in Path("dist").rglob("*") if p.is_file())
    names = [p.name for p in files]
    print(names, flush=True)
    suffixes = ["-setup.exe", ".msi", ".deb", ".AppImage", ".pkg.tar.zst", "x64.dmg", "aarch64.dmg"]
    selected = []
    for suffix in suffixes:
        candidates = [p for p in files if p.name.endswith(suffix)
                      and p.name.lower().startswith(("chekakcraft_" + tag[1:] + "_", "chekakcraft-" + tag[1:] + "-"))
                      and p.stat().st_size > 0]
        if len(candidates) != 1:
            print(f"::error::Expected one {suffix} in {names}", flush=True)
            raise ValueError(suffix)
        selected.append(candidates[0])
    manifest = Path("dist/SHA256SUMS")
    with manifest.open("w") as out:
        for path in selected:
            with path.open("rb") as source:
                out.write(hashlib.file_digest(source, "sha256").hexdigest() + "  " + path.name + "\n")
    result = subprocess.run(["gh", "release", "create", tag, "--verify-tag", "--title",
                             "🌍 CheKakCraft " + tag + " · 15 языков и быстрый каталог", "--latest", "--notes-file", "docs/release.md",
                             str(manifest), *map(str, selected)], capture_output=True, text=True)
    if result.returncode:
        print("::error::" + result.stderr.replace("\n", " ")[:450], flush=True)
        result.check_returncode()


if __name__ == "__main__":
    main()
