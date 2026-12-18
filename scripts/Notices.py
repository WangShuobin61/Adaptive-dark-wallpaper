"""Collect shipped Windows dependency notices from the locked Cargo graph."""
import json
import re
import subprocess
import sys
from pathlib import Path

edition = sys.argv[1]
assert edition in ("Full", "Lite")
crates = ["adc-gui", "adc-engine"] if edition == "Full" else ["adc-lite"]
target = "x86_64-pc-windows-msvc"
args = ["cargo", "tree", "--locked", "--target", target, "-e", "normal", "--prefix", "none"]
for name in crates:
    args.extend(["-p", name])
packages = set(re.findall(r"^([\w.-]+) v(\S+)", subprocess.check_output(args).decode(), re.M))
meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target]))
text = ["AutomaticDarkColor " + edition, "Third-party components for Windows x64", ""]
if edition == "Full":
    text.extend(["Text input adapted from GPUI 0.3.0 examples/input.rs",
                 "Zed Industries and contributors. Apache-2.0. Modified for Windows.",
                 Path("licenses/GPUI-APACHE.txt").read_text(encoding="utf-8")])
seen = {}
for pkg in sorted(meta["packages"], key=lambda p: p["id"]):
    name, version = pkg["name"], pkg["version"]
    if not pkg["source"] or (name, version) not in packages:
        continue
    label = f"{name} {version}"
    text.extend(["\n" + "="*60, label, pkg.get("license") or "See source",
                 f"https://crates.io/crates/{name}/{version}"])
    root = Path(pkg["manifest_path"]).parent
    for f in sorted(root.iterdir()):
        if not f.is_file() or not f.name.lower().startswith(("license", "copying", "notice", "copyright")):
            continue
        value = f.read_text(encoding="utf-8", errors="replace").strip()
        if value in seen:
            text.append(f"{f.name} — same text as {seen[value]}")
        else:
            text.extend([f.name, value])
            seen[value] = label + " " + f.name
Path("dist", edition, "THIRD-PARTY.txt").write_text("\n".join(text), encoding="utf-8")
