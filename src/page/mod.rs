mod blog;
mod check_pains;
mod conformer_generator;
mod conversion_routes;
mod ecosystem;
mod format_converter;
mod home;
mod inchi;
mod molecular_io;
mod molecular_properties;
mod smiles_canonicalizer;
mod smiles_to_svg;
mod tools;

pub(crate) fn cosmolkit_display_version() -> &'static str {
    cosmolkit::version().split(['-', '+']).next().unwrap()
}

#[cfg(test)]
mod version_tests {
    #[test]
    fn public_version_omits_release_candidate_suffix() {
        assert_eq!(super::cosmolkit_display_version(), "0.5.1");
        assert_eq!(cosmolkit::version(), "0.5.1-rc.3");
    }
}

pub(crate) use blog::{
    Blog, RustCheminformatics, RustCheminformaticsSourcePorting,
    RustCheminformaticsStateManagement, Validation,
};
pub(crate) use check_pains::CheckPains;
pub(crate) use conformer_generator::ConformerGenerator;
pub(crate) use conversion_routes::{ConversionSlug, FormatConversion};
pub(crate) use ecosystem::Ecosystem;
pub(crate) use format_converter::FormatConverter;
pub(crate) use home::Home;
pub(crate) use inchi::InchiTool;
pub(crate) use molecular_properties::MolecularProperties;
pub(crate) use smiles_canonicalizer::SmilesCanonicalizer;
pub(crate) use smiles_to_svg::SmilesToSvg;
pub(crate) use tools::ToolDirectory;
