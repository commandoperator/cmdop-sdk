"""Writes examples/README.md and the upper part of every docs/scenarios/<id>.md from the catalog, the fixtures and the expected output,
and gives every language its copy of data/.

What follows "## How it works" on a page is written by hand and stays.
    python tools/examples/pages.py            writes
    python tools/examples/pages.py --check    says which file is stale
"""

import json
import shlex
import sys
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
REPOSITORY = TOOLS.parent.parent
ROOT = REPOSITORY / "examples"
LANGUAGES = {"typescript": "TypeScript", "python": "Python", "go": "Go", "rust": "Rust"}
START = {"typescript": "npx tsx {id}.ts", "python": "python {id}.py", "go": "go run ./{id}", "rust": "cargo run --bin {id}"}
ACCESS = {
    "read": "look: files, processes, system facts, and questions to the person there",
    "write": "create files",
    "exec": "run commands",
    "network": "reach the network from that computer",
    "screen": "see the screen",
    "agent": "prompt the AI agents installed there",
    "destructive": "remove things",
}
# Other cases of the check that a reader wants to see.
ALSO = {
    "long-command": [("follow", "Later, from anywhere")],
    "cleanup": [("agreed", "With `--apply`, when the person agrees")],
    "check-everywhere": [("one-fails", "When one of them fails")],
    "agents": [("asked", "Ask one of them")],
    "capability": [("run", "Run one")],
}
HAND = "## How it works"


def near(path):
    """The catalog counts from the top of the repository, a link in `examples/README.md` from there."""
    return path.removeprefix("examples/")


def command(language, example, args):
    fill = lambda text: text.replace("{data}", "data").replace("{work}", ".")
    words = " ".join(shlex.quote(fill(arg)) for arg in args)
    start = START[language].format(id=example)
    if not words:
        return start
    return f"{start} {'-- ' if language == 'rust' else ''}{words}"


def shown(example, case):
    name = f"{example}.{case['name']}.txt" if "name" in case else f"{example}.txt"
    return "```text\n" + (TOOLS / "expected" / name).read_text(encoding="utf-8") + "```\n"


def upper(entry):
    example = entry["id"]
    cases = json.loads((TOOLS / "fixtures" / f"{example}.json").read_text(encoding="utf-8"))["cases"]
    out = f"# {entry['title']}\n\n{entry['summary']}\n\n"
    out += " · ".join(f"[{title}](../../{entry[language]})" for language, title in LANGUAGES.items()) + "\n\n"
    out += "## Run it\n\n[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:\n\n```sh\n"
    out += "\n".join(command(language, example, cases[0].get("args", [])) for language in LANGUAGES) + "\n```\n\n"
    out += "## What you see\n\n" + shown(example, cases[0])
    for name, title in ALSO.get(example, []):
        case = next(case for case in cases if case.get("name") == name)
        out += f"\n{title}, here in Python:\n\n```sh\n{command('python', example, case['args'])}\n```\n\n" + shown(example, case)
    out += "\n## Access\n\n"
    if entry["effects"] == ["function"]:
        out += "The token needs that one function, and nothing else: no commands, no files.\n"
    else:
        out += "".join(f"- `{effect}`: {ACCESS[effect]}\n" for effect in entry["effects"])
        out += "".join(f"- `{effect}`, only when you ask for it: {ACCESS[effect]}\n" for effect in entry["optionalEffects"])
    return out + "\n"


def page(entry):
    file = REPOSITORY / entry["page"]
    text = file.read_text(encoding="utf-8") if file.exists() else HAND + "\n"
    return upper(entry) + text[text.index(HAND):]


def access(entry):
    if entry["effects"] == ["function"]:
        return "one approved function"
    return ", ".join([f"`{effect}`" for effect in entry["effects"]] + [f"(`{effect}`)" for effect in entry["optionalEffects"]])


def readme(catalog):
    text = (TOOLS / "readme.template").read_text(encoding="utf-8")
    table = ""
    for level in catalog["levels"]:
        table += f"### {level['title']}\n\n| Example | What it does | Access | |\n|---|---|---|---|\n"
        for entry in catalog["examples"]:
            if entry["level"] == level["id"]:
                links = " · ".join(f"[{title}]({near(entry[language])})" for language, title in LANGUAGES.items())
                table += f"| [{entry['title']}](../{entry['page']}) | {entry['summary']} | {access(entry)} | {links} |\n"
        table += "\n"
    versions = ", ".join(f"{LANGUAGES[language]} {sdk['version']}" + (" (beta)" if sdk["stage"] == "beta" else "") for language, sdk in catalog["sdk"].items())
    return text.replace("{{examples}}\n", table).replace("{{versions}}", versions)


def main():
    catalog = json.loads((TOOLS / "catalog.json").read_text(encoding="utf-8"))
    data = {ROOT / language / "data" / file.name: file.read_text(encoding="utf-8") for language in LANGUAGES for file in sorted((TOOLS / "data").iterdir()) if file.is_file()}
    files = data | {ROOT / "README.md": readme(catalog)} | {REPOSITORY / entry["page"]: page(entry) for entry in catalog["examples"]}
    stale = [file for file, text in files.items() if not file.exists() or file.read_text(encoding="utf-8") != text]
    if "--check" in sys.argv:
        print("\n".join(f"stale: {file.relative_to(REPOSITORY)}" for file in stale) or "pages: current")
        return 1 if stale else 0
    for file in stale:
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(files[file], encoding="utf-8")
    print(f"pages: {len(stale)} written")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
