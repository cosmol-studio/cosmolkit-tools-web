use crate::component::Seo;
#[cfg(target_arch = "wasm32")]
use crate::component::Viewer;
use cosmol_viewer::{Cartoon, Scene, Surface, display::CenterSource, select};
use cosmolkit::Protein;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use std::rc::Rc;

const EXAMPLE: &str = include_str!("../../assets/proteins/1crn.pdb");
const MAX_BYTES: usize = 5_000_000;
const CANVAS: &str = "protein-viewer-canvas";
const CONTROL: &str = "w-full rounded-md border border-[#2a3b52] bg-[#07111f] px-3 py-2.5 text-sm text-[#eaf1fa] focus:outline-2 focus:outline-[#438ee9]";
const BUTTON: &str = "cursor-pointer rounded-md border border-[#30435b] bg-[#101e30] px-4 py-2.5 text-sm font-semibold text-[#b9c8da] hover:border-[#438ee9] disabled:opacity-40 disabled:cursor-wait";

#[derive(Clone)]
struct ProteinSource {
    text: Rc<str>,
    format: &'static str,
    filename: String,
}

#[derive(Clone)]
struct DisplayOptions {
    representation: String,
    default_colors: bool,
}

fn normalize_pdb_id(value: &str) -> Result<String, String> {
    let id = value.trim().to_ascii_uppercase();
    if id.len() != 4
        || !id.as_bytes()[0].is_ascii_digit()
        || !id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    {
        return Err("Enter a four-character PDB ID, such as 1UBQ or 4HHB.".into());
    }
    Ok(id)
}

#[cfg(target_arch = "wasm32")]
async fn download_structure(id: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let controller = web_sys::AbortController::new().map_err(|_| "Could not start download.")?;
    let timeout_controller = controller.clone();
    let timeout = spawn(async move {
        gloo_timers::future::TimeoutFuture::new(30_000).await;
        timeout_controller.abort();
    });
    let result = async {
        let window = web_sys::window().ok_or("Browser is unavailable.")?;
        let options = web_sys::RequestInit::new();
        options.set_signal(Some(&controller.signal()));
        let response = JsFuture::from(window.fetch_with_str_and_init(
            &format!("https://files.rcsb.org/download/{id}.cif"),
            &options,
        ))
        .await
        .map_err(
            |_| "Download failed or timed out. Check your connection, or upload a local file.",
        )?
        .dyn_into::<web_sys::Response>()
        .map_err(|_| "Invalid download response.")?;
        if response.status() == 404 {
            return Err(format!("PDB entry {id} was not found. Check the ID."));
        }
        if !response.ok() {
            return Err(format!(
                "RCSB download failed (HTTP {}). Try again later.",
                response.status()
            ));
        }
        let text = JsFuture::from(response.text().map_err(|_| "Could not read download.")?)
            .await
            .map_err(|_| "Could not read download. Try again.")?
            .as_string()
            .ok_or("Downloaded structure is not text.")?;
        if text.len() > MAX_BYTES {
            return Err("Downloaded structure exceeds the 5 MB limit.".into());
        }
        Ok(text)
    }
    .await;
    timeout.cancel();
    result
}

#[cfg(not(target_arch = "wasm32"))]
async fn download_structure(_id: &str) -> Result<String, String> {
    Err("Structure downloads are available in the browser.".into())
}

