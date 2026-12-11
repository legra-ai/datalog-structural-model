"""Run fixed digest vectors on real 32-bit WASI from checkout and archive."""

import json
import os
import pathlib
import subprocess
import tarfile
import tempfile
import tomllib


def test_vectors(directory, target, environment):
    runner = directory / "scripts" / "run-wasi.mjs"
    if not runner.is_file():
        raise RuntimeError(f"Missing packaged WASI runner: {runner}")
    runner_config = "target.wasm32-wasip1.runner=" + json.dumps(["node", str(runner)])
    subprocess.run(
        ["cargo", "--config", runner_config, "test", "--locked",
         "--target", "wasm32-wasip1", "--target-dir", str(target),
         "--test", "head_digest_portability", "--test", "ground_digest",
         "--test", "aggregate_multiplicity", "--test", "coalesce_expression",
         "--test", "boolean_binding", "--test", "boolean_scalar_operands",
         "--test", "conditional_expression",
         "--test", "term_identity",
         "--test", "numeric_term_predicates",
         "--test", "expression_definedness",
         "--test", "expression_composition",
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
         "--", "--nocapture", "--test-threads=1"],
        cwd=directory, env=environment, check=True,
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
