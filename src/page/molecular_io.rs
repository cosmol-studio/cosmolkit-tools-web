use cosmolkit::{Conformer2D, CoordinateBlock, Molecule};

pub(super) fn decode_text(text: cosmolkit::PropertyText) -> Result<String, String> {
    String::from_utf8(text.into_bytes())
        .map_err(|error| format!("COSMolKit returned non-UTF-8 text: {error}"))
}

pub(super) fn to_pdb(molecule: &Molecule) -> Result<String, String> {
    // The detached PDB writer requires aromatic bonds to be kekulized first.
    let molecule = molecule
        .with_kekulized_bonds()
        .map_err(|error| format!("Could not prepare PDB bonds: {error}"))?;
    let coordinates = CoordinateBlock {
        conformers_2d: molecule
            .coordinates_2d()
            .map(|coords| vec![Conformer2D::new(0, coords.to_vec())])
            .unwrap_or_default(),
        conformers_3d: molecule.conformers_3d().to_vec(),
        ..Default::default()
    };
    cosmolkit_io::write_pdb_detached(molecule.topology(), &coordinates, molecule.properties())
        .map_err(|error| format!("Could not write PDB: {error}"))
        .and_then(decode_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_decoding_is_lossless_or_reports_invalid_utf8() {
        assert_eq!(decode_text("C[C@H](O)Cl".into()).unwrap(), "C[C@H](O)Cl");
        assert!(decode_text(cosmolkit::PropertyText::from_bytes(&[0xff])).is_err());
    }
}
