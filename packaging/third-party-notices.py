"""Junta las licencias de los crates que quedan adentro del programa. Lo llama build-deb.sh.

    python3 packaging/third-party-notices.py > THIRD-PARTY-NOTICES

Casi todas piden que su texto acompañe al programa. Los textos iguales se escriben una sola vez.
"""

import json
import pathlib
import subprocess
import sys

NAMES = ("licen", "unlicen", "copying", "copyright", "notice")

HEADER = """\
CPU-W contains the Rust crates listed here, each under its own free license, and the Rust standard library, by
The Rust Project Developers, under the MIT or Apache 2.0 license.

Some crates name their license but do not ship its text. The text of the MIT license is in the file
"copyright", next to this one, where it is called Expat. The other ones are in /usr/share/common-licenses.
"""


def linked_crates():
    """Los crates de terceros que usa cpu-w, sin los de los build.rs ni los de los tests."""
    command = ["cargo", "metadata", "--format-version=1", "--locked", "--filter-platform", "x86_64-unknown-linux-gnu"]
    metadata = json.loads(subprocess.run(command, stdout=subprocess.PIPE, check=True).stdout)
    crates = {crate["id"]: crate for crate in metadata["packages"]}
    uses = {node["id"]: node["deps"] for node in metadata["resolve"]["nodes"]}

    pending = [id for id, crate in crates.items() if crate["name"] == "cpu-w"]
    found = set()
    while pending:
        id = pending.pop()
        if id not in found:
            found.add(id)
            pending += [dep["pkg"] for dep in uses[id] if any(kind["kind"] is None for kind in dep["dep_kinds"])]
    # Los del proyecto no tienen `source`: están en esta misma carpeta.
    return sorted((crates[id] for id in found if crates[id]["source"]), key=lambda crate: (crate["name"], crate["id"]))


def license_texts(crate):
    """Los textos que trae el crate. En un repositorio con varios crates suelen estar en una carpeta de más arriba."""
    folder = pathlib.Path(crate["manifest_path"]).parent
    files = [file for file in folder.rglob("*") if file.name.lower().startswith(NAMES) and file.is_file()]
    while not files and crate["source"].startswith("git+") and not (folder / ".git").exists():
        folder = folder.parent
        files = [file for file in folder.iterdir() if file.name.lower().startswith(NAMES) and file.is_file()]
    return [file.read_text(errors="replace").strip() for file in sorted(files)]


users = {}
print(HEADER)
for crate in linked_crates():
    title = f"{crate['name']} {crate['version']}"
    texts = license_texts(crate)
    if not texts and not crate["license"]:
        sys.exit(f"{title} no dice qué licencia tiene")
    authors = ", ".join(author.split(" <")[0] for author in crate["authors"])
    print(f"- {title}: {crate['license'] or 'see its text below'}. {authors}")
    for text in texts:
        users.setdefault(text, []).append(title)

for text, titles in users.items():
    print("\n" + "=" * 100)
    print(", ".join(dict.fromkeys(titles)))
    print("=" * 100 + "\n")
    print(text)
