"""Collect license notices for the locked Windows dependency graph (Python 3.11+)."""
import json
import subprocess
from pathlib import Path
from collections import defaultdict

metadata = json.loads(subprocess.check_output([
    "cargo","metadata","--format-version","1","--locked","--offline",
    "--filter-platform","x86_64-pc-windows-msvc"]))
texts = defaultdict(list)
listing=[]
for dep in sorted(metadata["packages"],key=lambda p:p["id"]):
    if dep["source"] is None:
        continue
    name=dep["name"]+" "+dep["version"]
    listing.append(f'{name}    {dep["license"] or "See crate license"}    https://crates.io/crates/{dep["name"]}/{dep["version"]}')
    folder=Path(dep["manifest_path"]).parent
    files=[p for p in folder.iterdir() if p.name.upper().startswith(("LICENSE","LICENCE","COPYING","NOTICE","COPYRIGHT"))]
    if dep["license_file"]:
        files.append(folder/dep["license_file"])
    for file in sorted(set(files)):
        if file.is_file():
            text=file.read_text(encoding="utf8",errors="replace").strip()
            if text:
                texts[text].append(name)
intro="SiliconView 0.2.0 | Rust dependencies, Windows x64\nProject and upstream notices are in LICENSE and README.md.\n\n"
Path("THIRD-PARTY.txt").write_text(intro+"\n".join(listing)+"\n\n"+"\n\n".join("=== "+", ".join(names)+" ===\n"+t for t,names in texts.items()),encoding='utf8')
print(len(listing),"packages;",len(texts),"distinct notices")
