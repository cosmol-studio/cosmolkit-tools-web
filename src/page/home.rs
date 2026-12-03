use dioxus::prelude::*;

use crate::{
    component::{
        CanonicalCardIcon, ConformerCardIcon, DepictionCardIcon, FormatCardIcon,
        IdentifierCardIcon, MdiIcon, PropertiesCardIcon, Seo,
        icon::{
            MDI_ARROW_RIGHT, MDI_CHECK, MDI_CLOSE, MDI_GITHUB, MDI_IMAGE_OUTLINE, MDI_LAPTOP,
            MDI_MESSAGE_TEXT_OUTLINE, MDI_OPEN_IN_NEW,
        },
    },
    route::Route,
};

const VIEWER_IMAGE: Option<Asset> = option_asset!(
    "/assets/home/hemoglobin-viewer.png",
    AssetOptions::image()
        .with_jpg()
        .with_size(ImageSize::Manual {
            width: 1200,
            height: 800
        })
);
const VIEWER_IMAGE_ALT: &str = "Hemoglobin ribbons rendered with flat lighting in COSMol Viewer";
const INTERACTION_IMAGE: Asset = asset!(
    "/assets/home/interaction-diagram-concept.png",
    AssetOptions::image()
        .with_webp()
        .with_size(ImageSize::Manual {
            width: 960,
            height: 640
        })
);
const UTILITIES_IMAGE: Asset = asset!(
    "/assets/home/molecular-utilities-concept.png",
    AssetOptions::image()
        .with_jpg()
        .with_size(ImageSize::Manual {
            width: 960,
            height: 640
        })
);

const PROTEIN_POSTER: Option<Asset> = option_asset!("/assets/home/gfp-viewer.png");
const PROTEIN_CANVAS: &str = "home-protein-canvas";
#[cfg(target_arch = "wasm32")]
const ROTATION_SPEED: f32 = 12.0;

const PRIMARY_ACTION: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-md border border-[#4b96ff] bg-[#216be0] px-5 text-[13px] font-semibold text-white no-underline shadow-[0_4px_20px_#3082ff20] transition-colors hover:bg-[#296fe8] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff] max-[360px]:px-3";
const SECONDARY_ACTION: &str = "inline-flex min-h-11 items-center justify-center gap-2 rounded-md border border-[#3b506c] bg-[#0b1829]/80 px-5 text-[13px] font-semibold text-[#e2eaf4] no-underline transition-colors hover:border-[#75b5ff] hover:bg-[#122640] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff] max-[360px]:px-3";
const TEXT_ACTION: &str = "inline-flex items-center gap-2 text-[13px] font-semibold text-[#7ab5ff] no-underline transition-colors hover:text-white focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff]";

#[derive(Clone, Copy, PartialEq)]
enum PreviewKind {
    Interaction,
    Viewer,
}

impl PreviewKind {
    fn title(self) -> &'static str {
        match self {
            Self::Interaction => "Protein-Ligand Interactions",
            Self::Viewer => "Molecular Viewer",
        }
    }
    fn image(self) -> Option<Asset> {
        match self {
            Self::Interaction => Some(INTERACTION_IMAGE),
            Self::Viewer => VIEWER_IMAGE,
        }
    }
}

