use cosmolkit::{BioStructure, MolBlockWriteParams, Molecule, SdfFormat};
use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;

use super::conversion_routes::ConversionSlug;
use crate::component::{
    MdiIcon, Seo, ToastManager,
    icon::{MDI_CHEVRON_DOWN, MDI_OPEN_IN_NEW},
};

const MAX_INPUT_LENGTH: usize = 2_000_000;
const DEFAULT_SMILES: &str = "CC(=O)Oc1ccccc1C(=O)O";

fn imported_format(
    name: &str,
    size: u64,
    current: InputFormat,
) -> Result<InputFormat, &'static str> {
    if size > MAX_INPUT_LENGTH as u64 {
        return Err("File is too large (maximum 2 MB of text).");
    }
    let extension = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase());
    match extension.as_deref() {
        Some("smi" | "smiles") => Ok(InputFormat::Smiles),
        Some("mol") => Ok(InputFormat::Mol),
        Some("sdf") => Ok(InputFormat::Sdf),
        Some("mol2") => Ok(InputFormat::Mol2),
        Some("pdb" | "ent") => Ok(InputFormat::Pdb),
        Some("cif" | "mmcif") => Ok(InputFormat::Mmcif),
        Some("xyz") => Ok(InputFormat::Xyz),
        Some("txt") | None => Ok(current),
        _ => Err("Unsupported file type. Choose a molecular file or plain text."),
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct FormatConverterPreset {
    title: String,
    description: String,
    pub(crate) canonical: String,
    heading: String,
    intro: String,
    input_slug: String,
    input: String,
    pub(crate) output: String,
}

impl FormatConverterPreset {
    pub(crate) fn new(
        title: &str,
        description: &str,
        canonical: &str,
        heading: &str,
        intro: &str,
        input: &str,
        output: &str,
    ) -> Self {
        Self {
            title: title.to_string(),
            description: description.to_string(),
            canonical: canonical.to_string(),
            heading: heading.to_string(),
            intro: intro.to_string(),
            input_slug: input.to_string(),
            input: input.to_string(),
            output: output.to_string(),
        }
    }

    pub(crate) fn general() -> Self {
        Self::new(
            "Molecular Format Converter — SDF, SMILES, MOL2, PDB | COSMolKit",
            "Convert SMILES, SDF, MOL, MOL2, PDB, mmCIF, XYZ, and SVG online with COSMolKit's Rust cheminformatics core. Files stay in your browser.",
            "https://tools.cosmol.org/format-converter",
            "Molecular format converter",
            "Convert between SMILES, SDF, MOL, MOL2, PDB, mmCIF, XYZ, and SVG locally while preserving the chemical graph and available coordinates.",
            "smiles",
            "sdf-v2000",
        )
    }

    pub(crate) fn with_input_slug(mut self, input_slug: &str) -> Self {
        self.input_slug = input_slug.to_string();
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputFormat {
    Smiles,
    Mol,
    Sdf,
    Mol2,
    Pdb,
    Mmcif,
    Xyz,
}

impl InputFormat {
    const ALL: [Self; 7] = [
        Self::Smiles,
        Self::Mol,
        Self::Sdf,
        Self::Mol2,
        Self::Pdb,
        Self::Mmcif,
        Self::Xyz,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Smiles => "smiles",
            Self::Mol => "mol",
            Self::Sdf => "sdf",
            Self::Mol2 => "mol2",
            Self::Pdb => "pdb",
            Self::Mmcif => "mmcif",
            Self::Xyz => "xyz",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Smiles => "SMILES",
            Self::Mol => "MOL",
            Self::Sdf => "SDF",
            Self::Mol2 => "Tripos MOL2",
            Self::Pdb => "PDB",
            Self::Mmcif => "mmCIF",
            Self::Xyz => "XYZ",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Self::Smiles => "Line notation",
            Self::Mol => "V2000 or V3000 molfile",
            Self::Sdf => "V2000 or V3000 record",
            Self::Mol2 => "Tripos structure",
            Self::Pdb => "Protein Data Bank",
            Self::Mmcif => "PDBx/mmCIF",
            Self::Xyz => "Coordinates only",
        }
    }

    fn from_id(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|format| format.id() == value)
            .unwrap_or(Self::Smiles)
    }

    fn source_slug(self) -> &'static str {
        match self {
            Self::Smiles => "smiles",
            Self::Mol => "mol",
            Self::Sdf => "sdf",
            Self::Mol2 => "mol2",
            Self::Pdb => "pdb",
            Self::Mmcif => "mmcif",
            Self::Xyz => "xyz",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
    Smiles,
    MolV2000,
    MolV3000,
    SdfV2000,
    SdfV3000,
    Pdb,
    Svg,
}

impl OutputFormat {
    const ALL: [Self; 7] = [
        Self::Smiles,
        Self::MolV2000,
        Self::MolV3000,
        Self::SdfV2000,
        Self::SdfV3000,
        Self::Pdb,
        Self::Svg,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Smiles => "smiles",
            Self::MolV2000 => "mol-v2000",
            Self::MolV3000 => "mol-v3000",
            Self::SdfV2000 => "sdf-v2000",
            Self::SdfV3000 => "sdf-v3000",
            Self::Pdb => "pdb",
            Self::Svg => "svg",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Smiles => "SMILES",
            Self::MolV2000 => "MOL V2000",
            Self::MolV3000 => "MOL V3000",
            Self::SdfV2000 => "SDF V2000",
            Self::SdfV3000 => "SDF V3000",
            Self::Pdb => "PDB",
            Self::Svg => "SVG depiction",
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Smiles => "smi",
            Self::MolV2000 | Self::MolV3000 => "mol",
            Self::SdfV2000 | Self::SdfV3000 => "sdf",
            Self::Pdb => "pdb",
            Self::Svg => "svg",
        }
    }

    fn mime(self) -> &'static str {
        match self {
            Self::Smiles => "chemical/x-daylight-smiles",
            Self::MolV2000 | Self::MolV3000 => "chemical/x-mdl-molfile",
            Self::SdfV2000 | Self::SdfV3000 => "chemical/x-mdl-sdfile",
            Self::Pdb => "chemical/x-pdb",
            Self::Svg => "image/svg+xml",
        }
    }

    fn from_id(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|format| format.id() == value)
            .unwrap_or(Self::SdfV2000)
    }

    fn as_input(self) -> Option<InputFormat> {
        match self {
            Self::Smiles => Some(InputFormat::Smiles),
            Self::MolV2000 | Self::MolV3000 => Some(InputFormat::Mol),
            Self::SdfV2000 | Self::SdfV3000 => Some(InputFormat::Sdf),
            Self::Pdb => Some(InputFormat::Pdb),
            Self::Svg => None,
        }
    }

    fn input_slug(self) -> Option<&'static str> {
        match self {
            Self::Smiles => Some("smiles"),
            Self::MolV2000 | Self::MolV3000 => Some("mol"),
            Self::SdfV2000 | Self::SdfV3000 => Some("sdf"),
            Self::Pdb => Some("pdb"),
            Self::Svg => None,
        }
    }
}

