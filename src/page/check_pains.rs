use cosmolkit::{Molecule, PainsMatch};
use dioxus::prelude::*;

use crate::component::Seo;

const DEFAULT_SMILES: &str = "O=C(C=Cc1ccc(O)cc1)c2ccc(O)cc2";
const MAX_INPUT_LENGTH: usize = 4096;
const EXAMPLES: [(&str, &str); 4] = [
    ("Curcumin fragment", DEFAULT_SMILES),
    ("Caffeine", "Cn1c(=O)c2c(ncn2C)n(C)c1=O"),
    ("Aspirin", "CC(=O)Oc1ccccc1C(=O)O"),
    ("Rhodanine", "O=C1CSC(=S)N1"),
];

#[derive(Clone, PartialEq)]
struct Screening {
    url: String,
    atom_count: usize,
    bond_count: usize,
    matches: Vec<PainsMatch>,
}

fn screen_smiles(smiles: &str) -> Result<Screening, String> {
    let smiles = smiles.trim();
    if smiles.is_empty() {
        return Err("Enter a SMILES string to screen.".to_string());
    }
    if smiles.len() > MAX_INPUT_LENGTH {
        return Err(format!(
            "SMILES input is too long (maximum {MAX_INPUT_LENGTH} characters)."
        ));
    }
    let molecule = Molecule::from_smiles(smiles)
        .map_err(|error| format!("Could not parse this SMILES: {error}"))?;
    let matches = molecule
        .pains_matches()
        .map_err(|error| format!("Could not complete PAINS screening: {error}"))?;
    let svg = molecule
        .to_svg(720, 480)
        .map_err(|error| format!("Could not draw this molecule: {error}"))?;
    Ok(Screening {
        url: svg_data_url(&svg),
        atom_count: molecule.num_atoms(),
        bond_count: molecule.num_bonds(),
        matches,
    })
}

fn svg_data_url(svg: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(svg.len() * 2);
    encoded.push_str("data:image/svg+xml;charset=utf-8,");
    for byte in svg.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push('%');
            encoded.push(HEX[(byte >> 4) as usize] as char);
            encoded.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    encoded
}