fn protein_scene(
    text: &str,
    format: &str,
    representation: &str,
    default_colors: bool,
) -> Result<(Scene, String), String> {
    if text.trim().is_empty() {
        return Err("Choose an example, enter a PDB ID, or upload a PDB/mmCIF file.".into());
    }
    if text.len() > MAX_BYTES {
        return Err("Structure exceeds the 5 MB limit.".into());
    }
    let protein = if format == "cif" {
        Protein::from_mmcif(text)
    } else {
        Protein::from_pdb(text)
    }
    .map_err(|e| format!("Could not read the protein: {e}"))?;
    let residues = protein.num_residues();
    if residues < 2 {
        return Err("No renderable protein backbone found. Supply a structure with N, CA, C and O backbone coordinates.".into());
    }
    if residues > 10_000 {
        return Err("This browser preview supports up to 10,000 residues.".into());
    }
    let summary = format!(
        "{} chains · {} residues · {} atoms",
        protein.num_chains(),
        residues,
        protein.num_atoms()
    );
    let center = protein.center().map_err(|error| error.to_string())?;
    // Normalize the bounding sphere so large proteins fit both desktop and narrow canvases.
    let radius = protein
        .atoms()
        .map(|atom| {
            let distance_squared: f32 = atom
                .position()
                .into_iter()
                .zip(center)
                .map(|(position, origin)| (position as f32 - origin).powi(2))
                .sum();
            distance_squared.sqrt() + 3.4
        })
        .fold(1.0_f32, f32::max);
    if !radius.is_finite() {
        return Err("Structure contains invalid coordinates.".into());
    }
    let mut scene = Scene::new();
    let projection = if representation == "cartoon" {
        // Select complete backbones so one incomplete residue does not prevent rendering the chain.
        let complete_residues: BTreeSet<_> = protein
            .residues()
            .filter(|residue| {
                ["N", "CA", "C", "O"].into_iter().all(|name| {
                    residue
                        .atoms()
                        .any(|atom| atom.name().as_str().trim() == name)
                })
            })
            .map(|residue| residue.id())
            .collect();
        let residues = select(&protein)
            .residues()
            .filter(|id| complete_residues.contains(id));
        let style = if default_colors {
            Cartoon::default().rainbow_residues()
        } else {
            Cartoon::default().color("#72bddb")
        };
        scene.add((residues, style))
    } else {
        if protein.num_atoms() > 10_000 {
            return Err(
                "Surface preview is limited to 10,000 atoms. Choose Cartoon for this structure."
                    .into(),
            );
        }
        let mut style = Surface::default();
        style.grid_spacing = 1.0;
        style.solvent_accessible = representation == "sas";
        if !default_colors {
            style = style.color("#72bddb");
        }
        scene.add((&protein, style))
    };
    projection.map_err(|error| format!("Could not render the protein: {error}"))?;
    if scene
        ._get_meshes()
        .iter()
        .all(|mesh| mesh.vertices.is_empty())
    {
        return Err("No geometry could be rendered for this representation.".into());
    }
    scene.recenter(center);
    scene.set_scale(5.0 / radius);
    scene.set_camera_view(25.0, 15.0, 0.0, 24.0, [0.0; 3], 35.0);
    scene.set_background_color("#07111f");
    Ok((scene, summary))
}