#[derive(Clone, PartialEq)]
struct ConversionResult {
    content: String,
    download_url: String,
    atom_count: usize,
    bond_count: usize,
}

fn output_for_input(format: InputFormat) -> Option<OutputFormat> {
    match format {
        InputFormat::Smiles => Some(OutputFormat::Smiles),
        InputFormat::Mol => Some(OutputFormat::MolV2000),
        InputFormat::Sdf => Some(OutputFormat::SdfV2000),
        InputFormat::Pdb => Some(OutputFormat::Pdb),
        InputFormat::Mol2 | InputFormat::Mmcif | InputFormat::Xyz => None,
    }
}

fn parse_molecule(input: &str, format: InputFormat) -> Result<Molecule, String> {
    match format {
        InputFormat::Smiles => Molecule::from_smiles(input.trim())
            .map_err(|error| format!("Could not parse SMILES: {error}")),
        InputFormat::Mol => {
            Molecule::from_mol(input).map_err(|error| format!("Could not parse MOL: {error}"))
        }
        InputFormat::Sdf => {
            Molecule::from_sdf(input).map_err(|error| format!("Could not parse SDF: {error}"))
        }
        InputFormat::Mol2 => {
            Molecule::from_mol2(input).map_err(|error| format!("Could not parse MOL2: {error}"))
        }
        InputFormat::Pdb => BioStructure::from_pdb(input)
            .map_err(|error| format!("Could not parse PDB: {error}"))?
            .to_molecule()
            .map_err(|error| format!("Could not prepare PDB molecule: {error}")),
        InputFormat::Mmcif => BioStructure::from_mmcif(input)
            .map_err(|error| format!("Could not parse mmCIF: {error}"))?
            .to_molecule()
            .map_err(|error| format!("Could not prepare mmCIF molecule: {error}")),
        InputFormat::Xyz => {
            Molecule::from_xyz_block(input).map_err(|error| format!("Could not parse XYZ: {error}"))
        }
    }
}

fn write_molecule(molecule: &Molecule, format: OutputFormat) -> Result<String, String> {
    let write_error =
        |error: cosmolkit::MolecularIoError| format!("Could not write {}: {error}", format.label());
    match format {
        OutputFormat::Smiles => molecule
            .to_smiles()
            .map_err(|error| format!("Could not write SMILES: {error}"))
            .and_then(super::molecular_io::decode_text),
        OutputFormat::MolV2000 | OutputFormat::MolV3000 => molecule
            .to_mol_with_params(&MolBlockWriteParams {
                format: if format == OutputFormat::MolV2000 {
                    SdfFormat::V2000
                } else {
                    SdfFormat::V3000
                },
                ..Default::default()
            })
            .map_err(write_error),
        OutputFormat::SdfV2000 | OutputFormat::SdfV3000 => {
            let params = MolBlockWriteParams {
                format: if format == OutputFormat::SdfV2000 {
                    SdfFormat::V2000
                } else {
                    SdfFormat::V3000
                },
                ..Default::default()
            };
            molecule.to_sdf_with_params(&params).map_err(write_error)
        }
        OutputFormat::Pdb => super::molecular_io::to_pdb(molecule),
        OutputFormat::Svg => molecule
            .to_svg(720, 480)
            .map_err(|error| format!("Could not draw SVG: {error}")),
    }
}

fn convert(
    input: &str,
    input_format: InputFormat,
    output_format: OutputFormat,
) -> Result<ConversionResult, String> {
    if input.trim().is_empty() {
        return Err("Paste a molecular record or choose a file to convert.".to_string());
    }
    if input.len() > MAX_INPUT_LENGTH {
        return Err("Input is too large (maximum 2,000,000 characters).".to_string());
    }

    let molecule = parse_molecule(input, input_format)?;
    let atom_count = molecule.num_atoms();
    let bond_count = molecule.num_bonds();
    let content = write_molecule(&molecule, output_format)?;
    let download_url = data_url(output_format.mime(), &content);

    Ok(ConversionResult {
        content,
        download_url,
        atom_count,
        bond_count,
    })
}