#[component]
pub fn CheckPains() -> Element {
    let mut smiles = use_signal(|| DEFAULT_SMILES.to_string());
    let mut screening = use_signal(|| Some(screen_smiles(DEFAULT_SMILES)));
    let result = screening.read();
    let cosmolkit_version = super::cosmolkit_display_version();

    rsx! {
        Seo {
            title: "Check PAINS — Screen SMILES for PAINS Alerts | COSMolKit",
            description: "Screen SMILES for PAINS A, B and C alerts with COSMolKit's Rust cheminformatics tools. See matched rules and atom indices in your browser.",
            canonical: "https://tools.cosmol.org/check-pains",
        }
        div { class: "min-h-screen uu-backdrop m-0 pt-[74px]",
            main { class: "mx-auto w-full max-w-6xl px-0 py-5 font-sans text-[#e8edf5] max-[800px]:px-3.5 max-[800px]:pb-[30px]",
                section {
                    div { class: "mb-6",
                        Link { class: "text-[13px] font-semibold text-[#7ab5ff] no-underline hover:text-[#b4d6ff]", to: crate::route::Route::ToolDirectory {}, "Back to tools" }
                        h1 { class: "mb-1.5 mt-2.5 text-[32px] leading-[1.2] font-bold text-slate-50 max-[800px]:text-[27px]", "Check PAINS" }
                        p { class: "m-0 max-w-[680px] text-[15px] leading-[1.6] text-[#9caabd]", "Screen a SMILES structure for pan-assay interference patterns in the PAINS A, B and C catalogs." }
                    }

                    div { class: "grid min-h-[650px] grid-cols-[340px_minmax(0,1fr)] overflow-hidden rounded-lg border border-[#213147] bg-[#0c1727] shadow-[0_20px_55px_rgba(0,0,0,0.24)] max-[800px]:grid-cols-1",
                        aside { class: "border-r border-[#213147] bg-[#0a1524] p-6 max-[800px]:border-b max-[800px]:border-r-0 max-[480px]:p-[18px]",
                            div { class: "mb-6",
                                div { class: "flex items-center justify-between",
                                    label { class: "mb-[9px] block text-[13px] font-bold text-[#dce5f0]", r#for: "pains-smiles-input", "SMILES" }
                                    span { class: "text-[11px] text-[#6f8095]", "{smiles().len()} / {MAX_INPUT_LENGTH}" }
                                }
                                textarea { id: "pains-smiles-input", class: "block min-h-[150px] w-full resize-y rounded-md border border-[#2a3b52] bg-[#07111f] px-3.5 py-[13px] font-mono text-[13px] leading-[1.65] text-[#eaf1fa] outline-none hover:border-[#438ee9] focus:border-[#438ee9] focus:ring-[3px] focus:ring-[#3082ff1f]", value: "{smiles}", maxlength: MAX_INPUT_LENGTH, spellcheck: false,
                                    oninput: move |event| {
                                        smiles.set(event.value());
                                        screening.set(None);
                                    }
                                }
                            }
                            div { class: "mb-6",
                                label { class: "mb-[9px] block text-[13px] font-bold text-[#dce5f0]", "Examples" }
                                div { class: "flex flex-wrap gap-[7px]",
                                    for (name, value) in EXAMPLES {
                                        button { r#type: "button", class: "cursor-pointer rounded-[5px] border border-[#2b3d54] bg-[#101e30] px-[9px] py-1.5 text-xs text-[#adbbcc] hover:border-[#438ee9] hover:text-[#eaf3ff]",
                                            onclick: move |_| {
                                                smiles.set(value.to_string());
                                                screening.set(Some(screen_smiles(value)));
                                            },
                                            "{name}"
                                        }
                                    }
                                }
                            }
                            button { r#type: "button", class: "h-[42px] w-full cursor-pointer rounded-md border border-[#398cf6] bg-[#267de8] text-[13px] font-bold text-white hover:bg-[#358bf3]", onclick: move |_| screening.set(Some(screen_smiles(&smiles()))), "Check PAINS" }
                            p { class: "mb-0 mt-[13px] text-center text-[11px] leading-5 text-[#718299]", "Runs locally in your browser with COSMolKit {cosmolkit_version}." }
                        }

                        section { class: "flex min-w-0 flex-col bg-[#111c2c]",
                            div { class: "flex min-h-16 items-center justify-between gap-5 border-b border-[#213147] px-[18px] py-3",
                                div {
                                    h2 { class: "mb-[3px] mt-0 text-sm font-bold text-[#eef4fb]", "Molecule preview" }
                                    if let Some(Ok(molecule)) = &*result {
                                        span { class: "text-[11px] text-[#718299]", "{molecule.atom_count} atoms  /  {molecule.bond_count} bonds" }
                                    }
                                }
                            }
                            if let Some(Ok(molecule)) = &*result {
                                div { id: "pains-results", class: "border-b border-[#213147] px-5 py-4",
                                    if molecule.matches.is_empty() {
                                        p { role: "status", class: "m-0 text-sm font-bold text-[#8ee0c4]", "No PAINS matches" }
                                    } else {
                                        p { role: "status", class: "m-0 text-sm font-bold text-[#ead69d]",
                                            if molecule.matches.len() == 1 {
                                                "1 PAINS match"
                                            } else {
                                                "{molecule.matches.len()} PAINS matches"
                                            }
                                        }
                                        ul { class: "mb-0 mt-3 space-y-2 p-0",
                                            for hit in &molecule.matches {
                                                li { class: "list-none rounded-md border border-[#30435b] px-3 py-2 text-xs leading-5 text-[#b9c8da]",
                                                    p { class: "m-0 break-all font-mono font-semibold text-[#eef4fb]", "{hit.name()}" }
                                                    p { class: "m-0",
                                                        "PAINS {hit.family():?}, atom indices (0-based) "
                                                        {hit.atom_mapping().iter().map(usize::to_string).collect::<Vec<_>>().join(", ")}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { id: "pains-preview-stage", class: "grid min-h-[500px] flex-1 place-items-center bg-[#e9eef4] p-6 max-[800px]:min-h-[420px] max-[800px]:p-3",
                                match &*result {
                                    Some(Ok(molecule)) => rsx! {
                                        div { class: "grid h-full min-h-[440px] w-full place-items-center overflow-hidden border border-[#d5dde7] bg-white max-[800px]:min-h-[360px]",
                                            img { class: "block h-full max-h-full w-full object-contain", src: molecule.url.clone(), alt: "Molecule prepared for PAINS screening" }
                                        }
                                    },
                                    Some(Err(error)) => rsx! {
                                        div { role: "alert", class: "max-w-[460px] text-center",
                                            h3 { class: "mb-2 mt-0 text-base font-bold text-[#172234]", "Unable to screen" }
                                            p { class: "m-0 text-[13px] leading-6 text-[#68778a]", "{error}" }
                                        }
                                    },
                                    None => rsx! {
                                        p { class: "m-0 text-center text-sm text-[#52647a]", "Run the check to see results for the current SMILES." }
                                    },
                                }
                            }
                        }
                    }
                }

                section { class: "mt-10 border-t border-white/8 pt-8",
                    h2 { class: "mb-2 mt-2 text-xl font-bold text-white", "How PAINS screening works" }
                    p { class: "m-0 max-w-[700px] text-sm leading-6 text-[#9caabd]", "COSMolKit evaluates PAINS SMARTS rules against the molecular graph. Each result lists the rule, its catalog family, and the target atom indices for its first match." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caffeine_has_no_pains_matches_and_renders_svg() {
        let result = screen_smiles(EXAMPLES[1].1).unwrap();
        assert!(result.matches.is_empty());
        assert!(result.url.starts_with("data:image/svg+xml"));
    }

    #[test]
    fn rhodanine_matches_a_family_b_rule() {
        let result = screen_smiles(EXAMPLES[3].1).unwrap();
        assert_eq!(result.matches.len(), 1);
        let hit = &result.matches[0];
        assert_eq!(hit.family(), cosmolkit::PainsFamily::B);
        assert_eq!(hit.name(), "rhod_sat_A(33)");
        assert!(
            hit.atom_mapping()
                .iter()
                .all(|&index| index < result.atom_count)
        );
    }

    #[test]
    fn screening_rejects_invalid_smiles() {
        assert!(screen_smiles("C(").is_err());
    }
}
