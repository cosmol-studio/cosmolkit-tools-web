from pathlib import Path
from tempfile import TemporaryDirectory

from cosmolkit import Protein
from cosmol_viewer import Cartoon, Scene


def main() -> None:
    root = Path(__file__).resolve().parents[1]
    structure = root / "assets/proteins/1lyz.pdb"
    output = root / "assets/home/lysozyme-viewer.png"

    # Restore the fixed-width PDB columns after reading the source file.
    records = structure.read_text(encoding="ascii").splitlines()
    protein = Protein.from_pdb("\n".join(record.ljust(80) for record in records) + "\n")
    scene = Scene()
    scene.add(protein, Cartoon().color("#57b6f5").roughness(0.55))
    scene.recenter_on(protein)
    scene.set_camera_view(300, 25, -12, 76, [0, 0, 0], 32)
    scene.set_background_color("#071426")

    with TemporaryDirectory(dir=output.parent) as directory:
        rendered = Path(directory) / output.name
        scene.save_image(str(rendered), width=1200, height=800)
        rendered.replace(output)


if __name__ == "__main__":
    main()
