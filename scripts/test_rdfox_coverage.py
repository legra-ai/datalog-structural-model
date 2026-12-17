"""Keep docs/rdfox-coverage.md summary and evidence consistent with the inventory."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parent.parent
DOCUMENT = ROOT / "docs" / "rdfox-coverage.md"
STATUSES = ("Represented", "Boundary", "Not represented")


def section(text, name):
    match = re.search(rf"<!-- {name}:start -->(.*?)<!-- {name}:end -->", text, re.S)
    if match is None:
        raise ValueError(f"missing {name} markers")
    return match.group(1)


def table_rows(block):
    rows = [line for line in block.splitlines() if line.startswith("| ")]
    return [[cell.strip() for cell in row.strip("|").split(" | ")] for row in rows[1:]]


def inventory(text):
    return [row for row in table_rows(section(text, "rdfox-inventory"))
            if not set(row[0]) <= {"-", " "}]


def summary_line(rows):
    counts = {status: 0 for status in STATUSES}
    for row in rows:
        if row[1] not in counts:
            raise ValueError(f"unknown status {row[1]!r} in row {row[0]!r}")
        counts[row[1]] += 1
    total = len(rows)
    share = 100.0 * counts["Represented"] / total
    values = [counts[s] for s in STATUSES] + [total]
    return "| " + " | ".join(str(v) for v in values) + f" | {share:.1f}% |"


class RdfoxCoverageTests(unittest.TestCase):
    def setUp(self):
        self.text = DOCUMENT.read_text()
        self.rows = inventory(self.text)

    def test_summary_matches_inventory(self):
        self.assertIn(summary_line(self.rows), section(self.text, "rdfox-summary"))

    def test_cited_test_files_exist(self):
        for row in self.rows:
            for path in re.findall(r"`((?:tests|src)/[\w/.]+)`", row[2]):
                self.assertTrue((ROOT / path).exists(), f"{row[0]}: missing {path}")

    def test_represented_rows_cite_evidence(self):
        for row in self.rows:
            if row[1] == "Represented":
                self.assertRegex(row[2], r"tests/\w+\.rs", row[0])
            if row[1] == "Not represented":
                self.assertEqual(row[2], "none", row[0])

    def test_cited_variants_exist_in_source(self):
        source = "\n".join(p.read_text() for p in (ROOT / "src").rglob("*.rs"))
        for row in self.rows:
            for owner, item in re.findall(r"`(\w+)::(\w+)`", row[2]):
                self.assertRegex(source, rf"\b{item}\b", f"{row[0]}: {owner}::{item}")

    def test_summary_function_counts_statuses(self):
        rows = [["a", "Represented"], ["b", "Boundary"], ["c", "Not represented"],
                ["d", "Represented"]]
        self.assertEqual(summary_line(rows), "| 2 | 1 | 1 | 4 | 50.0% |")


if __name__ == "__main__":
    unittest.main()
