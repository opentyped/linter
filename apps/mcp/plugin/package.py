"""Assemble the plugin and its release marketplace without staging a source tree."""

import json
import sys
from pathlib import Path
from zipfile import ZipFile, ZipInfo

PLUGIN = Path(__file__).resolve().parent


def render(name, tag):
    skill = json.loads((PLUGIN / "skills" / f"{name}.json").read_text())
    if skill["name"] != name:
        raise ValueError(f"Wrong skill name in {name}.json")
    description = json.dumps(skill["description"], ensure_ascii=False)
    blocks = [f"---\nname: {name}\ndescription: {description}\n---"]
    for section in skill["sections"]:
        if "title" in section:
            blocks.append("## " + section["title"])
        for item in section["instructions"]:
            if isinstance(item, str):
                blocks.append(item)
            elif "steps" in item:
                blocks.append("\n".join(f"{i}. {step}" for i, step in enumerate(item["steps"], 1)))
            else:
                blocks.append("\n".join("- " + note.replace("{tag}", tag) for note in item["notes"]))
    return "\n\n".join(blocks) + "\n"


def write(archive, name, content, mode=0o644):
    info = ZipInfo(name)  # Fixed 1980 timestamp, stored without compression.
    info.create_system = 3  # Unix
    info.external_attr = (0o100000 | mode) << 16
    archive.writestr(info, content)


def package(tag, dist):
    plugin = json.loads((PLUGIN / "plugin.json").read_text())
    if tag != "v" + plugin["version"]:
        raise ValueError(f"Plugin version does not match {tag}")
    dist.mkdir(parents=True, exist_ok=True)
    path = dist / "stopslop-plugin.zip"
    with ZipFile(path, "w") as archive:
        for name in ("plugin.json", "mcp.json", "hooks/hooks.json", "hooks/spec.sh"):
            write(archive, name, (PLUGIN / name).read_bytes())
        for name in ("bin/stopslop", "bin/mcp", "hooks/check.sh", "hooks/start.sh", "install.sh"):
            write(archive, name, (PLUGIN / name).read_bytes(), 0o755)
        for name in ("architecture", "critic"):
            write(archive, f"skills/{name}/SKILL.md", render(name, tag))

if __name__ == "__main__":
    package(sys.argv[1], Path(sys.argv[2]))
