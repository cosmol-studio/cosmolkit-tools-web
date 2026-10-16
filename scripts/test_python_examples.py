"""Execute the Python examples displayed by the web tools.

Generate converter fixtures first (PowerShell):
  $env:COSMOLKIT_PYTHON_FIXTURES = 'target/python-examples.json'
  cargo test --locked --offline export_python_examples
Then run this script with the matching COSMolKit wheel installed.
"""

from __future__ import annotations

import json
import os
import re
import sys
import tempfile
import tomllib
from importlib.metadata import version
from pathlib import Path

import cosmolkit
from cosmolkit import Molecule

ROOT = Path(__file__).resolve().parents[1]


def expected_cosmolkit_version() -> str:
    with (ROOT / "Cargo.toml").open("rb") as manifest:
        dependency = tomllib.load(manifest)["dependencies"]["cosmolkit"]
    requirement = dependency if isinstance(dependency, str) else dependency["version"]
    return requirement.removeprefix("=")


def validate_output(output_format: str, output: str) -> None:
    assert output, f"{output_format}: empty output"
    if output_format == "svg":
        assert "<svg" in output
    elif output_format.startswith(("mol-", "sdf-")):
        assert ("V3000" if "v3000" in output_format else "V2000") in output
        assert ("$$$$" in output) == output_format.startswith("sdf-")
        reader = Molecule.from_sdf if output_format.startswith("sdf-") else Molecule.from_mol
        assert reader(output).num_atoms() > 0
    elif output_format == "smiles":
        assert Molecule.from_smiles(output).num_atoms() > 0
    elif output_format == "pdb":
        assert cosmolkit.BioStructure.from_pdb(output).num_atoms() > 0


def test_format_converter(directory: Path) -> None:
    fixture = Path(os.environ.get("COSMOLKIT_PYTHON_FIXTURES", "target/python-examples.json"))
    if not fixture.is_absolute():
        fixture = ROOT / fixture
    examples = json.loads(fixture.read_text(encoding="utf-8"))
    assert len(examples) == 49
    completed = unavailable = 0
    original = Path.cwd()
    try:
        os.chdir(directory)
        for example in examples:
            label = f"{example['input']} -> {example['output']}"
            if not example["supported"]:
                assert "does not expose Molecule-to-PDB export" in example["code"]
                assert all(not line or line.startswith("#") for line in example["code"].splitlines())
                print(f"{label}: unavailable in Python binding (explicit notice)")
                unavailable += 1
                continue
            scope: dict = {}
            exec(compile(example["code"], label, "exec"), scope)
            output = scope["output"]
            validate_output(example["output"], output)
            path = directory / f"molecule.{example['extension']}"
            assert path.read_text(encoding="utf-8") == output, label
            completed += 1
            print(f"{label}: passed")
    finally:
        os.chdir(original)
    assert completed == 44 and unavailable == 5
    print(f"converter: {completed} passed; {unavailable} explicitly unsupported")


def run_page_constant(page: str) -> dict:
    source = (ROOT / "src" / "page" / f"{page}.rs").read_text(encoding="utf-8")
    match = re.search(r'const PYTHON_CODE: &str = r#"(.*?)"#;', source, re.DOTALL)
    assert match is not None, f"Python example not found in {page}"
    scope: dict = {}
    exec(compile(match.group(1), page, "exec"), scope)
    return scope


def test_molecular_properties() -> None:
    properties = run_page_constant("molecular_properties")["properties"]
    assert properties["formula"] == "C2H6O"
    assert properties["heavy_atoms"] == 3
    assert properties["hbd"] == properties["hba"] == 1
    assert properties["rotatable_bonds"] == properties["formal_charge"] == 0
    assert abs(properties["molecular_weight"] - 46.069) < 0.001
    assert abs(properties["exact_mass"] - 46.041865) < 0.00001
    assert abs(properties["tpsa"] - 20.23) < 0.01
    assert abs(properties["logp"] - -0.0014) < 0.0001


def test_smiles_canonicalizer() -> None:
    assert run_page_constant("smiles_canonicalizer")["result"] == {
        "canonical_smiles": "CCO",
        "isomeric_smiles": "CCO",
        "kekulized_smiles": "CCO",
        "hydrogen_count": 6,
        "formal_charge": 0,
    }


def main() -> None:
    expected = expected_cosmolkit_version()
    assert cosmolkit.__version__ == expected, (cosmolkit.__version__, expected)
    assert version("cosmolkit") == expected.replace("-rc.", "rc")
    print(f"python={sys.executable}; cosmolkit={cosmolkit.__version__}")
    with tempfile.TemporaryDirectory(prefix="cosmolkit-python-examples-") as temp:
        directory = Path(temp)
        test_format_converter(directory)
        svg = Molecule.from_smiles("Cn1c(=O)c2c(ncn2C)n(C)c1=O").with_2d_coordinates().to_svg(width=720, height=480)
        validate_output("svg", svg)
        path = directory / "molecule.svg"
        path.write_text(svg, encoding="utf-8")
        assert path.read_text(encoding="utf-8") == svg
        test_molecular_properties()
        test_smiles_canonicalizer()
    print("SMILES to SVG, molecular properties, SMILES canonicalizer: passed")


if __name__ == "__main__":
    main()
