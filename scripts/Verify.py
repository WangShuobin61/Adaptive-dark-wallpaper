"""Fail if a release contains extra files, stale builds or local compiler paths."""
import hashlib
import os
import sys
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
common = {"LICENSE", "README.md", "README_EN.md", "THIRD-PARTY.txt"}
expected = {
    "Full": common | {"AutomaticDarkColor.exe", "AutomaticDarkColor-Worker.exe"},
    "Lite": common | {"Sync-ThemeWallpaper.exe", "Install.ps1", "Uninstall.ps1"},
}
found = set()
for line in (dist / "SHA256SUMS.txt").read_text(encoding="ascii").splitlines():
    checksum, name = line.split()
    edition = "Lite" if "-Lite-" in name else "Full"
    if edition in found or Path(name).name != name:
        raise SystemExit(f"Unexpected release {name}")
    found.add(edition)
    path = dist / name
    if hashlib.sha256(path.read_bytes()).hexdigest() != checksum:
        raise SystemExit(f"Bad checksum: {name}")
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        if len(set(names)) != len(names) or set(names) != expected[edition]:
            raise SystemExit(f"Unexpected archive entries: {names}")
        for filename in names:
            data = archive.read(filename)
            if data != (dist / edition / filename).read_bytes():
                raise SystemExit(f"Stale release file: {filename}")
            if filename.endswith(".exe"):
                offset = int.from_bytes(data[60:64], "little")
                if data[offset:offset+6] != b"PE\x00\x00\x64\x86":
                    raise SystemExit(f"Expected x64 PE: {filename}")
                if int.from_bytes(data[offset+92:offset+94], "little") != 2:
                    raise SystemExit(f"Expected GUI subsystem: {filename}")
            lowered = data.lower()
            for private in [root, Path.home()]:
                for encoding in ["utf-8", "utf-16-le"]:
                    if any(p.encode(encoding).lower() in lowered
                           for p in (os.fspath(private), private.as_posix())):
                        raise SystemExit(f"Local path in {filename}")
    print(f"{name} OK ({path.stat().st_size} bytes)")
if found != ({"Lite"} if "--lite" in sys.argv else {"Full"} if "--full" in sys.argv else set(expected)):
    raise SystemExit("Missing release")
