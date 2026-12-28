"""The list of examples is whole: every example in every language, with its page and its output. Standard library only."""

import json
import re
import subprocess
import sys
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
REPOSITORY = TOOLS.parent.parent
ROOT = REPOSITORY / "examples"
CATALOG = json.loads((TOOLS / "catalog.json").read_text(encoding="utf-8"))
LANGUAGES = {"typescript": "examples/typescript/{}.ts", "python": "examples/python/{}.py", "go": "examples/go/{}/main.go", "rust": "examples/rust/{}.rs"}
EFFECTS = {"read", "write", "exec", "network", "screen", "control", "agent", "destructive", "function"}
KEYS = {"id", "title", "level", "summary", *LANGUAGES, "page", "expected", "effects", "optionalEffects", "docsRoute", "replaces"}


class Catalog(unittest.TestCase):
    def test_shape(self):
        self.assertEqual(set(CATALOG), {"schema", "sdk", "levels", "examples"})
        self.assertEqual(CATALOG["schema"], 2)
        self.assertEqual(set(CATALOG["sdk"]), set(LANGUAGES))
        for sdk in CATALOG["sdk"].values():
            self.assertRegex(sdk["version"], r"^\d+\.\d+\.\d+$")
            self.assertIn(sdk["stage"], ("stable", "beta"))
        ids = [entry["id"] for entry in CATALOG["examples"]]
        self.assertEqual(len(ids), len(set(ids)))
        old = [name for entry in CATALOG["examples"] for name in entry["replaces"]]
        self.assertFalse(set(old) & set(ids))
        self.assertEqual(len(old), len(set(old)))

    def test_every_example_is_whole(self):
        levels = {level["id"] for level in CATALOG["levels"]}
        for entry in CATALOG["examples"]:
            with self.subTest(entry["id"]):
                self.assertEqual(set(entry), KEYS)
                self.assertRegex(entry["id"], r"^[a-z][a-z0-9-]*$")
                self.assertIn(entry["level"], levels)
                self.assertTrue(entry["effects"])
                self.assertLessEqual(set(entry["effects"] + entry["optionalEffects"]), EFFECTS)
                self.assertFalse(set(entry["effects"]) & set(entry["optionalEffects"]))
                for language, path in LANGUAGES.items():
                    self.assertEqual(entry[language], path.format(entry["id"]))
                self.assertEqual(entry["page"], f"docs/scenarios/{entry['id']}.md")
                self.assertEqual(entry["expected"], f"tools/examples/expected/{entry['id']}.txt")
                for path in [entry[language] for language in LANGUAGES] + [entry["page"], entry["expected"], f"tools/examples/fixtures/{entry['id']}.json"]:
                    self.assertTrue((REPOSITORY / path).is_file(), f"{path} is missing")

    def test_nothing_stands_beside_the_list(self):
        # Only languages stand here: the pages are in docs/scenarios, what checks the programs in tools/examples.
        self.assertEqual({entry.name for entry in ROOT.iterdir() if not entry.name.startswith(".")}, {*LANGUAGES, "README.md"})
        ids = {entry["id"] for entry in CATALOG["examples"]}
        self.assertEqual({file.stem for file in (ROOT / "python").glob("*.py")}, ids)
        self.assertEqual({file.stem for file in (ROOT / "typescript").glob("*.ts")}, ids)
        self.assertEqual({file.parent.name for file in (ROOT / "go").glob("*/main.go")}, ids)
        self.assertEqual({file.stem for file in (ROOT / "rust").glob("*.rs")}, ids)
        self.assertEqual({file.stem for file in (REPOSITORY / "docs" / "scenarios").glob("*.md")}, ids)

    def test_the_manifests_name_the_listed_versions(self):
        sdk = {language: row["version"] for language, row in CATALOG["sdk"].items()}
        self.assertIn(f"cmdop=={sdk['python']}", (ROOT / "python/requirements.txt").read_text(encoding="utf-8"))
        self.assertEqual(json.loads((ROOT / "typescript/package.json").read_text(encoding="utf-8"))["dependencies"]["@cmdop/sdk"], sdk["typescript"])
        self.assertIn(f"cmdop-sdk/sdk/go v{sdk['go']}\n", (ROOT / "go/go.mod").read_text(encoding="utf-8"))
        self.assertRegex((ROOT / "rust/Cargo.toml").read_text(encoding="utf-8"), rf'(?m)^cmdop = "{re.escape(sdk["rust"])}"$')

    def test_no_program_holds_a_token_or_an_address(self):
        for language in LANGUAGES:
            for entry in CATALOG["examples"]:
                text = (REPOSITORY / entry[language]).read_text(encoding="utf-8")
                self.assertIsNone(re.search(r"CMDOP_TOKEN\"?\s*[=:]\s*\S|https?://[a-z0-9-]+\.cmdop\.dev", text), entry[language])

    def test_the_pages_are_current(self):
        done = subprocess.run([sys.executable, str(TOOLS / "pages.py"), "--check"], capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stdout)

    def test_links_lead_somewhere(self):
        for page in [ROOT / "README.md", *(REPOSITORY / "docs" / "scenarios").glob("*.md")]:
            for link in re.findall(r"\]\(([^)#]+)(?:#[^)]*)?\)", page.read_text(encoding="utf-8")):
                # The rest of `docs/`, and `docker/`, are in the public repository only.
                if not link.startswith("http"):
                    target = (page.parent / link).resolve()
                    elsewhere = target.is_relative_to(REPOSITORY / "docker") or target.parent != REPOSITORY / "docs" / "scenarios" and target.is_relative_to(REPOSITORY / "docs")
                    self.assertTrue(elsewhere or target.exists(), f"{page.name}: {link}")


if __name__ == "__main__":
    unittest.main()