#[component]
pub fn Home() -> Element {
    let mut preview = use_signal(|| None::<PreviewKind>);
    rsx! {
        Seo {
            title: "COSMol Studio — Browser-Native Rust Cheminformatics",
            description: "Explore browser-native molecular visualization and Rust cheminformatics. Convert formats, render structures, and create graphics with COSMolKit.",
            canonical: "https://tools.cosmol.org/",
        }
        main {
            class: "uu-backdrop overflow-x-clip pt-[90px] font-sans text-[#e8edf5] max-[640px]:pt-[88px]",
            id: "home-page",
            section {
                class: "mx-auto grid w-full max-w-6xl grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)] items-center gap-8 px-6 pb-8 pt-8 max-[900px]:grid-cols-1 max-[900px]:gap-4 max-[640px]:px-5 max-[640px]:pb-4 max-[640px]:pt-4",
                aria_labelledby: "home-title",
                div { class: "min-w-0 max-w-[510px]",
                    p { class: "mb-3 mt-0 flex items-center gap-2 text-[11px] font-bold text-[#77b9ff]",
                        span { class: "h-1.5 w-1.5 rounded-full bg-[#7de4bf]", aria_hidden: "true" }
                        "OPEN MOLECULAR SCIENCE"
                    }
                    h1 { id: "home-title", class: "m-0 text-[52px] leading-[1.1] font-extrabold text-white max-[1100px]:text-[46px] max-[640px]:text-[36px]",
                        "COSMol " span { class: "text-[#65a8ff]", "Studio" }
                    }
                    p { class: "mb-5 mt-4 text-[34px] leading-[1.2] font-bold text-[#eaf1fb] max-[640px]:mb-3 max-[640px]:mt-3 max-[640px]:text-[24px]",
                        "Explore. Visualize." br {} span { class: "text-[#78b5ff]", "Discover." }
                    }
                    p { class: "m-0 max-w-[410px] text-[15px] leading-7 text-[#b4c1d3] max-[640px]:text-[13px] max-[640px]:leading-[21px]",
                        "Molecular visualization, chemical analysis, and open scientific tools. All in one place."
                    }
                    div { class: "mt-7 flex flex-wrap items-center gap-3 max-[640px]:mt-5 max-[640px]:gap-2 max-[360px]:mt-4",
                        Link { class: PRIMARY_ACTION, to: Route::ToolDirectory {}, "Open tools", MdiIcon { size: 17, path: MDI_ARROW_RIGHT } }
                        a { class: SECONDARY_ACTION, href: "#featured-applications", "Explore examples" }
                    }
                    div { class: "mt-5 flex flex-wrap items-center gap-x-4 gap-y-2 text-[11px] text-[#99abc2] max-[640px]:mt-3 max-[640px]:gap-x-3",
                        for label in ["Free", "No installation", "No sign-up"] {
                            span { class: "inline-flex items-center gap-1.5",
                                span { class: "text-[#88d8b8]", MdiIcon { size: 13, path: MDI_CHECK } }
                                "{label}"
                            }
                        }
                    }
                }
                HomeProteinPreview {}
            }
            section { id: "featured-applications", class: "scroll-mt-24 border-t border-white/8 bg-[#071321]/45",
                div { class: "mx-auto max-w-6xl px-6 py-10 max-[640px]:px-5 max-[640px]:py-7",
                    SectionHeading { title: "Featured Applications", description: "Practical tools for molecular science workflows.", tools_link: true }
                    div { class: "mt-6 grid grid-cols-3 gap-5 max-[760px]:grid-cols-1",
                        FeaturedApplication { title: "Molecular Viewer", description: "A closer look at proteins, ligands, and binding pockets in 3D.", image: VIEWER_IMAGE, image_alt: VIEWER_IMAGE_ALT, preview_kind: Some(PreviewKind::Viewer), onpreview: move |kind| preview.set(Some(kind)) }
                        FeaturedApplication { title: "Molecular Utilities", description: "Convert formats, generate conformers, and calculate molecular properties.", image: Some(UTILITIES_IMAGE), image_alt: "Molecular format conversion workflow concept", onpreview: move |kind| preview.set(Some(kind)) }
                        FeaturedApplication { title: "Protein-Ligand Interactions", description: "Explore molecular contacts and the relationships behind binding.", image: Some(INTERACTION_IMAGE), image_alt: "Protein-ligand interaction diagram concept", preview_kind: Some(PreviewKind::Interaction), onpreview: move |kind| preview.set(Some(kind)) }
                    }
                }
            }
            section { id: "capabilities", class: "border-t border-white/8",
                div { class: "mx-auto max-w-6xl px-6 py-10 max-[640px]:px-5 max-[640px]:py-7",
                    SectionHeading { title: "Explore What You Can Do", description: "From a single structure to your next scientific insight.", tools_link: true }
                    div { class: "mt-6 grid grid-cols-3 gap-4 max-[900px]:grid-cols-2 max-[560px]:grid-cols-1",
                        Capability { title: "Protein Viewer", description: "PDB and mmCIF cartoons and molecular surfaces.", color: "#70b3ff", route: Some(Route::ProteinViewer {}),
                            DepictionCardIcon { class: "h-8 w-8", label: "Molecular viewer" }
                        }
                        Capability { title: "Format Converter", description: "SDF, SMILES, MOL2, PDB, mmCIF, and XYZ.", color: "#8cd6a9", route: Some(Route::FormatConverter {}),
                            FormatCardIcon { class: "h-8 w-8", label: "Format conversion" }
                        }
                        Capability { title: "SMILES to SVG", description: "Scalable molecular graphics for your next publication.", color: "#6baaff", route: Some(Route::SmilesToSvg {}),
                            DepictionCardIcon { class: "h-8 w-8", label: "Molecular depiction" }
                        }
                        Capability { title: "Molecular Properties", description: "Molecular weight, logP, TPSA, and more.", color: "#76c8de", route: Some(Route::MolecularProperties {}),
                            PropertiesCardIcon { class: "h-8 w-8", label: "Molecular properties" }
                        }
                        article { class: "flex min-h-[136px] gap-4 rounded-lg border border-[#25374c] bg-[#0c1a2b]/75 p-5",
                            div { class: "grid h-12 w-12 shrink-0 place-items-center rounded-md border border-[#b9a4ed]/25 bg-[#b9a4ed]/5 text-[#b9a4ed]", IdentifierCardIcon { class: "h-8 w-8", label: "Molecular identifiers" } }
                            div { class: "min-w-0",
                                h3 { class: "m-0 text-[13px] font-bold text-[#e6eef8]", "InChI & Canonicalization" }
                                p { class: "mb-3 mt-2 text-[12px] leading-5 text-[#98a9be]", "Consistent identifiers for molecular structures." }
                                div { class: "flex flex-wrap gap-x-4 gap-y-2",
                                    Link { class: "inline-flex items-center gap-1 text-[11px] font-semibold text-[#b9a4ed] no-underline hover:text-white", to: Route::InchiTool {}, "InChI", MdiIcon { size: 13, path: MDI_ARROW_RIGHT } }
                                    Link { class: "inline-flex items-center gap-1 text-[11px] font-semibold text-[#b9a4ed] no-underline hover:text-white", to: Route::SmilesCanonicalizer {}, "Canonical SMILES", MdiIcon { size: 13, path: MDI_ARROW_RIGHT } }
                                }
                            }
                        }
                        Capability { title: "Interaction Diagrams", description: "Protein-ligand contacts, made clear.", color: "#b9a4ed", preview_kind: Some(PreviewKind::Interaction), onpreview: move |kind| preview.set(Some(kind)),
                            ConformerCardIcon { class: "h-8 w-8", label: "Interaction network" }
                        }
                    }
                    div { class: "mt-5 flex flex-wrap items-center gap-x-3 gap-y-2 text-xs text-[#98a9be]",
                        span { class: "text-[#b9a4ed]", CanonicalCardIcon { class: "h-5 w-5", label: "Generate coordinates" } }
                        "Starting from SMILES?"
                        Link { class: TEXT_ACTION, to: Route::ConformerGenerator {}, "Generate a 3D conformer", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                    }
                }
            }
            section { id: "about", class: "scroll-mt-24 border-t border-white/8 bg-[#071321]/45",
                div { class: "mx-auto max-w-6xl px-6 py-10 max-[640px]:px-5 max-[640px]:py-7",
                    SectionHeading { title: "Why COSMol Studio", description: "Built for researchers, educators, and the molecular science community." }
                    div { class: "mt-6 grid grid-cols-3 gap-8 max-[640px]:grid-cols-1 max-[640px]:gap-6",
                        for (icon, title, description, color) in [
                            (MDI_LAPTOP, "Browser-native & private", "No installation required. Molecular data stays in your browser, with no account or upload needed.", "#74b4ff"),
                            (MDI_IMAGE_OUTLINE, "Publication-ready output", "Create clean molecular graphics and export scalable SVG for your slides, figures, and papers.", "#89d8b5"),
                            (MDI_GITHUB, "Open-source foundation", "Built on reusable Rust cheminformatics and visualization components. Open to inspect, extend, and improve.", "#bea8ed"),
                        ] {
                            article { class: "border-l border-[#314761] pl-5",
                                span { style: "color: {color}", MdiIcon { size: 30, path: icon } }
                                h3 { class: "mb-2 mt-4 text-[15px] font-bold text-[#edf3fa]", "{title}" }
                                p { class: "m-0 max-w-[310px] text-[13px] leading-6 text-[#9eafc4]", "{description}" }
                            }
                        }
                    }
                }
            }
            section { id: "ecosystem", class: "scroll-mt-24 border-t border-white/8",
                div { class: "mx-auto max-w-6xl px-6 py-10 max-[640px]:px-5 max-[640px]:py-7",
                    SectionHeading { title: "Build With the Ecosystem", description: "One open-source stack. From molecular data to discovery." }
                    div { class: "mt-6 grid grid-cols-3 gap-5 max-[760px]:grid-cols-1",
                        EcosystemProject { name: "COSMolKit", role: "Chemistry engine", description: "Rust cheminformatics: molecular formats, coordinates, descriptors, and molecular operations.", repository: "https://github.com/cosmol-studio/COSMolKit", docs: "https://kit.cosmol.org/", color: "#8cd6a9",
                            FormatCardIcon { class: "h-8 w-8", label: "COSMolKit chemistry engine" }
                        }
                        EcosystemProject { name: "COSMol Viewer", role: "3D visualization", description: "Interactive molecular and structural biology visualization, powered by Rust and WebAssembly.", repository: "https://github.com/cosmol-studio/COSMol-viewer", docs: "https://cosmol-studio.github.io/COSMol-viewer/", color: "#72bddb",
                            DepictionCardIcon { class: "h-8 w-8", label: "COSMol Viewer" }
                        }
                        EcosystemProject { name: "COSMol Studio Apps", role: "Online applications", description: "Browser-native tools that bring the ecosystem together for real-world scientific workflows.", repository: "https://github.com/cosmol-studio/cosmolkit-tools-web", color: "#baa1ea",
                            PropertiesCardIcon { class: "h-8 w-8", label: "COSMol Studio applications" }
                        }
                    }
                    div { class: "mt-5 flex flex-wrap items-center justify-between gap-3 text-xs text-[#8194ae]",
                        span { "Browser-native science. Built on COSMolKit." }
                        Link { class: TEXT_ACTION, to: Route::Ecosystem {}, "Meet the ecosystem", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                    }
                }
            }
            section { class: "border-y border-[#284462] bg-[#102540]/80",
                div { class: "mx-auto flex max-w-6xl items-center justify-between gap-8 px-6 py-8 max-[900px]:flex-col max-[900px]:items-start max-[900px]:gap-5 max-[640px]:px-5",
                    div { class: "flex items-start gap-4",
                        span { class: "grid h-12 w-12 shrink-0 place-items-center rounded-full border border-[#4b96ff]/30 bg-[#4b96ff]/10 text-[#8dc0ff] max-[640px]:hidden", MdiIcon { size: 24, path: MDI_MESSAGE_TEXT_OUTLINE } }
                        div {
                            h2 { class: "m-0 text-xl font-bold text-white", "Help Shape COSMol Studio" }
                            p { class: "mb-0 mt-2 max-w-[430px] text-[13px] leading-5 text-[#adbed3]", "Your next idea could become everyone's next tool. Share feedback, request a feature, or start a conversation." }
                        }
                    }
                    div { class: "flex shrink-0 flex-wrap gap-3 max-[640px]:gap-2",
                        a { class: PRIMARY_ACTION, href: "https://github.com/cosmol-studio/cosmolkit-tools-web/issues/new?title=Feedback%3A%20", target: "_blank", rel: "noreferrer", "Share feedback" }
                        a { class: SECONDARY_ACTION, href: "https://github.com/cosmol-studio/cosmolkit-tools-web/issues/new?title=Tool%20request%3A%20", target: "_blank", rel: "noreferrer", "Request a tool" }
                        a { class: "inline-flex min-h-11 items-center gap-1 px-1 text-xs font-semibold text-[#a8c8ec] no-underline hover:text-white", href: "mailto:wjt@cosmol.org", "Contact us", MdiIcon { size: 13, path: MDI_OPEN_IN_NEW } }
                    }
                }
            }
            div { class: "mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-6 px-6 py-9 max-[640px]:px-5",
                div {
                    Link { class: "text-xl font-extrabold text-white no-underline", to: Route::Home {}, "COSMol " span { class: "text-[#65a8ff]", "Studio" } }
                    p { class: "mb-0 mt-2 text-xs text-[#91a4bd]", "Open molecular tools, visualization, and scientific computing." }
                }
                nav { class: "flex flex-wrap items-center gap-x-6 gap-y-3 text-xs font-semibold text-[#9eafc4]", aria_label: "Home footer",
                    Link { class: "no-underline hover:text-white", to: Route::ToolDirectory {}, "Tools" }
                    a { class: "no-underline hover:text-white", href: "#ecosystem", "Developers" }
                    a { class: "no-underline hover:text-white", href: "https://kit.cosmol.org/", target: "_blank", rel: "noreferrer", "Documentation" }
                    a { class: "no-underline hover:text-white", href: "#about", "About" }
                    a { class: "inline-flex items-center gap-2 no-underline hover:text-white", href: "https://github.com/cosmol-studio", target: "_blank", rel: "noreferrer", MdiIcon { size: 18, path: MDI_GITHUB }, "GitHub" }
                }
            }
        }
        if let Some(kind) = preview() { PreviewDialog { kind, onclose: move |_| preview.set(None) } }
    }
}

#[cfg(target_arch = "wasm32")]
fn home_protein_scene(auto_rotate: bool) -> Result<cosmol_viewer::Scene, String> {
    use cosmol_viewer::{Cartoon, Scene, Surface};
    use cosmolkit::Protein;

    use super::protein_viewer::{GFP_ORIENTATION, GFP_PDB, complete_backbone, set_flat_lighting};

    let protein = Protein::from_pdb(GFP_PDB).map_err(|error| error.to_string())?;
    let mut surface = Surface::default()
        .color("#729fdd")
        .opacity(0.17)
        .roughness(0.92);
    surface.grid_spacing = 1.15;
    let ribbon = Cartoon::default()
        .color("#77d8d5")
        .silhouettes("#173554", 1.3);
    let mut scene = Scene::new();
    scene
        .add((complete_backbone(&protein), ribbon))
        .and_then(|()| scene.add((&protein, surface)))
        .and_then(|()| scene.recenter_on(&protein))
        .map_err(|error| error.to_string())?;
    let [azimuth, elevation, roll] = GFP_ORIENTATION;
    scene.set_camera_view(azimuth, elevation, roll, 105.0, [0.0, 1.4, 0.0], 32.0);
    set_flat_lighting(&mut scene);
    scene.set_transparent_background(true);
    scene.set_zoom_disabled(true);
    scene.set_auto_rotate(auto_rotate, ROTATION_SPEED);
    Ok(scene)
}

#[component]
fn HomeProteinPreview() -> Element {
    #[cfg(target_arch = "wasm32")]
    let mut live = use_signal(|| None::<crate::component::Viewer>);
    #[cfg(target_arch = "wasm32")]
    let ready = live.read().is_some();
    #[cfg(not(target_arch = "wasm32"))]
    let ready = false;

    rsx! {
        figure { class: "m-0 min-w-0",
            div { class: "relative aspect-[15/11] w-full overflow-hidden",
                canvas {
                    id: PROTEIN_CANVAS,
                    class: if ready { "absolute inset-0 h-full w-full cursor-grab touch-none active:cursor-grabbing" } else { "invisible absolute inset-0 h-full w-full" },
                    aria_label: "Interactive 3D structure of green fluorescent protein with a flat-lit teal ribbon, dark outlines and a translucent surface. Drag to rotate.",
                    onmounted: move |_| {
                        #[cfg(target_arch = "wasm32")]
                        spawn(async move {
                            use crate::component::Viewer;
                            let result = async {
                                let reduce_motion = web_sys::window()
                                    .and_then(|window| window.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
                                    .is_some_and(|query| query.matches());
                                let scene = home_protein_scene(!reduce_motion)?;
                                let viewer = Viewer::for_canvas(PROTEIN_CANVAS)?;
                                viewer.render_scene(scene).await?;
                                Ok::<_, String>(viewer)
                            }.await;
                            match result {
                                Ok(preview) => live.set(Some(preview)),
                                Err(error) => web_sys::console::warn_1(&error.into()),
                            }
                        });
                    },
                }
                // Keep the offscreen render visible while WebGL starts or is unavailable.
                if let Some(poster) = PROTEIN_POSTER.filter(|_| !ready) {
                    img { src: poster, alt: "Green fluorescent protein with a flat-lit teal ribbon, dark outlines and a translucent surface", width: 1200, height: 880, fetchpriority: "high", class: "pointer-events-none absolute inset-0 h-full w-full object-contain" }
                }
            }
        }
    }
}

#[component]
fn SectionHeading(
    title: String,
    description: String,
    #[props(default)] tools_link: bool,
) -> Element {
    rsx! {
        div { class: "flex items-end justify-between gap-4 max-[560px]:items-start",
            div {
                h2 { class: "m-0 text-[23px] leading-tight font-bold text-[#f1f5fb] max-[640px]:text-[21px]", "{title}" }
                p { class: "mb-0 mt-2 text-[13px] leading-6 text-[#9eafc4]", "{description}" }
            }
            if tools_link {
                Link { class: "mb-1 inline-flex shrink-0 items-center gap-1.5 text-xs font-semibold text-[#7ab5ff] no-underline hover:text-white max-[560px]:mt-1", to: Route::ToolDirectory {}, aria_label: "View all tools",
                    span { class: "max-[560px]:hidden", "View all tools" }
                    span { class: "hidden max-[560px]:inline max-[360px]:hidden", "All tools" }
                    MdiIcon { size: 15, path: MDI_ARROW_RIGHT }
                }
            }
        }
    }
}

#[component]
fn FeaturedApplication(
    title: String,
    description: String,
    #[props(!optional)] image: Option<Asset>,
    image_alt: String,
    #[props(default)] preview_kind: Option<PreviewKind>,
    onpreview: EventHandler<PreviewKind>,
) -> Element {
    let badge = match preview_kind {
        Some(PreviewKind::Viewer) => "Viewer render",
        Some(PreviewKind::Interaction) => "Coming soon",
        None => "Available now",
    };
    rsx! {
        article { class: "group flex min-w-0 flex-col overflow-hidden rounded-lg border border-[#2a3d55] bg-[#0c1a2b]/85 p-3 transition-colors hover:border-[#4d729e]",
            div { class: "relative aspect-[3/2] overflow-hidden rounded-[4px] bg-[#071426]",
                if let Some(image) = image {
                    img { src: image, alt: image_alt, width: 1536, height: 1024, loading: "lazy", class: "block aspect-[3/2] w-full object-contain transition-transform duration-500 group-hover:scale-[1.025] motion-reduce:transform-none" }
                }
            }
            div { class: "flex flex-1 flex-col px-1 pb-1 pt-4",
                span { class: if preview_kind.is_some() { "mb-2.5 self-start rounded-[4px] border border-[#c1aff0]/30 bg-[#20203c]/95 px-2 py-1 text-[10px] font-bold text-[#d0bdf6]" } else { "mb-2.5 self-start rounded-[4px] border border-[#8de4be]/40 bg-[#133529]/95 px-2 py-1 text-[10px] font-bold text-[#a0edc8]" },
                    "{badge}"
                }
                h3 { class: "m-0 text-[16px] font-bold text-[#f0f5fb]", "{title}" }
                p { class: "mb-5 mt-2 text-[13px] leading-6 text-[#a7b7ca]", "{description}" }
                if let Some(kind) = preview_kind {
                    button { r#type: "button", class: "mt-auto flex min-h-10 w-full items-center justify-center gap-2 rounded-[5px] border border-[#416189] bg-transparent text-xs font-semibold text-[#c7dbf4] transition-colors hover:border-[#7ab5ff] hover:bg-[#173151] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff]", onclick: move |_| onpreview.call(kind), aria_label: "Preview {title}", "View preview", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                } else {
                    Link { class: "mt-auto flex min-h-10 w-full items-center justify-center gap-2 rounded-[5px] border border-[#416189] bg-transparent text-xs font-semibold text-[#c7dbf4] no-underline transition-colors hover:border-[#7ab5ff] hover:bg-[#173151] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff]", to: Route::ToolDirectory {}, "Open tools", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                }
            }
        }
    }
}

#[component]
fn Capability(
    title: String,
    description: String,
    color: String,
    #[props(default)] route: Option<Route>,
    #[props(default)] preview_kind: Option<PreviewKind>,
    #[props(default)] onpreview: EventHandler<PreviewKind>,
    children: Element,
) -> Element {
    let content = rsx! {
        div { class: "grid h-12 w-12 shrink-0 place-items-center rounded-md border bg-white/[0.02]", style: "color: {color}; border-color: {color}40", {children} }
        div { class: "min-w-0 flex-1",
            div { class: "flex flex-wrap items-center gap-2",
                h3 { class: "m-0 text-[13px] font-bold text-[#e6eef8]", "{title}" }
                if preview_kind.is_some() { span { class: "text-[9px] font-medium text-[#a99ac9]", "PREVIEW" } }
            }
            p { class: "mb-0 mt-2 text-[12px] leading-5 text-[#98a9be]", "{description}" }
        }
        span { class: "self-end text-[#6a9acd] transition-transform group-hover:translate-x-0.5 motion-reduce:transform-none", MdiIcon { size: 17, path: MDI_ARROW_RIGHT } }
    };
    let class = "group flex min-h-[136px] gap-4 rounded-lg border border-[#25374c] bg-[#0c1a2b]/75 p-5 text-left no-underline transition-colors hover:border-[#52759d] hover:bg-[#102239] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#8ec5ff]";
    if let Some(route) = route {
        rsx! { Link { class, to: route, {content} } }
    } else {
        rsx! { button { r#type: "button", class, onclick: move |_| { if let Some(kind) = preview_kind { onpreview.call(kind); } }, aria_label: "Preview {title}", {content} } }
    }
}

#[component]
fn EcosystemProject(
    name: String,
    role: String,
    description: String,
    repository: String,
    #[props(default)] docs: Option<String>,
    color: String,
    children: Element,
) -> Element {
    rsx! {
        article { class: "flex flex-col rounded-lg border border-[#253b54] bg-[#0c1a2b]/70 p-5",
            div { class: "flex items-center gap-3",
                div { class: "grid h-12 w-12 shrink-0 place-items-center rounded-md border bg-white/[0.02]", style: "color: {color}; border-color: {color}40", {children} }
                div {
                    h3 { class: "m-0 text-[14px] font-bold text-[#edf3fa]", "{name}" }
                    span { class: "mt-1 block text-xs text-[#9eafc4]", "{role}" }
                }
            }
            p { class: "mb-5 mt-4 text-[13px] leading-6 text-[#9eafc4]", "{description}" }
            div { class: "mt-auto flex flex-wrap items-center justify-between gap-3 border-t border-white/5 pt-4",
                a { class: "inline-flex items-center gap-1.5 text-[11px] font-semibold text-[#7ab5ff] no-underline hover:text-white", href: repository, target: "_blank", rel: "noreferrer", "View repository", MdiIcon { size: 12, path: MDI_OPEN_IN_NEW } }
                if let Some(docs) = docs {
                    a { class: "inline-flex items-center gap-1.5 text-[11px] font-semibold text-[#7ab5ff] no-underline hover:text-white", href: docs, target: "_blank", rel: "noreferrer", "View docs", MdiIcon { size: 12, path: MDI_OPEN_IN_NEW } }
                } else {
                    Link { class: "inline-flex items-center gap-1.5 text-[11px] font-semibold text-[#7ab5ff] no-underline hover:text-white", to: Route::ToolDirectory {}, "Browse apps", MdiIcon { size: 12, path: MDI_ARROW_RIGHT } }
                }
            }
        }
    }
}

fn set_preview_dialog_open(open: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(dialog) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("home-preview-dialog"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlDialogElement>().ok())
        {
            if open {
                let _ = dialog.show_modal();
            } else {
                dialog.close();
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = open;
}

#[component]
fn PreviewDialog(kind: PreviewKind, onclose: EventHandler<()>) -> Element {
    let (label, image_alt, description) = match kind {
        PreviewKind::Viewer => (
            "VIEWER RENDER",
            VIEWER_IMAGE_ALT,
            "Human hemoglobin (PDB 4HHB), rendered with flat lighting and a different color for each protein chain.",
        ),
        PreviewKind::Interaction => (
            "CONCEPT PREVIEW",
            "Illustrative concept for Protein-Ligand Interactions",
            "Illustrative concept, not calculated molecular data. The standalone application is coming soon.",
        ),
    };
    let close = move || {
        set_preview_dialog_open(false);
        onclose.call(());
    };
    rsx! {
        dialog {
            id: "home-preview-dialog",
            class: "fixed inset-0 m-auto max-h-[90svh] w-[min(820px,calc(100%-32px))] max-w-none overflow-y-auto rounded-lg border border-[#406187] bg-[#0c1a2b] p-0 text-[#e8edf5] shadow-[0_30px_100px_#00000080] backdrop:bg-[#020914]/85 backdrop:backdrop-blur-sm",
            aria_labelledby: "home-preview-title", aria_describedby: "home-preview-description",
            onmounted: move |_| set_preview_dialog_open(true),
            oncancel: move |event| { event.prevent_default(); close(); },
            onclick: move |_| close(),
            div { onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-4 px-5 py-4",
                    div {
                        span { class: "text-[10px] font-bold text-[#baa1ea]", "{label}" }
                        h2 { id: "home-preview-title", class: "mb-0 mt-1 text-lg font-bold text-white", "{kind.title()}" }
                    }
                    button { r#type: "button", autofocus: true, title: "Close preview", aria_label: "Close preview", class: "grid h-10 w-10 shrink-0 place-items-center rounded-md border border-[#3b506c] bg-transparent text-[#b9cde6] hover:bg-[#203956] focus-visible:outline-2 focus-visible:outline-[#8ec5ff]", onclick: move |_| close(), MdiIcon { size: 20, path: MDI_CLOSE } }
                }
                if let Some(image) = kind.image() {
                    img { src: image, alt: image_alt, width: 1536, height: 1024, class: "block aspect-[3/2] max-h-[58svh] w-full object-contain bg-[#071426]" }
                }
                div { class: "flex flex-wrap items-center justify-between gap-4 p-5",
                    p { id: "home-preview-description", class: "m-0 max-w-[430px] text-xs leading-5 text-[#a9b9ce]", "{description}" }
                    if kind == PreviewKind::Viewer {
                        Link { class: TEXT_ACTION, to: Route::ProteinViewer {}, onclick: move |_| close(), "Open Protein Viewer", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                    } else {
                        Link { class: TEXT_ACTION, to: Route::SmilesToSvg {}, onclick: move |_| close(), "Try 2D depiction", MdiIcon { size: 15, path: MDI_ARROW_RIGHT } }
                    }
                }
            }
        }
    }
}
