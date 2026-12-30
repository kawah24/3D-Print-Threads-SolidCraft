#!/usr/bin/env python3
"""Package the plugin into dist/solidcraft-3d-print-threads.zip.

The zip holds one top-level folder named after the plugin id with plugin.json and
plugin.wasm at its root, plus icons, docs, tests, README, LICENSE and CHANGELOG.
"""
from __future__ import annotations

import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGIN_ID = "solidcraft-3d-print-threads"


def main() -> None:
    required = [ROOT / "plugin.json", ROOT / "plugin.wasm", ROOT / "README.md", ROOT / "LICENSE"]
    for path in required:
        if not path.is_file():
            sys.exit(f"missing {path}")
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    archive = dist / f"{PLUGIN_ID}.zip"
    stage = dist / PLUGIN_ID
    if stage.exists():
        shutil.rmtree(stage)
    stage.mkdir()

    for name in ("plugin.json", "plugin.wasm", "README.md", "LICENSE", "CHANGELOG.md"):
        shutil.copy2(ROOT / name, stage / name)
    for folder in ("icons", "docs", "tests"):
        source = ROOT / folder
        if source.is_dir():
            shutil.copytree(source, stage / folder)

    if archive.exists():
        archive.unlink()
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(stage.rglob("*")):
            if path.is_file():
                zf.write(path, arcname=f"{PLUGIN_ID}/{path.relative_to(stage).as_posix()}")
    shutil.rmtree(stage)
    print(f"Wrote {archive} ({archive.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
