from pathlib import Path
from tempfile import TemporaryDirectory

from cosmolkit import Protein
from cosmol_viewer import Cartoon, Scene, Surface, select


def complete_residue_ids(residues):
    backbone = {"N", "CA", "C", "O"}
    return [
        residue.id
        for residue in residues
        if backbone.issubset(atom.name.as_str().strip() for atom in residue.atoms)
    ]


def gfp_scene(protein):
    # Match home_protein_scene in src/page/home.rs so the poster and canvas align.
    scene = Scene()
    ribbon = select(protein).residues().filter_ids(complete_residue_ids(protein.residues))
    # The poster is displayed at about half its export width on desktop.
    scene.add(ribbon, Cartoon().color("#77d8d5").silhouettes("#173554", 2.6))
    scene.add(protein, Surface().configure(grid_spacing=1.15).color("#729fdd").opacity(0.17).roughness(0.92))
    scene.recenter_on(protein)
    scene.set_camera_view(35, 22, -18, 105, [0, 1.4, 0], 32)
    scene.set_lighting(1, 0, 0, 1, "#ffffff")
    scene.set_transparent_background(True)
    return scene


def hemoglobin_scene(protein):
    scene = Scene()
    scene.set_lighting(1, 0, 0, 1, "#ffffff")
    palette = ("#64c8fb", "#a58bfa", "#faa5b5", "#62dfcc")
    for chain, color in zip(protein.chains, palette, strict=True):
        residues = select(protein).residues().filter_ids(complete_residue_ids(chain.residues))
        scene.add(residues, Cartoon().color(color).silhouettes("#12223b", 1.2))
    scene.recenter_on(protein)
    scene.set_camera_view(170, 34, 16, 136, [0, 0, 0], 32)
    scene.set_background_color("#0b172b")
    return scene


def main() -> None:
    assets = Path(__file__).resolve().parents[1] / "assets"
    output = assets / "home"
    renders = (
        ("1ema", "gfp-viewer.png", 880, gfp_scene),
        ("4hhb", "hemoglobin-viewer.png", 800, hemoglobin_scene),
    )
    with TemporaryDirectory(dir=output) as directory:
        for entry, name, height, build_scene in renders:
            structure = (assets / "proteins" / f"{entry}.pdb").read_text(encoding="ascii")
            scene = build_scene(Protein.from_pdb(structure))
            scene.save_image(str(Path(directory) / name), width=1200, height=height)
        for _, name, _, _ in renders:
            (Path(directory) / name).replace(output / name)


if __name__ == "__main__":
    main()