fn data_url(mime: &str, content: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(content.len() * 2);
    encoded.push_str("data:");
    encoded.push_str(mime);
    encoded.push_str(";charset=utf-8,");
    for byte in content.bytes() {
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

fn example_input(format: InputFormat) -> Result<String, String> {
    match format {
        InputFormat::Smiles => Ok(DEFAULT_SMILES.to_string()),
        InputFormat::Mol => {
            let molecule = Molecule::from_smiles("CCO")
                .map_err(|error| format!("Could not create the MOL example: {error}"))?;
            molecule
                .to_mol_with_params(&MolBlockWriteParams {
                    format: SdfFormat::V2000,
                    ..Default::default()
                })
                .map_err(|error| format!("Could not write the MOL example: {error}"))
        }
        InputFormat::Sdf => {
            let molecule = Molecule::from_smiles("CCO")
                .map_err(|error| format!("Could not create the SDF example: {error}"))?;
            let block = molecule
                .to_mol_with_params(&MolBlockWriteParams {
                    format: SdfFormat::V2000,
                    ..Default::default()
                })
                .map_err(|error| format!("Could not write the SDF example: {error}"))?;
            Ok(format!("{block}\n$$$$\n"))
        }
        InputFormat::Mol2 => Ok(r#"@<TRIPOS>MOLECULE
Ethanol
3 2 0 0 0
SMALL
NO_CHARGES

@<TRIPOS>ATOM
1 C1 0.0000 0.0000 0.0000 C.3 1 ETO 0.0000
2 C2 1.5200 0.0000 0.0000 C.3 1 ETO 0.0000
3 O1 2.1200 1.2100 0.0000 O.3 1 ETO 0.0000
@<TRIPOS>BOND
1 1 2 1
2 2 3 1
"#
        .to_string()),
        InputFormat::Pdb => Ok(
            r#"HETATM    1  O   HOH A   1       0.000   0.000   0.000  1.00 20.00           O
HETATM    2  H1  HOH A   1       0.957   0.000   0.000  1.00 20.00           H
HETATM    3  H2  HOH A   1      -0.240   0.927   0.000  1.00 20.00           H
CONECT    1    2    3
END
"#
            .to_string(),
        ),
        InputFormat::Mmcif => Ok(r#"data_water
loop_
_atom_site.group_PDB
_atom_site.id
_atom_site.type_symbol
_atom_site.label_atom_id
_atom_site.label_alt_id
_atom_site.label_comp_id
_atom_site.label_asym_id
_atom_site.label_entity_id
_atom_site.label_seq_id
_atom_site.pdbx_PDB_ins_code
_atom_site.Cartn_x
_atom_site.Cartn_y
_atom_site.Cartn_z
_atom_site.occupancy
_atom_site.B_iso_or_equiv
_atom_site.auth_seq_id
_atom_site.auth_comp_id
_atom_site.auth_asym_id
_atom_site.auth_atom_id
HETATM 1 O O . HOH A 1 1 ? 0.000 0.000 0.000 1.00 20.00 1 HOH A O
HETATM 2 H H1 . HOH A 1 1 ? 0.957 0.000 0.000 1.00 20.00 1 HOH A H1
HETATM 3 H H2 . HOH A 1 1 ? -0.240 0.927 0.000 1.00 20.00 1 HOH A H2
"#
        .to_string()),
        InputFormat::Xyz => Ok(
            "3\nwater\nO 0.000 0.000 0.000\nH 0.957 0.000 0.000\nH -0.240 0.927 0.000\n"
                .to_string(),
        ),
    }
}

fn python_string_literal(value: &str) -> String {
    let mut literal = String::with_capacity(value.len() + 2);
    literal.push('"');
    for character in value.chars() {
        match character {
            '"' => literal.push_str("\\\""),
            '\\' => literal.push_str("\\\\"),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            character => literal.push(character),
        }
    }
    literal.push('"');
    literal
}

fn python_example(input: &str, input_format: InputFormat, output_format: OutputFormat) -> String {
    if output_format == OutputFormat::Pdb
        && matches!(input_format, InputFormat::Pdb | InputFormat::Mmcif)
    {
        let reader = match input_format {
            InputFormat::Pdb => "from_pdb",
            InputFormat::Mmcif => "from_mmcif",
            _ => unreachable!(),
        };
        return format!(
            "from pathlib import Path\nfrom cosmolkit import BioStructure\n\nsource = {}\nstructure = BioStructure.{reader}(source)\noutput = structure.to_pdb()\n\nPath(\"molecule.pdb\").write_text(output, encoding=\"utf-8\")",
            python_string_literal(input),
        );
    }
    let source = if input_format == InputFormat::Smiles {
        input.trim()
    } else {
        input
    };
    let constructor = match input_format {
        InputFormat::Smiles => "Molecule.from_smiles(source)",
        InputFormat::Mol => "Molecule.from_mol(source)",
        InputFormat::Sdf => "Molecule.from_sdf(source)",
        InputFormat::Mol2 => "Molecule.from_mol2(source)",
        InputFormat::Pdb => "BioStructure.from_pdb(source).to_molecule()",
        InputFormat::Mmcif => "BioStructure.from_mmcif(source).to_molecule()",
        InputFormat::Xyz => "Molecule.from_xyz_block(source)",
    };
    let (preparation, writer) = match output_format {
        OutputFormat::Smiles => ("", "output = mol.to_smiles()".to_string()),
        OutputFormat::MolV2000 => (
            PYTHON_PREPARE_2D,
            "output = mol_2d.to_mol_with_params(MolBlockWriteParams(format=SdfFormat.V2000, force_2d=True))"
                .to_string(),
        ),
        OutputFormat::MolV3000 => (
            PYTHON_PREPARE_2D,
            "output = mol_2d.to_mol_with_params(MolBlockWriteParams(format=SdfFormat.V3000, force_2d=True))"
                .to_string(),
        ),
        OutputFormat::SdfV2000 => (
            PYTHON_PREPARE_2D,
            "output = mol_2d.to_sdf_2d_with_params(MolBlockWriteParams(format=SdfFormat.V2000))".to_string(),
        ),
        OutputFormat::SdfV3000 => (
            PYTHON_PREPARE_2D,
            "output = mol_2d.to_sdf_2d_with_params(MolBlockWriteParams(format=SdfFormat.V3000))".to_string(),
        ),
        OutputFormat::Pdb => ("", "output = mol.to_pdb()".to_string()),
        OutputFormat::Svg => (
            PYTHON_PREPARE_2D,
            "output = mol_2d.to_svg(width=720, height=480)".to_string(),
        ),
    };
    format!(
        "from pathlib import Path\nfrom cosmolkit import BioStructure, Molecule, MolBlockWriteParams, SdfFormat\n\nsource = {}\nmol = {constructor}\n{preparation}{writer}\n\nPath(\"molecule.{}\").write_text(output, encoding=\"utf-8\")",
        python_string_literal(source),
        output_format.extension(),
    )
}

const PYTHON_PREPARE_2D: &str = "try:\n    mol_2d = mol.with_2d_coordinates()\nexcept (ValueError, NotImplementedError):\n    mol_2d = Molecule.from_smiles(mol.to_smiles()).with_2d_coordinates()\n";

fn run_conversion(
    input: String,
    input_format: InputFormat,
    output_format: OutputFormat,
    mut result: Signal<Result<ConversionResult, String>>,
) {
    result.set(convert(&input, input_format, output_format));
}

#[cfg(target_arch = "wasm32")]
fn replace_converter_url(path: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(history) = window.history() else {
        return;
    };
    let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path));
}

#[cfg(not(target_arch = "wasm32"))]
fn replace_converter_url(_path: &str) {}

