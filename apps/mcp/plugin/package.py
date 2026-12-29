"""Package the optional agent plugin from the same guide as the MCP server."""

import json
import sys
from pathlib import Path
from zipfile import ZipFile

root = Path(__file__).resolve().parent
tag, destination = sys.argv[1:]
plugin = json.loads((root / "plugin.json").read_text())
if tag != "v" + plugin["version"]:
    raise SystemExit(f"Plugin version does not match {tag}")

description = json.dumps(plugin["description"])
guide = f"---\nname: guide\ndescription: {description}\n---\n\n"
guide += (root.parent / "src/guide.txt").read_text()

dist = Path(destination)
dist.mkdir(parents=True, exist_ok=True)
with ZipFile(dist / "stopslop-plugin.zip", "w") as archive:
    for name in ("plugin.json", "mcp.json"):
        archive.write(root / name, name)
    archive.writestr("skills/guide/SKILL.md", guide)
