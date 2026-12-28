"""Keep docs/rdfox-coverage.md consistent with itself, the source and the tests."""
from datetime import date
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parent.parent
DOCUMENT = ROOT / "docs" / "rdfox-coverage.md"
STATUSES = ("Represented", "Boundary", "Not represented")
# Tables whose rows describe a documented feature. Only the inventory is counted.
DOCUMENTED = ("rdfox-inventory", "rdfox-unclear", "rdfox-queries")
FEATURE, SOURCE, READ, STATUS, EVIDENCE, NOTE = range(6)
SOURCE_LINK = r"\[[^\]]+\]\(https://docs\.oxfordsemantic\.tech/[\w-]+\.html#[\w-]+\)"


def section(text, name):
    match = re.search(rf"<!-- {name}:start -->(.*?)<!-- {name}:end -->", text, re.S)
    if match is None:
        raise ValueError(f"missing {name} markers")
    return match.group(1)


def table_rows(block):
    lines = [line for line in block.splitlines() if line.startswith("|")]
    # Skip the header and the line below it.
    return [[cell.strip() for cell in line.strip()[1:-1].split("|")] for line in lines[2:]]


def groups(block):
    """Rows of each `###` group, in order."""
    _, *parts = re.split(r"(?m)^### (.+)$", block)
    return {name.strip(): table_rows(body) for name, body in zip(parts[::2], parts[1::2])}


def summary_rows(inventory):
    summary = []
    for name, rows in inventory.items():
        counts = dict.fromkeys(STATUSES, 0)
        for row in rows:
            if row[STATUS] not in counts:
                raise ValueError(f"unknown status {row[STATUS]!r} in row {row[FEATURE]!r}")
            counts[row[STATUS]] += 1
        summary.append([name, *(str(counts[status]) for status in STATUSES)])
    return summary


def test_paths(evidence):
    return re.findall(r"`((?:src/ir/)?tests/\w+\.rs)`", evidence)


class RdfoxCoverageTests(unittest.TestCase):
    def setUp(self):
        self.text = DOCUMENT.read_text()
        self.inventory = groups(section(self.text, "rdfox-inventory"))
        self.documented = [row for name in DOCUMENTED if name != "rdfox-inventory"
                           for row in table_rows(section(self.text, name))]
        self.documented += [row for rows in self.inventory.values() for row in rows]
        self.extra = table_rows(section(self.text, "rdfox-extra"))
        # Feature and evidence of every row in every table.
        self.evidence = [(row[FEATURE], row[EVIDENCE]) for row in self.documented]
        self.evidence += [(row[0], row[1]) for row in self.extra]

    def test_tables_are_complete(self):
        self.assertTrue(self.inventory)
        for name, rows in self.inventory.items():
            self.assertTrue(rows, f"empty group {name}")
        for row in self.documented:
            self.assertEqual(len(row), 6, row)
        for row in self.extra:
            self.assertEqual(len(row), 3, row)
        features = [feature for feature, _ in self.evidence]
        self.assertEqual(len(features), len(set(features)), "a feature has two rows")

    def test_summary_matches_inventory(self):
        self.assertEqual(table_rows(section(self.text, "rdfox-summary")),
                         summary_rows(self.inventory))

    def test_no_percentage_is_published(self):
        for path in (DOCUMENT, ROOT / "docs" / "index.md", ROOT / "README.md"):
            self.assertNotRegex(path.read_text(), r"\d\s?%[^\dA-F]", path.name)

    def test_rows_name_their_page_and_reading_date(self):
        for row in self.documented:
            self.assertRegex(row[SOURCE], rf"^{SOURCE_LINK}$", row[FEATURE])
            self.assertLessEqual(date.fromisoformat(row[READ]), date.today(), row[FEATURE])

    def test_statuses_are_known_and_have_evidence(self):
        for row in self.documented:
            self.assertIn(row[STATUS], STATUSES, row[FEATURE])
            if row[STATUS] == "Represented":
                self.assertTrue(test_paths(row[EVIDENCE]), row[FEATURE])
            if row[STATUS] == "Boundary":
                self.assertNotEqual(row[EVIDENCE], "none", row[FEATURE])
                self.assertTrue(row[NOTE], f"{row[FEATURE]}: say what is left to others")
            if row[STATUS] == "Not represented":
                self.assertEqual(row[EVIDENCE], "none", row[FEATURE])
        for row in self.extra:
            self.assertTrue(test_paths(row[1]), row[0])

    def test_cited_files_exist(self):
        for feature, evidence in self.evidence:
            for path in re.findall(r"`((?:tests|src)/[\w/.]+)`", evidence):
                self.assertTrue((ROOT / path).exists(), f"{feature}: missing {path}")

    def test_cited_names_exist_in_source(self):
        source = "\n".join(p.read_text() for p in (ROOT / "src").rglob("*.rs"))
        for feature, evidence in self.evidence:
            for owner, item in re.findall(r"`([A-Z]\w+)(?:::(\w+))?`", evidence):
                self.assertRegex(source, rf"\b(enum|struct) {owner}\b", feature)
                if item:
                    self.assertRegex(source, rf"\b{item}\b", f"{feature}: {owner}::{item}")

    def test_summary_counts_each_group(self):
        def row(status):
            return ["feature", "page", "2026-12-28", status, "none", ""]
        inventory = {"One": [row("Represented"), row("Boundary"), row("Represented")],
                     "Two": [row("Not represented")]}
        self.assertEqual(summary_rows(inventory), [["One", "2", "1", "0"], ["Two", "0", "0", "1"]])
        with self.assertRaises(ValueError):
            summary_rows({"One": [row("Partly")]})


if __name__ == "__main__":
    unittest.main()
