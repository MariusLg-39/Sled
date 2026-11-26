// Tout ce qui concerne le format des paquets : le type, et sa détection.

use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug)]
pub enum PackageType {
    Deb,
    Rpm,
}

impl PackageType {

    pub fn get_extension(&self) -> &'static str {
        match self {
            PackageType::Deb => "deb",
            PackageType::Rpm => "rpm",
        }
    }
}

// Privée : elle n'est appelée que depuis ce fichier.
fn detect_package_format(bytes: &[u8]) -> Option<PackageType> {
    const RPM_SIGNATURE: &[u8] = b"\xED\xAB\xEE\xDB";
    const DEB_SIGNATURE: &[u8] = b"!<arch>\n";
    const DEB_FIRST_FILE: &[u8] = b"debian-binary";
    if bytes.starts_with(RPM_SIGNATURE) {
        return Some(PackageType::Rpm);
    }
    if bytes.starts_with(DEB_SIGNATURE) && bytes.get(8..8 + DEB_FIRST_FILE.len()) == Some(DEB_FIRST_FILE) {
        return Some(PackageType::Deb);
    }
    None
}

// Publique : main.rs l'utilise.
pub fn detect_file_format(path: &Path) -> Result<Option<PackageType>, Box<dyn std::error::Error>> {
    let mut fichier = File::open(path)?;
    let mut tampon = [0u8; 32];
    let n = fichier.read(&mut tampon)?;
    Ok(detect_package_format(&tampon[..n]))
}