#[component]
pub fn ProteinViewer() -> Element {
    let mut source = use_signal(|| ProteinSource {
        text: EXAMPLE.into(),
        format: "pdb",
        filename: "1CRN · Crambin".into(),
    });
    let mut display = use_signal(|| DisplayOptions {
        representation: "cartoon".into(),
        default_colors: true,
    });
    let mut pending_display = use_signal(|| None::<DisplayOptions>);
    let mut message = use_signal(String::new);
    let mut summary = use_signal(String::new);
    let mut busy = use_signal(|| false);
    #[allow(unused_mut)]
    let mut ready = use_signal(|| false);
    let mut pdb_id = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let mut viewer: Signal<Option<Viewer>> = use_signal(|| None);

    let render = use_callback(
        move |(next_source, next_display): (ProteinSource, DisplayOptions)| {
            pending_display.set(Some(next_display.clone()));
            busy.set(true);
            message.set(String::new());
            spawn(async move {
                #[cfg(target_arch = "wasm32")]
                gloo_timers::future::TimeoutFuture::new(32).await;
                let result = protein_scene(
                    &next_source.text,
                    next_source.format,
                    &next_display.representation,
                    next_display.default_colors,
                );
                #[cfg(target_arch = "wasm32")]
                let active_viewer = viewer.peek().clone();
                #[cfg(target_arch = "wasm32")]
                let result = match result {
                    Ok((scene, info)) => match active_viewer {
                        Some(active) => active.render_scene(scene).await.map(|()| info),
                        None => Err("Viewer is still starting.".into()),
                    },
                    Err(error) => Err(error),
                };
                #[cfg(not(target_arch = "wasm32"))]
                let result = result.map(|(_, info)| info);
                match result {
                    Ok(info) => {
                        source.set(next_source);
                        display.set(next_display);
                        summary.set(info);
                    }
                    Err(error) => message.set(error),
                }
                pending_display.set(None);
                busy.set(false);
            });
        },
    );
    let load_id = use_callback(move |id: String| {
        let id = match normalize_pdb_id(&id) {
            Ok(id) => id,
            Err(error) => {
                message.set(error);
                return;
            }
        };
        busy.set(true);
        message.set(String::new());
        spawn(async move {
            let downloaded = if id == "1CRN" {
                Ok((EXAMPLE.into(), "pdb"))
            } else {
                download_structure(&id)
                    .await
                    .map(|text| (text.into(), "cif"))
            };
            match downloaded {
                Ok((text, kind)) => {
                    render.call((
                        ProteinSource {
                            text,
                            format: kind,
                            filename: id,
                        },
                        DisplayOptions {
                            representation: "cartoon".into(),
                            ..display()
                        },
                    ));
                }
                Err(error) => {
                    message.set(error);
                    busy.set(false);
                }
            }
        });
    });
    let filename = source.read().filename.clone();
    let selected_display = pending_display().unwrap_or_else(&*display);
    let color_label = if selected_display.representation == "cartoon" {
        "Rainbow by residue"
    } else {
        "White surface"
    };
    let cosmolkit_version = super::cosmolkit_display_version();

    rsx! {
        Seo {
            title: "Protein Structure Viewer — PDB & mmCIF in Your Browser | COSMolKit",
            description: "COSMolKit brings Rust cheminformatics to your browser. Explore protein PDB and mmCIF structures as ribbons and molecular surfaces.",
            canonical: "https://tools.cosmol.org/protein-viewer",
        }
        div { class: "min-h-screen uu-backdrop pt-[74px]",
            main { class: "mx-auto max-w-6xl px-6 py-10 font-sans text-[#e8edf5] max-[640px]:px-3.5",
                header { class: "mb-7 border-b border-white/10 pb-6",
                    Link { to: crate::route::Route::ToolDirectory {}, class: "text-xs text-[#7ab5ff] no-underline", "← All tools" }
                    h1 { class: "mb-2 mt-4 text-3xl font-bold text-white", "Protein Structure Viewer" }
                    p { class: "m-0 max-w-3xl text-sm leading-6 text-[#9caabd]", "Explore protein structures as cartoon ribbons or molecular surfaces. Choose an example, enter a PDB ID, or upload a PDB/mmCIF file. Uploaded files stay in your browser." }
                }
                div { class: "grid gap-5 lg:grid-cols-[340px_1fr]",
                    section { class: "min-w-0 rounded-lg border border-[#28415f] bg-[#0b1727] p-5",
                        h2 { class: "mt-0 text-base font-bold", "Structure & display" }
                        p { class: "mb-2 text-xs font-semibold text-[#9caabd]", "Try an example" }
                        div { class: "mb-5 grid grid-cols-2 gap-2",
                            for (id, name) in [("1CRN", "Crambin"), ("1UBQ", "Ubiquitin")] {
                                button { class: "min-w-0 cursor-pointer whitespace-nowrap rounded-md border border-[#30435b] bg-[#101e30] px-2 py-2.5 text-xs font-semibold text-[#b9c8da] hover:border-[#438ee9] disabled:cursor-wait disabled:opacity-40", disabled: busy() || !ready(), onclick: move |_| load_id.call(id.into()), "{name} ({id})" }
                            }
                        }
                        form { class: "border-t border-white/10 pt-4", onsubmit: move |event| { event.prevent_default(); if !busy() && ready() { load_id.call(pdb_id()); } },
                            label { class: "mb-2 block text-xs font-semibold text-[#9caabd]", r#for: "protein-id", "PDB ID" }
                            input { id: "protein-id", class: CONTROL, placeholder: "e.g. 4HHB", value: pdb_id(), maxlength: 4, autocomplete: "off", disabled: busy(), oninput: move |event| pdb_id.set(event.value()) }
                            button { r#type: "submit", class: "mt-2 w-full cursor-pointer rounded-md bg-[#216be0] px-4 py-2.5 text-sm font-semibold text-white hover:bg-[#296fe8] disabled:opacity-40", disabled: busy() || !ready(), "Download & render" }
                            p { class: "text-xs leading-5 text-[#718299]", "Download a structure from the RCSB Protein Data Bank." }
                        }
                        label { class: "mb-2 mt-5 block border-t border-white/10 pt-4 text-xs font-semibold text-[#9caabd]", r#for: "protein-file", "Or upload PDB / mmCIF (up to 5 MB)" }
                        input { id: "protein-file", r#type: "file", accept: ".pdb,.ent,.cif,.mmcif", class: "w-full text-xs text-[#b9c8da]", disabled: busy() || !ready(),
                            onchange: move |event| {
                                let files = event.files();
                                let Some(file) = files.into_iter().next() else { return };
                                if file.size() > MAX_BYTES as u64 { message.set("Structure exceeds the 5 MB limit.".into()); return; }
                                let name = file.name();
                                let extension = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                                if !matches!(extension.as_str(), "pdb" | "ent" | "cif" | "mmcif") { message.set("Choose a PDB or mmCIF file.".into()); return; }
                                busy.set(true); message.set(String::new());
                                spawn(async move {
                                    match file.read_string().await {
                                        Ok(text) if text.len() <= MAX_BYTES => {
                                            let format = if matches!(extension.as_str(), "cif" | "mmcif") { "cif" } else { "pdb" };
                                            render.call((
                                                ProteinSource { text: text.into(), format, filename: name },
                                                DisplayOptions { representation: "cartoon".into(), ..display() },
                                            ));
                                        }
                                        Ok(_) => { message.set("Structure exceeds the 5 MB limit.".into()); busy.set(false); }
                                        Err(error) => { message.set(format!("Could not read file: {error}")); busy.set(false); }
                                    }
                                });
                            }
                        }
                        p { class: "break-all text-xs text-[#72bddb]", "{filename}" }
                        label { class: "mb-2 mt-4 block text-xs text-[#9caabd]", r#for: "protein-style", "Representation" }
                        select { id: "protein-style", class: CONTROL, value: selected_display.representation, disabled: busy() || !ready(),
                            onchange: move |event| render.call((source(), DisplayOptions { representation: event.value(), ..display() })),
                            option { value: "cartoon", "Cartoon / ribbon" }
                            option { value: "ses", "Solvent-excluded surface" }
                            option { value: "sas", "Solvent-accessible surface" }
                        }
                        label { class: "my-4 flex items-center gap-2 text-sm text-[#b9c8da]",
                            input { r#type: "checkbox", checked: selected_display.default_colors, disabled: busy() || !ready(),
                                onchange: move |event| render.call((source(), DisplayOptions { default_colors: event.checked(), ..display() })),
                            }
                            "{color_label}"
                        }
                        div { class: "flex flex-wrap gap-2",
                            button { class: BUTTON, disabled: busy() || !ready(), onclick: move |_| render.call((source(), display())), if busy() { "Rendering…" } else { "Reset view" } }

                        }
                    }
                    section { class: "min-w-0 overflow-hidden rounded-lg border border-[#28415f] bg-[#07111f]",
                        div { class: "flex flex-wrap items-center justify-between gap-2 border-b border-white/10 p-4",
                            h2 { class: "m-0 text-base font-bold", "3D preview" }
                            span { class: "text-xs text-[#8ee0c4]", if ready() { "Local rendering" } else { "Starting viewer…" } }
                        }
                        div { class: "relative h-[520px] w-full max-[640px]:h-[360px]",
                            canvas { id: CANVAS, class: "h-full w-full touch-none", aria_label: "Interactive protein structure. Drag to rotate and scroll to zoom.",
                                onmounted: move |_| {
                                    #[cfg(target_arch = "wasm32")]
                                    match Viewer::for_canvas(CANVAS) {
                                        Ok(active) => { viewer.set(Some(active)); ready.set(true); render.call((source(), display())); }
                                        Err(error) => message.set(error),
                                    }
                                }
                            }
                            if busy() { div { class: "pointer-events-none absolute left-4 top-4 rounded-md bg-[#0c1828] px-3 py-2 text-sm text-[#72bddb]", "Preparing structure…" } }
                        }
                        div { class: "border-t border-white/10 p-4 text-xs leading-6 text-[#9caabd]",
                            p { class: "m-0", role: "status", "{summary}" }
                            p { class: "m-0", "Drag to rotate · Scroll to zoom · Reset view to recenter" }
                        }
                    }
                }
                if !message().is_empty() { p { role: "alert", class: "mt-4 rounded-md border border-[#a85c64] bg-[#301c28] p-4 text-sm text-[#ffc4cb]", "{message}" } }
                section { class: "mt-7 grid gap-5 text-sm leading-6 text-[#9caabd] sm:grid-cols-2",
                    div { h2 { class: "text-base text-white", "From coordinates to structure" } p { "Cartoons show the protein backbone and assigned secondary structure. This viewer needs three-dimensional coordinates, not a FASTA sequence. Ligands and waters are not displayed in this protein-only view." } }
                    div { h2 { class: "text-base text-white", "Surface preview" } p { "Surface generation uses a 1.4 Å solvent probe and a 1 Å preview grid. Large structures may take longer; use Cartoon for larger proteins. Up to 10,000 residues, or 10,000 atoms for surfaces." } }
                }
                p { class: "mt-5 text-xs text-[#718299]", "Example: crambin (1CRN), from the ", a { href: "https://www.rcsb.org/structure/1CRN", target: "_blank", rel: "noreferrer", class: "text-[#7ab5ff]", "RCSB Protein Data Bank" }, ". Powered by COSMolKit {cosmolkit_version} and COSMol Viewer 0.6.3-rc.2." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pdb_ids_are_normalized_and_validated() {
        assert_eq!(normalize_pdb_id(" 1ubq ").unwrap(), "1UBQ");
        for id in ["", "abc", "../x", "ABCD", "1UBQ.cif"] {
            assert!(normalize_pdb_id(id).is_err());
        }
    }
    #[test]
    fn crambin_has_a_renderable_backbone() {
        let (scene, summary) = protein_scene(EXAMPLE, "pdb", "cartoon", true).unwrap();
        assert!(summary.contains("46 residues"));
        assert_eq!(scene.unnamed_shapes.len(), 1);
    }
    #[test]
    fn invalid_or_oversized_structures_are_rejected() {
        assert!(protein_scene("", "pdb", "cartoon", true).is_err());
        assert!(protein_scene("not a structure", "cif", "cartoon", true).is_err());
        assert!(protein_scene(&" ".repeat(MAX_BYTES + 1), "pdb", "cartoon", true).is_err());
    }

    #[test]
    fn crambin_surfaces_have_geometry() {
        for representation in ["ses", "sas"] {
            let (scene, _) = protein_scene(EXAMPLE, "pdb", representation, false).unwrap();
            assert_eq!(scene.unnamed_shapes.len(), 1);
        }
    }
}
