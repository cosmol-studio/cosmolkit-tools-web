# Development

COSMolKit Tools uses Dioxus 0.8.0-alpha.3 and targets Rust/WebAssembly for the browser. Keep the Dioxus CLI and crate versions aligned. `Cargo.toml` pins the exact prerelease versions.

## Local development

Install the WebAssembly target and Dioxus CLI, then start the browser development server:

```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.8.0-alpha.3 --locked
python -m pip install cosmolkit==0.6.5 cosmol-viewer==0.6.5
python scripts/render_lysozyme.py
dx serve --web
```

The Molecular Viewer card is rendered from [RCSB PDB entry 1LYZ](https://www.rcsb.org/structure/1LYZ).
The script writes `assets/home/lysozyme-viewer.png` for Dioxus to package. On headless Linux,
run it with `LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a python scripts/render_lysozyme.py`.
CI renders the card before building the site.

Normal `dx serve --web` development builds only the browser client. To test route-level WASM chunks locally, first install the patched CLI described below, then enable the production splitting feature:

```bash
dx serve --web --features wasm-split --wasm-split
```

For desktop debugging without rebuilding the WebAssembly target:

```bash
dx serve --desktop --no-default-features --always-on-top false
```

## Checks

Run the Rust checks before submitting a change:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

With a dev server running and Playwright available, run `node scripts/test_converter_import.cjs`
to check native text paste/undo, clipboard files, file selection, format inference, size/type
validation, competing imports, and mobile layout. Set `TEST_BASE_URL` for the server URL
(default `http://127.0.0.1:8090`). Optional `PLAYWRIGHT_MODULE` and `CHROMIUM_PATH` select
an existing Playwright installation and Chromium binary; `SCREENSHOT_DIR` saves desktop/mobile captures.

`node scripts/test_homepage.cjs` checks the home page at six viewport sizes, protein preview
interaction, motion preferences, application preview dialogs, anchors, and tool navigation. Its default `TEST_BASE_URL`
is `http://127.0.0.1:8091/`; screenshots go to `target/home-review` unless `SCREENSHOT_DIR`
is set. It accepts the same Playwright and Chromium path overrides.
Optionally set `AXE_SCRIPT` to a local `axe-core/axe.min.js` to include desktop/mobile
WCAG A/AA accessibility checks without adding a runtime dependency.

`node scripts/test_protein_viewer.cjs` checks live RCSB downloads, example selection,
invalid IDs, missing entries, network failures, protein cartoons, SES/SAS surfaces,
file imports, coloring, mobile layout, and renderer remounting.
It defaults to `http://127.0.0.1:8094` and accepts `TEST_BASE_URL`,
`PLAYWRIGHT_MODULE`, and `CHROMIUM_PATH`. Set `PROTEIN_CIF_FIXTURE` to an mmCIF
file to also exercise mmCIF upload. Screenshots go to `target/protein-review`.
The bundled crambin example is the public RCSB PDB entry 1CRN.

The home preview and its transparent poster `assets/home/ubiquitin-viewer.png` both render
the bundled [ubiquitin coordinates from RCSB PDB](https://www.rcsb.org/structure/1UBQ)
(`assets/proteins/1ubq.pdb`) with COSMol Viewer.
To regenerate the poster with the Viewer Python bindings, load the PDB with
`cosmolkit.Protein.from_pdb` and add the protein with both `Cartoon().rainbow_residues()`
and `Surface().configure(grid_spacing=0.85).color("#a2ceff").opacity(0.26)`.
Center with `scene.recenter_on(protein)`, apply the camera from `home_protein_scene`
in `src/page/home.rs`, and save a 1200×800 image with a transparent background.

The Python example regression script checks the COSMolKit package version, every Format Converter input/output combination, and the examples for SMILES to SVG, molecular properties, and SMILES canonicalization. Run it with the repository's `COS` Conda environment:

```powershell
conda activate COS
python -m pip install cosmolkit==0.6.4
$env:COSMOLKIT_PYTHON_FIXTURES = 'target/python-examples.json'
cargo test --locked export_python_examples
python scripts/test_python_examples.py
```

## Production static build

Production uses Dioxus static site generation so every public route contains its metadata, heading, and useful page text before WebAssembly loads. The deployed output remains a static Cloudflare Pages site.

WASM splitting still requires the live-data protection from [DioxusLabs/dioxus#5772](https://github.com/DioxusLabs/dioxus/pull/5772). CI applies `patches/dioxus-wasm-split-live-data.patch` to the alpha.3 source commit. Reproduce the patched CLI from the repository root in Bash.

```bash
git clone https://github.com/DioxusLabs/dioxus target/dioxus-cli-source
git -C target/dioxus-cli-source checkout --detach cb27832398e8a3fa30a0fc8d6917c6d8a86fa71a
git -C target/dioxus-cli-source apply ../../patches/dioxus-wasm-split-live-data.patch
cargo install --path target/dioxus-cli-source/packages/cli --locked --force
```

```bash
dx build --release --web --fullstack true --ssg --features "ssg wasm-split" --wasm-split --force-sequential --debug-symbols false
```

The generated static site is written to `target/dx/cosmolkit-tools-web/release/web/public`. The deployment workflow in `.github/workflows/depoly.yml` is the source of truth for assembling root static files, validating the generated pages, and publishing to Cloudflare Pages.

## Dioxus SSG notes

Route metadata is declared explicitly with the small `Seo` component at the top of each page. The `static_routes` server function supplies the routes to prerender. Legacy tool URLs under `/tools/...` are permanently redirected to the current root-level routes through `_redirects`.

The project-level `ssg` feature is an empty compile-time marker. Dioxus CLI enables the existing `server` feature only for its temporary native prerender target, while the WASM target remains an ordinary Web client with route-level splitting. `--fullstack true` is required for that native renderer; it does not add a server to the deployed site.

The split client keeps the existing workaround for [DioxusLabs/dioxus#4631](https://github.com/DioxusLabs/dioxus/issues/4631). It replaces the prerendered mount after WebAssembly starts.

Use `dx build --ssg` for prerendering, matching CI. The production build runs sequentially so the client bundle and route chunks are complete before the native renderer writes the final HTML.

## Adding a public route

When a tool becomes usable and public:

1. Add its route and page.
2. Add unique title, description, canonical URL, and Open Graph metadata with `Seo`.
3. Add the canonical production URL to `deployment/public/sitemap.xml` and the route expectations to `tests/seo.rs`.
4. Add the generated title expectation to `scripts/check_ssg_output.py`.
5. Keep unfinished routes out of the sitemap until their core capability is available.