#[cfg(target_arch = "wasm32")]
fn sync_browser_metadata(preset: &FormatConverterPreset) {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };

    document.set_title(&preset.title);

    let update_content = |selector: &str, content: &str| {
        let Ok(elements) = document.query_selector_all(selector) else {
            return;
        };
        for index in 0..elements.length() {
            let Some(node) = elements.item(index) else {
                continue;
            };
            let Ok(element) = node.dyn_into::<web_sys::Element>() else {
                continue;
            };
            let _ = element.set_attribute("content", content);
        }
    };

    update_content("meta[name='description']", &preset.description);
    update_content("meta[property='og:title']", &preset.title);
    update_content("meta[property='og:description']", &preset.description);
    update_content("meta[property='og:url']", &preset.canonical);

    let Ok(links) = document.query_selector_all("link[rel='canonical']") else {
        return;
    };
    for index in 0..links.length() {
        let Some(node) = links.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<web_sys::Element>() else {
            continue;
        };
        let _ = element.set_attribute("href", &preset.canonical);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_browser_metadata(_preset: &FormatConverterPreset) {}

fn update_conversion_identity(
    input_slug: &str,
    output_format: OutputFormat,
    mut active_preset: Signal<FormatConverterPreset>,
) {
    let (path, preset) = match ConversionSlug::from_format_ids(input_slug, output_format.id()) {
        Some(conversion) => (format!("/{conversion}"), conversion.preset()),
        None => (
            "/format-converter".to_string(),
            FormatConverterPreset::general(),
        ),
    };
    replace_converter_url(&path);
    sync_browser_metadata(&preset);
    active_preset.set(preset);
}

#[cfg(target_arch = "wasm32")]
fn copy_text(text: String, success_message: &'static str, mut toast: ToastManager) {
    wasm_bindgen_futures::spawn_local(async move {
        let outcome = async {
            let window = web_sys::window().ok_or("Browser window is unavailable.")?;
            wasm_bindgen_futures::JsFuture::from(window.navigator().clipboard().write_text(&text))
                .await
                .map_err(|_| "Clipboard access was denied.")?;
            Ok::<(), &str>(())
        }
        .await;
        match outcome {
            Ok(()) => toast.success(success_message),
            Err(message) => toast.error(message),
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_text(_text: String, _success_message: &'static str, mut toast: ToastManager) {
    toast.info("Clipboard export is available in the web build.");
}

#[component]
pub fn FormatConverter(#[props(default)] preset: Option<FormatConverterPreset>) -> Element {
    let preset = preset.unwrap_or_else(FormatConverterPreset::general);
    let initial_input_format = InputFormat::from_id(&preset.input);
    let initial_output_format = OutputFormat::from_id(&preset.output);
    let initial_input = example_input(initial_input_format).unwrap_or_default();
    let initial_result = convert(&initial_input, initial_input_format, initial_output_format);
    let active_preset = use_signal(|| preset.clone());
    let mut input_slug = use_signal(|| preset.input_slug.clone());
    let mut input_format = use_signal(|| initial_input_format);
    let mut output_format = use_signal(|| initial_output_format);
    let mut input = use_signal(move || initial_input);
    let mut uploaded_file = use_signal(|| None::<String>);
    let mut import_revision = use_signal(|| 0_u64);
    let result = use_signal(move || initial_result);
    let toast = use_context::<ToastManager>();
    let cosmolkit_version = super::cosmolkit_display_version();
    let python_code = python_example(&input(), input_format(), output_format());
    let can_swap = output_format().as_input().is_some()
        && output_for_input(input_format()).is_some()
        && result.read().is_ok();
    let page = active_preset();
    let import_files = use_callback(move |files: Vec<FileData>| {
        if files.is_empty() {
            return;
        }
        let revision = import_revision() + 1;
        import_revision.set(revision);
        let mut toast = toast;
        if files.len() != 1 {
            toast.error("Import one molecular file at a time.");
            return;
        }
        let file = files.into_iter().next().unwrap();
        let name = file.name();
        let format = match imported_format(&name, file.size(), input_format()) {
            Ok(format) => format,
            Err(message) => {
                toast.error(message);
                return;
            }
        };
        spawn(async move {
            let content = file.read_string().await;
            // A later import, edit, or example selection takes precedence over this read.
            if import_revision() != revision {
                return;
            }
            match content {
                Ok(content) if content.len() <= MAX_INPUT_LENGTH => {
                    input_format.set(format);
                    input_slug.set(format.source_slug().to_string());
                    uploaded_file.set(Some(name));
                    input.set(content.clone());
                    run_conversion(content, format, output_format(), result);
                    update_conversion_identity(
                        format.source_slug(),
                        output_format(),
                        active_preset,
                    );
                }
                Ok(_) => toast.error("File is too large (maximum 2 MB of text)."),
                Err(error) => toast.error(format!("Could not read file: {error}")),
            }
        });
    });

    rsx! {
        Seo {
            title: page.title.clone(),
            description: page.description.clone(),
            canonical: page.canonical.clone(),
        }
        div { class: "min-h-screen uu-backdrop m-0 pt-[74px]",
            main { class: "mx-auto w-full max-w-6xl px-0 py-5 font-sans text-[#e8edf5] max-[800px]:px-3.5 max-[800px]:pb-[30px]",
                section { class: "w-full",
                    div { class: "mb-6 flex items-end justify-between gap-8 max-[800px]:flex-col max-[800px]:items-start max-[800px]:gap-4",
                        div {
                            Link { class: "text-[13px] font-semibold text-[#7ab5ff] no-underline hover:text-[#b4d6ff]", to: crate::route::Route::ToolDirectory {}, "Back to tools" }
                            h1 { class: "mb-1.5 mt-2.5 text-[32px] leading-[1.2] font-bold text-slate-50 max-[800px]:text-[27px]", "{page.heading}" }
                            p { class: "m-0 max-w-[720px] text-[15px] leading-[1.6] text-[#9caabd]", "{page.intro}" }
                        }
                        a {
                            class: "inline-flex shrink-0 items-center gap-2 rounded-md border border-[#23344a] bg-[#0c1828] px-[11px] py-2 text-xs font-semibold text-[#b8c5d6] no-underline hover:border-[#438ee9] hover:text-white",
                            href: "https://crates.io/crates/cosmolkit",
                            target: "_blank",
                            rel: "noreferrer",
                            "COSMolKit {cosmolkit_version} / Rust / WASM"
                            MdiIcon { size: 14, path: MDI_OPEN_IN_NEW }
                        }
                    }

                    div { class: "overflow-hidden rounded-lg border border-[#213147] bg-[#0c1727] shadow-[0_20px_55px_rgba(0,0,0,0.24)]",
                        div { class: "grid grid-cols-[minmax(0,1fr)_54px_minmax(0,1fr)] border-b border-[#213147] max-[760px]:grid-cols-1",
                            div { class: "p-5 max-[480px]:p-4",
                                div { class: "mb-3 flex items-end justify-between gap-3",
                                    label { class: "block text-[13px] font-bold text-[#dce5f0]", r#for: "input-format", "Input format" }
                                    span { class: "text-[11px] text-[#718299]", "{input_format().detail()}" }
                                }
                                div { class: "relative",
                                    select {
                                        id: "input-format",
                                        class: "h-11 w-full cursor-pointer appearance-none rounded-md border border-[#2a3b52] bg-[#07111f] px-3 pr-12 text-[13px] font-semibold text-[#eaf1fa] outline-none hover:border-[#438ee9] focus:border-[#438ee9] focus:ring-[3px] focus:ring-[#3082ff1f]",
                                        value: input_format().id(),
                                        onchange: move |event| {
                                            import_revision += 1;
                                            let format = InputFormat::from_id(&event.value());
                                            let example = match example_input(format) {
                                                Ok(example) => example,
                                                Err(message) => {
                                                    let mut toast = toast;
                                                    toast.error(message);
                                                    return;
                                                }
                                            };
                                            let source_slug = format.source_slug();
                                            input_format.set(format);
                                            input_slug.set(source_slug.to_string());
                                            input.set(example.clone());
                                            uploaded_file.set(None);
                                            run_conversion(example, format, output_format(), result);
                                            update_conversion_identity(source_slug, output_format(), active_preset);
                                        },
                                        for format in InputFormat::ALL {
                                            option { value: format.id(), selected: format == input_format(), "{format.label()}" }
                                        }
                                    }
                                    span { class: "pointer-events-none absolute top-1/2 right-4 -translate-y-1/2 text-[#c5d1df]",
                                        MdiIcon { size: 20, path: MDI_CHEVRON_DOWN }
                                    }
                                }
                            }

                            div { class: "grid place-items-center border-x border-[#213147] bg-[#091422] max-[760px]:h-12 max-[760px]:border-x-0 max-[760px]:border-y",
                                button {
                                    r#type: "button",
                                    class: if can_swap { "grid h-9 w-9 cursor-pointer place-items-center rounded-md border border-[#30435b] bg-[#101e30] text-lg text-[#9fc7f8] hover:border-[#438ee9] hover:text-white max-[760px]:rotate-90" } else { "grid h-9 w-9 cursor-not-allowed place-items-center rounded-md border border-[#26364a] bg-[#0b1726] text-lg text-[#526174] opacity-60 max-[760px]:rotate-90" },
                                    title: "Use the converted output as the new input",
                                    disabled: !can_swap,
                                    onclick: move |_| {
                                        import_revision += 1;
                                        let next_input = {
                                            let current = result.read();
                                            let Ok(current) = &*current else { return };
                                            current.content.clone()
                                        };
                                        let current_output_format = output_format();
                                        let Some(next_input_format) = current_output_format.as_input() else { return };
                                        let Some(next_output_format) = output_for_input(input_format()) else { return };
                                        let next_input_slug = current_output_format.input_slug().unwrap_or("sdf");
                                        input_format.set(next_input_format);
                                        output_format.set(next_output_format);
                                        input_slug.set(next_input_slug.to_string());
                                        input.set(next_input.clone());
                                        uploaded_file.set(None);
                                        run_conversion(next_input, next_input_format, next_output_format, result);
                                        update_conversion_identity(next_input_slug, next_output_format, active_preset);
                                    },
                                    "⇄"
                                }
                            }

                            div { class: "p-5 max-[480px]:p-4",
                                div { class: "mb-3 flex items-end justify-between gap-3",
                                    label { class: "block text-[13px] font-bold text-[#dce5f0]", r#for: "output-format", "Output format" }
                                    span { class: "text-[11px] text-[#718299]", ".{output_format().extension()}" }
                                }
                                div { class: "relative",
                                    select {
                                        id: "output-format",
                                        class: "h-11 w-full cursor-pointer appearance-none rounded-md border border-[#2a3b52] bg-[#07111f] px-3 pr-12 text-[13px] font-semibold text-[#eaf1fa] outline-none hover:border-[#438ee9] focus:border-[#438ee9] focus:ring-[3px] focus:ring-[#3082ff1f]",
                                        value: output_format().id(),
                                        onchange: move |event| {
                                            let format = OutputFormat::from_id(&event.value());
                                            output_format.set(format);
                                            run_conversion(input(), input_format(), format, result);
                                            update_conversion_identity(&input_slug(), format, active_preset);
                                        },
                                        for format in OutputFormat::ALL {
                                            option { value: format.id(), selected: format == output_format(), "{format.label()}" }
                                        }
                                    }
                                    span { class: "pointer-events-none absolute top-1/2 right-4 -translate-y-1/2 text-[#c5d1df]",
                                        MdiIcon { size: 20, path: MDI_CHEVRON_DOWN }
                                    }
                                }
                            }
                        }

                        div { class: "grid min-h-[570px] grid-cols-2 max-[760px]:grid-cols-1",
                            section { class: "flex min-w-0 flex-col border-r border-[#213147] bg-[#0a1524] max-[760px]:border-r-0 max-[760px]:border-b",
                                div { class: "flex min-h-16 items-center justify-between gap-4 border-b border-[#213147] px-5 py-3 max-[480px]:px-4",
                                    div {
                                        h2 { class: "m-0 text-sm font-bold text-[#eef4fb]", "Source" }
                                        span { class: "mt-1 block text-[11px] text-[#718299]", "{input().len()} characters" }
                                    }
                                    label { class: "inline-flex h-9 cursor-pointer items-center justify-center rounded-[5px] border border-[#30435b] bg-[#0c1828] px-3 text-xs font-semibold text-[#c5d1df] hover:border-[#438ee9] hover:text-white",
                                        input {
                                            class: "hidden",
                                            r#type: "file",
                                            accept: ".smi,.smiles,.txt,.mol,.sdf,.mol2,.pdb,.ent,.cif,.mmcif,.xyz",
                                            onchange: move |event| import_files.call(event.files()),
                                        }
                                        "Choose file"
                                    }
                                }
                                if let Some(name) = &*uploaded_file.read() {
                                    div { class: "border-b border-[#213147] bg-[#0d1c2e] px-5 py-2 text-[11px] text-[#8fb7e8]", "Loaded: {name}" }
                                }
                                textarea {
                                    id: "converter-input",
                                    class: "min-h-[430px] flex-1 resize-y border-0 bg-[#07111f] p-5 font-mono text-[12px] leading-6 text-[#dce7f4] outline-none max-[480px]:min-h-[340px] max-[480px]:p-4",
                                    value: "{input}",
                                    maxlength: MAX_INPUT_LENGTH,
                                    spellcheck: false,
                                    onpaste: move |event| {
                                        let files = event.files();
                                        if !files.is_empty() {
                                            event.prevent_default();
                                            import_files.call(files);
                                        }
                                    },
                                    oninput: move |event| {
                                        import_revision += 1;
                                        input.set(event.value());
                                        uploaded_file.set(None);
                                    },
                                }
                                div { class: "flex items-center justify-between gap-3 border-t border-[#213147] px-5 py-3 max-[480px]:px-4",
                                    button {
                                        r#type: "button",
                                        class: "cursor-pointer rounded-[5px] border border-[#30435b] bg-[#101e30] px-3 py-2 text-xs font-semibold text-[#b9c8da] hover:border-[#438ee9] hover:text-white",
                                        onclick: move |_| {
                                            import_revision += 1;
                                            let example = match example_input(input_format()) {
                                                Ok(example) => example,
                                                Err(message) => {
                                                    let mut toast = toast;
                                                    toast.error(message);
                                                    return;
                                                }
                                            };
                                            input.set(example.clone());
                                            uploaded_file.set(None);
                                            run_conversion(example, input_format(), output_format(), result);
                                        },
                                        "Load example"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "h-9 cursor-pointer rounded-md border border-[#398cf6] bg-[#267de8] px-5 text-xs font-bold text-white shadow-[0_8px_24px_rgba(38,125,232,0.2)] hover:bg-[#358bf3] active:translate-y-px",
                                        onclick: move |_| run_conversion(input(), input_format(), output_format(), result),
                                        "Convert"
                                    }
                                }
                            }

                            section { class: "flex min-w-0 flex-col bg-[#111c2c]",
                                div { class: "flex min-h-16 items-center justify-between gap-4 border-b border-[#213147] px-5 py-3 max-[480px]:px-4",
                                    div {
                                        h2 { class: "m-0 text-sm font-bold text-[#eef4fb]", "Converted output" }
                                        if let Ok(output) = &*result.read() {
                                            span { class: "mt-1 block text-[11px] text-[#718299]", "{output.atom_count} atoms  /  {output.bond_count} bonds" }
                                        }
                                    }
                                    if let Ok(output) = &*result.read() {
                                        div { class: "flex gap-2",
                                            button {
                                                r#type: "button",
                                                class: "inline-flex h-9 cursor-pointer items-center justify-center rounded-[5px] border border-[#30435b] bg-[#0c1828] px-3 text-xs font-semibold text-[#c5d1df] hover:border-[#438ee9] hover:text-white",
                                                onclick: { let content = output.content.clone(); move |_| copy_text(content.clone(), "Converted output copied.", toast) },
                                                "Copy"
                                            }
                                            a {
                                                class: "inline-flex h-9 items-center justify-center rounded-[5px] border border-[#30435b] bg-[#0c1828] px-3 text-xs font-semibold text-[#c5d1df] no-underline hover:border-[#438ee9] hover:text-white",
                                                href: output.download_url.clone(),
                                                download: "molecule.{output_format().extension()}",
                                                "Download"
                                            }
                                        }
                                    }
                                }
                                match &*result.read() {
                                    Ok(output) => rsx! {
                                        if output_format() == OutputFormat::Svg {
                                            div { id: "converter-svg-preview", class: "grid min-h-[430px] flex-1 place-items-center bg-[#e9eef4] p-5 max-[480px]:min-h-[340px] max-[480px]:p-3",
                                                img { class: "max-h-full w-full object-contain", src: output.download_url.clone(), alt: "Converted molecular SVG" }
                                            }
                                        } else {
                                            textarea { id: "converter-output", class: "min-h-[430px] flex-1 resize-y border-0 bg-[#081321] p-5 font-mono text-[12px] leading-6 text-[#dce7f4] outline-none max-[480px]:min-h-[340px] max-[480px]:p-4", readonly: true, value: output.content.clone(), spellcheck: false }
                                        }
                                    },
                                    Err(error) => rsx! {
                                        div { class: "grid min-h-[430px] flex-1 place-items-center bg-[#0d1827] p-8 text-center max-[480px]:min-h-[340px]",
                                            div { class: "max-w-[430px]",
                                                div { class: "mx-auto mb-3 grid h-11 w-11 place-items-center rounded-full border border-[#713d46] bg-[#301820] text-lg font-bold text-[#f0a7b2]", "!" }
                                                h3 { class: "mb-2 mt-0 text-base font-bold text-white", "Conversion unavailable" }
                                                p { class: "m-0 text-[13px] leading-6 text-[#9caabd]", "{error}" }
                                            }
                                        }
                                    },
                                }
                                div { class: "border-t border-[#213147] px-5 py-3 text-[11px] text-[#718299]", "Converted locally. No structure data is uploaded." }
                            }
                        }
                    }
                }

                nav { class: "mt-7 flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-white/8 pt-5 text-xs", aria_label: "Popular molecular format conversions",
                    span { class: "font-bold text-[#8495aa]", "Popular conversions" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/sdf-to-smiles", "SDF to SMILES" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/smiles-to-sdf", "SMILES to SDF" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/mol2-to-smiles", "MOL2 to SMILES" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/pdb-to-smiles", "PDB to SMILES" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/mmcif-to-pdb", "mmCIF to PDB" }
                    a { class: "font-semibold text-[#7ab5ff] no-underline hover:text-white", href: "/smiles-converter", "SMILES converter" }
                }

                section { class: "mt-10 border-t border-[#213147] pt-8",
                    span { class: "text-xs font-bold text-[#4b96ff]", "SUPPORTED FORMATS" }
                    h2 { class: "mb-2 mt-2 text-xl font-bold text-slate-50", "Formats available in this converter" }
                    p { class: "m-0 max-w-[820px] text-sm leading-6 text-[#9caabd]",
                        "COSMolKit reads and writes the molecular graph locally. Coordinate-dependent exports use the coordinates available in the source or generated by the selected workflow."
                    }
                    div { class: "mt-5 grid grid-cols-2 gap-8 max-[700px]:grid-cols-1",
                        div {
                            h3 { class: "mb-2 mt-0 text-sm font-bold text-[#dce5f0]", "Input formats" }
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]", "SMILES; MOL or SDF V2000/V3000; Tripos MOL2; PDB; PDBx/mmCIF; XYZ." }
                        }
                        div {
                            h3 { class: "mb-2 mt-0 text-sm font-bold text-[#dce5f0]", "Output formats" }
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]", "SMILES; MOL V2000/V3000; SDF V2000/V3000; PDB; SVG depiction." }
                        }
                    }
                    div { class: "mt-7 border-t border-white/8 pt-6",
                        h3 { class: "mb-3 mt-0 text-base font-bold text-[#dce5f0]", "Common molecular file conversions" }
                        div { class: "grid grid-cols-2 gap-x-8 gap-y-4 max-[700px]:grid-cols-1",
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]",
                                strong { class: "font-semibold text-[#cbd7e5]", "Convert files to SMILES: " }
                                "SDF to SMILES, MOL to SMILES, MOL2 to SMILES, PDB to SMILES, mmCIF to SMILES, and XYZ to SMILES."
                            }
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]",
                                strong { class: "font-semibold text-[#cbd7e5]", "Export from SMILES: " }
                                "SMILES to SDF V2000/V3000, SMILES to MOL V2000/V3000, SMILES to PDB, and SMILES to SVG."
                            }
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]",
                                strong { class: "font-semibold text-[#cbd7e5]", "Convert molecular structure files: " }
                                "MOL2 to SDF, MOL2 to PDB, SDF to MOL, SDF to PDB, PDB to SDF, mmCIF to PDB, and XYZ to SDF."
                            }
                            p { class: "m-0 text-sm leading-6 text-[#9caabd]",
                                strong { class: "font-semibold text-[#cbd7e5]", "Create a 2D structure image: " }
                                "Render SMILES, MOL, SDF, MOL2, PDB, mmCIF, or XYZ input as a scalable SVG molecular depiction."
                            }
                        }
                    }
                }

                section { class: "mt-10 border-t border-[#213147] pt-8",
                    div { class: "flex items-start justify-between gap-6 max-[800px]:flex-col",
                        div {
                            span { class: "text-xs font-bold text-[#4b96ff]", "PYTHON BACKEND" }
                            h2 { class: "mb-1.5 mt-2 text-xl font-bold text-slate-50", "Run the same conversion with COSMolKit" }
                            p { class: "m-0 max-w-[680px] text-sm leading-6 text-[#9caabd]", "The example tracks the formats and source currently selected above." }
                        }
                        a { class: "inline-flex shrink-0 items-center gap-2 rounded-md border border-[#2a3b52] bg-[#0c1828] px-3 py-2 text-xs font-semibold text-[#b8c5d6] no-underline hover:border-[#438ee9] hover:text-white", href: "https://pypi.org/project/cosmolkit/{cosmolkit_version}/", target: "_blank", rel: "noreferrer", "COSMolKit Python {cosmolkit_version}" MdiIcon { size: 14, path: MDI_OPEN_IN_NEW } }
                    }
                    div { class: "mt-6 grid grid-cols-[240px_minmax(0,1fr)] gap-6 max-[800px]:grid-cols-1",
                        div { class: "border-l-2 border-[#267de8] pl-4",
                            span { class: "block text-[11px] font-bold text-[#718299]", "INSTALL" }
                            code { class: "mt-2 block break-all font-mono text-[13px] text-[#dce5f0]", "pip install cosmolkit=={cosmolkit_version}" }
                            p { class: "mb-0 mt-3 text-xs leading-5 text-[#718299]", "Python 3.9+ / Rust-native wheel" }
                        }
                        div { class: "min-w-0 overflow-hidden rounded-lg border border-[#213147] bg-[#081321]",
                            div { class: "flex min-h-11 items-center justify-between border-b border-[#213147] px-4",
                                div { class: "flex items-center gap-2", span { class: "h-2 w-2 rounded-full bg-[#f0c35a]" } span { class: "text-xs font-semibold text-[#9caabd]", "convert_molecule.py" } }
                                button { r#type: "button", class: "cursor-pointer rounded-[5px] border border-[#30435b] bg-[#0c1828] px-2.5 py-1.5 text-[11px] font-semibold text-[#c5d1df] hover:border-[#438ee9] hover:text-white", onclick: { let code = python_code.clone(); move |_| copy_text(code.clone(), "Python example copied.", toast) }, "Copy Python" }
                            }
                            pre { class: "m-0 max-h-[430px] overflow-auto p-4 font-mono text-[13px] leading-6 text-[#d6e2f0]", code { "{python_code}" } }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_recognized_extensions_case_insensitively() {
        for (extension, format) in [
            ("smi", InputFormat::Smiles),
            ("smiles", InputFormat::Smiles),
            ("mol", InputFormat::Mol),
            ("sdf", InputFormat::Sdf),
            ("mol2", InputFormat::Mol2),
            ("pdb", InputFormat::Pdb),
            ("ent", InputFormat::Pdb),
            ("cif", InputFormat::Mmcif),
            ("mmcif", InputFormat::Mmcif),
            ("xyz", InputFormat::Xyz),
        ] {
            assert_eq!(
                imported_format(
                    &format!("molecule.{}", extension.to_uppercase()),
                    10,
                    InputFormat::Smiles
                ),
                Ok(format)
            );
        }
    }

    #[test]
    fn plain_text_import_preserves_selected_format() {
        for name in ["molecule.txt", "molecule"] {
            assert_eq!(
                imported_format(name, 10, InputFormat::Mol),
                Ok(InputFormat::Mol)
            );
        }
    }

    #[test]
    fn rejects_oversized_and_unsupported_files_before_reading() {
        assert!(
            imported_format(
                "molecule.sdf",
                MAX_INPUT_LENGTH as u64 + 1,
                InputFormat::Smiles
            )
            .is_err()
        );
        assert_eq!(
            imported_format("molecule.sdf", MAX_INPUT_LENGTH as u64, InputFormat::Smiles),
            Ok(InputFormat::Sdf)
        );
        assert!(imported_format("image.png", 10, InputFormat::Smiles).is_err());
    }

    #[test]
    fn converts_smiles_to_v2000_mol() {
        let output = convert("CCO", InputFormat::Smiles, OutputFormat::MolV2000).unwrap();
        assert!(output.content.contains("V2000"));
        assert_eq!(output.atom_count, 3);
        assert_eq!(output.bond_count, 2);
    }

    #[test]
    fn mol_roundtrips_to_smiles() {
        let mol = convert("CCO", InputFormat::Smiles, OutputFormat::MolV2000).unwrap();
        let smiles = convert(&mol.content, InputFormat::Mol, OutputFormat::Smiles).unwrap();
        assert_eq!(smiles.content, "CCO");
    }

    #[test]
    fn mol_and_sdf_round_trips_preserve_stereo_isotopes_and_charge() {
        for smiles in [
            "N[C@@H](C)C(=O)O",
            "[13CH3]CO",
            "CC(=O)[O-].[Na+]",
            "c1ccccc1",
        ] {
            let expected = convert(smiles, InputFormat::Smiles, OutputFormat::Smiles).unwrap();
            for format in [
                OutputFormat::MolV2000,
                OutputFormat::MolV3000,
                OutputFormat::SdfV2000,
                OutputFormat::SdfV3000,
            ] {
                let output = convert(smiles, InputFormat::Smiles, format).unwrap();
                let recovered = convert(
                    &output.content,
                    format.as_input().unwrap(),
                    OutputFormat::Smiles,
                )
                .unwrap();
                assert_eq!(
                    recovered.content,
                    expected.content,
                    "{smiles} / {}",
                    format.id()
                );
            }
        }
    }

    #[test]
    fn pdb_export_preserves_aromatic_connectivity() {
        for smiles in ["c1ccccc1", DEFAULT_SMILES] {
            let expected = convert(smiles, InputFormat::Smiles, OutputFormat::Smiles).unwrap();
            let pdb = convert(smiles, InputFormat::Smiles, OutputFormat::Pdb).unwrap();
            assert!(pdb.content.contains("CONECT"));
            let recovered = convert(&pdb.content, InputFormat::Pdb, OutputFormat::Smiles).unwrap();
            assert_eq!(recovered.content, expected.content);
        }
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(convert("C(", InputFormat::Smiles, OutputFormat::Smiles).is_err());
    }

    #[test]
    fn output_metadata_matches_format() {
        assert_eq!(OutputFormat::SdfV3000.extension(), "sdf");
        assert_eq!(OutputFormat::Svg.mime(), "image/svg+xml");
        let url = data_url(OutputFormat::Pdb.mime(), "ATOM\n");
        assert!(url.starts_with("data:chemical/x-pdb;charset=utf-8,"));
    }

    #[test]
    fn every_input_format_has_a_parseable_example() {
        for format in InputFormat::ALL {
            let input = example_input(format).expect("example generation should succeed");
            parse_molecule(&input, format)
                .unwrap_or_else(|error| panic!("{} example failed: {error}", format.label()));
        }
    }

    #[test]
    fn export_python_examples() {
        let Some(path) = std::env::var_os("COSMOLKIT_PYTHON_FIXTURES") else {
            return;
        };
        let mut examples = Vec::new();
        for input in InputFormat::ALL {
            let source = example_input(input).expect("example input");
            for output in OutputFormat::ALL {
                examples.push(serde_json::json!({
                    "input": input.id(), "output": output.id(),
                    "extension": output.extension(),
                    "supported": true,
                    "code": python_example(&source, input, output),
                }));
            }
        }
        std::fs::write(path, serde_json::to_vec_pretty(&examples).unwrap()).unwrap();
    }

    #[test]
    fn python_pdb_examples_match_binding_support() {
        for input in InputFormat::ALL {
            let code = python_example("source", input, OutputFormat::Pdb);
            if matches!(input, InputFormat::Pdb | InputFormat::Mmcif) {
                assert!(code.contains("structure.to_pdb()"));
            } else {
                assert!(code.contains("output = mol.to_pdb()"));
            }
            assert!(!code.contains("to_pdb_block"));
        }
    }

    #[test]
    fn python_example_preserves_structured_file_headers() {
        let mol = example_input(InputFormat::Mol).expect("MOL example should generate");
        assert!(mol.starts_with('\n'));
        let example = python_example(&mol, InputFormat::Mol, OutputFormat::Smiles);
        assert!(example.contains("source = \"\\n  COSMolKit"));
    }

    #[test]
    fn python_example_prepares_molecules_for_2d_outputs() {
        for output in [
            OutputFormat::MolV2000,
            OutputFormat::MolV3000,
            OutputFormat::SdfV2000,
            OutputFormat::SdfV3000,
            OutputFormat::Svg,
        ] {
            let input = example_input(InputFormat::Xyz).expect("XYZ example should generate");
            let example = python_example(&input, InputFormat::Xyz, output);
            assert!(example.contains("mol.with_2d_coordinates()"));
            assert!(example.contains("Molecule.from_smiles(mol.to_smiles())"));
        }

        let input = example_input(InputFormat::Smiles).expect("SMILES example should generate");
        let pdb = python_example(&input, InputFormat::Smiles, OutputFormat::Pdb);
        assert!(!pdb.contains("mol.with_2d_coordinates()"));
    }

    #[test]
    fn conversion_capability_matrix_matches_cosmolkit_outputs() {
        for input_format in InputFormat::ALL {
            let input = example_input(input_format).expect("example generation should succeed");
            for output_format in OutputFormat::ALL {
                let output = convert(&input, input_format, output_format).unwrap_or_else(|error| {
                    panic!(
                        "{} -> {} failed: {error}",
                        input_format.id(),
                        output_format.id()
                    )
                });
                assert!(!output.content.is_empty());
            }
        }
    }
}
