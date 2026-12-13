"""Collect local Cargo registry license files from cargo metadata JSON."""
import json
import pathlib
import shutil
import sys

metadata = json.loads(pathlib.Path(sys.argv[1]).read_text())
destination = pathlib.Path(sys.argv[2])
destination.mkdir(parents=True, exist_ok=True)
inventory = []
for package in metadata["packages"]:
    if not package.get("source"):
        continue
    root = pathlib.Path(package["manifest_path"]).parent
    target = destination / f'{package["name"]}-{package["version"]}'
    notices = [p for p in root.iterdir() if p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "COPYRIGHT"))]
    if notices:
        target.mkdir(exist_ok=True)
        for notice in notices:
            if notice.is_dir():
                shutil.copytree(notice, target / notice.name, dirs_exist_ok=True)
            else:
                shutil.copy2(notice, target / notice.name)
    inventory.append(f'{package["name"]} {package["version"]} | {package.get("license") or "see license_file"} | notices={len(notices)}')
(destination / "INVENTORY.txt").write_text("\n".join(inventory) + "\n")
print(f"Collected {len(inventory)} package license records")
