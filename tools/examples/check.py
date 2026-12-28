"""Runs every example in every language against the stand-in and compares what it prints. No token, no computer.

    python tools/examples/check.py                      everything
    python tools/examples/check.py go rust              two languages
    python tools/examples/check.py --only fleet,files   two examples
    python tools/examples/check.py --write              the Python output becomes the expected output
"""

import argparse
import base64
import difflib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from stand_in import serve

TOOLS = Path(__file__).resolve().parent
REPOSITORY, WORK = TOOLS.parent.parent, TOOLS / ".work"
ROOT = REPOSITORY / "examples"
LANGUAGES = ("python", "typescript", "go", "rust")
# Names that hold the time: the page and the check show one fixed moment.
MOMENT = re.compile(r"\b(fleet|build)-\d{9,}")


def run(argv, folder, env=None):
    done = subprocess.run(argv, cwd=folder, env={**os.environ, **(env or {})}, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"{' '.join(map(str, argv))} in {folder.name}/ failed:\n{(done.stdout + done.stderr)[-6000:]}")


def prepare(language):
    """Installs or builds one language, warnings are errors, and says how an example of it starts."""
    folder = ROOT / language
    if language == "python":
        venv = WORK / "venv"
        if not (venv / "bin" / "python").exists():
            run([sys.executable, "-m", "venv", venv], folder)
        run([venv / "bin" / "python", "-m", "pip", "-q", "--disable-pip-version-check", "install", "-r", "requirements.txt"], folder)
        return lambda example: [venv / "bin" / "python", folder / f"{example}.py"]
    if language == "typescript":
        # npm installs beside the sources, so a copy is used and the folder of the examples stays clean.
        copy = WORK / "node" / "typescript"
        shutil.copytree(folder, copy, dirs_exist_ok=True, ignore=shutil.ignore_patterns("node_modules", "package-lock.json"))
        for old in {file.name for file in copy.glob("*.ts")} - {file.name for file in folder.glob("*.ts")}:
            (copy / old).unlink()
        run(["npm", "install", "--no-audit", "--no-fund", "--silent"], copy)
        run(["npx", "tsc", "--noEmit"], copy)
        return lambda example: [copy / "node_modules" / ".bin" / "tsx", copy / f"{example}.ts"]
    if language == "go":
        shutil.rmtree(WORK / "go", ignore_errors=True)
        (WORK / "go").mkdir(parents=True)
        unformatted = subprocess.run(["gofmt", "-l", "."], cwd=folder, capture_output=True, text=True).stdout
        if unformatted:
            raise SystemExit(f"gofmt: {unformatted}")
        run(["go", "vet", "./..."], folder)
        run(["go", "build", "-o", WORK / "go", "./..."], folder)
        return lambda example: [WORK / "go" / example]
    run(["cargo", "fmt", "--check"], folder)
    run(["cargo", "clippy", "--quiet", "--locked", "--", "-D", "warnings"], folder, {"CARGO_TARGET_DIR": str(WORK / "rust")})
    run(["cargo", "build", "--quiet", "--locked"], folder, {"CARGO_TARGET_DIR": str(WORK / "rust")})
    return lambda example: [WORK / "rust" / "debug" / example]


def expected_file(example, case):
    return TOOLS / "expected" / (f"{example}.{case['name']}.txt" if "name" in case else f"{example}.txt")


def attempt(language, start, example, fixture, case, write):
    """Runs one case. Returns what is wrong with it."""
    problems = []
    server = serve(fixture, case)
    with tempfile.TemporaryDirectory() as work:
        fill = lambda text: text.replace("{data}", str(TOOLS / "data")).replace("{work}", work)
        env = {key: value for key, value in os.environ.items() if not key.startswith("CMDOP_")}
        env.update(CMDOP_URL=server.url, CMDOP_TOKEN="stand-in", PYTHONDONTWRITEBYTECODE="1", NO_PROXY="127.0.0.1")
        try:
            done = subprocess.run([*start(example), *map(fill, case.get("args", []))], env=env, cwd=work, capture_output=True, text=True, timeout=60)
        except subprocess.TimeoutExpired:
            return [f"{language} {example}: no end within 60 seconds"]
        finally:
            server.shutdown()
        said = MOMENT.sub(r"\1-1798360000", done.stdout.replace(work, "~"))
        for name, want in case.get("files", {}).items():
            file = Path(work) / name
            if not file.exists():
                problems.append(f"did not write {name}")
            elif "base64" in want and file.read_bytes() != base64.b64decode(want["base64"]):
                problems.append(f"{name} is not the picture")
            elif not all(words in file.read_text(encoding="utf-8") for words in want.get("has", [])):
                problems.append(f"{name} lacks what it must hold")
        server.server_close()
    if done.returncode != case.get("exit", 0):
        problems.append(f"exit {done.returncode}, expected {case.get('exit', 0)}")
    problems += server.wrong + server.missed()
    file = expected_file(example, case)
    if write and language == "python" and not problems:
        file.write_text(said, encoding="utf-8")
    want = file.read_text(encoding="utf-8") if file.exists() else ""
    if said != want:
        problems.append("prints something else:\n" + "".join(difflib.unified_diff(want.splitlines(True), said.splitlines(True), "expected", language)))
    if problems and done.stderr:
        problems.append("stderr: " + done.stderr[-700:])
    return [f"{language} {example} {case.get('name', '')}: {problem}" for problem in problems]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("languages", nargs="*", choices=[*LANGUAGES, []], default=[])
    parser.add_argument("--only", default="")
    parser.add_argument("--write", action="store_true")
    options = parser.parse_args()
    languages = options.languages or LANGUAGES
    ids = [entry["id"] for entry in json.loads((TOOLS / "catalog.json").read_text(encoding="utf-8"))["examples"]]
    only = [name for name in options.only.split(",") if name] or ids
    if unknown := set(only) - set(ids):
        raise SystemExit(f"no such example: {', '.join(unknown)}")
    WORK.mkdir(exist_ok=True)
    with ThreadPoolExecutor(len(languages)) as pool:
        starts = dict(zip(languages, pool.map(prepare, languages)))
    jobs = []
    for example in only:
        fixture = json.loads((TOOLS / "fixtures" / f"{example}.json").read_text(encoding="utf-8"))
        jobs += [(language, starts[language], example, fixture, case, options.write) for language in languages for case in fixture["cases"]]
    with ThreadPoolExecutor(8) as pool:
        problems = [problem for found in pool.map(lambda job: attempt(*job), jobs) for problem in found]
    print("\n".join(problems) if problems else f"examples: {len(only)} examples in {len(languages)} languages, {len(jobs)} runs, all as expected")
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
