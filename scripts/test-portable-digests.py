"""Run fixed digest vectors on real 32-bit WASI from checkout and archive."""

import json
import os
import pathlib
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib


def test_vectors(directory, target, environment):
    runner = directory / "scripts" / "run-wasi.mjs"
    if not runner.is_file():
        raise RuntimeError(f"Missing packaged WASI runner: {runner}")
    runner_config = "target.wasm32-wasip1.runner=" + json.dumps(["node", str(runner)])
    command = ["cargo", "--config", runner_config, "test", "--locked",
         "--target", "wasm32-wasip1", "--target-dir", str(target),
         "--test", "head_digest_portability", "--test", "ground_digest",
         "--test", "aggregate_multiplicity", "--test", "aggregate_contracts",
         "--test", "aggregate_groups", "--test", "aggregate_group_boundaries",
         "--test", "aggregate_group_vectors", "--test", "coalesce_expression",
         "--test", "boolean_binding", "--test", "boolean_scalar_operands",
         "--test", "conditional_expression",
         "--test", "filter_expression_normalization",
         "--test", "term_identity",
         "--test", "seeded_blank_nodes",
         "--test", "numeric_term_predicates",
         "--test", "expression_definedness",
         "--test", "expression_composition",
         "--test", "aggregate_extrema",
         "--test", "datatype_binding",
         "--test", "literal_construction",
         "--test", "boolean_cast",
         "--test", "datetime_cast",
         "--test", "arithmetic_operators",
         "--test", "mathematical_functions",
         "--test", "temporal_accessors",
         "--test", "timezone_adjustment",
         "--test", "explicit_iri_base",
         "--test", "term_string_conversions",
         "--test", "datatype_cast_targets",
         "--test", "geographic_distance",
         "--test", "temporal_components",
         "--test", "temporal_component_digest",
         "--test", "volatile_functions",
         "--test", "volatile_termination",
         "--test", "volatile_digest",
         "--test", "termination_evidence_law",
         "--test", "keyed_aggregate",
         "--test", "aggregate_term_diagnostics",
         "--test", "datatype_cast_aggregate_composition",
         "--test", "definedness_aggregate_composition",
         "--test", "geographic_aggregate_composition",
         "--test", "group_scalar_composition",
         "--test", "iri_base_aggregate_composition",
         "--test", "mathematical_aggregate_computation",
         "--test", "numeric_predicate_aggregate_composition",
         "--test", "parameterized_aggregate_composition",
         "--test", "temporal_aggregate_composition",
         "--test", "temporal_component_aggregate_composition",
         "--test", "term_string_aggregate_composition",
         "--test", "timezone_aggregate_composition",
         "--test", "volatile_aggregate_computation",
         "--", "--nocapture", "--test-threads=1"]
    summary = re.compile(
        r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; "
        r"(\d+) measured; (\d+) filtered out;"
    )
    result_count = 0
    complete = True
    # Spool compiler/test output to disk instead of retaining it in memory.
    with tempfile.TemporaryFile(mode="w+", encoding="utf-8") as output:
        try:
            subprocess.run(
                command, cwd=directory, env=environment, check=True,
                stdout=output, stderr=subprocess.STDOUT, text=True,
            )
        finally:
            output.seek(0)
            for line in output:
                sys.stdout.write(line)
                match = summary.match(line)
                if match:
                    passed, failed, ignored, measured, filtered = map(int, match.groups())
                    result_count += 1
                    complete = complete and passed > 0 and not any(
                        (failed, ignored, measured, filtered)
                    )
    if result_count != command.count("--test") or not complete:
        raise RuntimeError(
            "Every selected portable test target must execute a nonempty, "
            "successful suite without ignored or filtered tests"
        )


def main():
    root = pathlib.Path(__file__).resolve().parent.parent
    toolchain = subprocess.check_output(
        ["rustup", "show", "active-toolchain"], cwd=root, text=True,
    ).split()[0]
    environment = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain)
    test_vectors(root, root / "target", environment)
    manifest = tomllib.loads((root / "Cargo.toml").read_text())
    package = manifest["package"]
    stem = f"{package['name']}-{package['version']}"
    with tempfile.TemporaryDirectory(prefix="datalog-portable-digests-") as directory:
        target = pathlib.Path(directory)
        subprocess.run(
            ["cargo", "package", "--locked", "--no-verify",
             "--target-dir", str(target)],
            cwd=root, env=environment, check=True,
        )
        with tarfile.open(target / "package" / f"{stem}.crate") as archive:
            archive.extractall(target / "unpacked", filter="data")
        test_vectors(target / "unpacked" / stem, target / "test-build", environment)


if __name__ == "__main__":
    main()
