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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecte_un_rpm() {
        let octets = b"\xED\xAB\xEE\xDB\x03\x00\x00\x00";
        assert!(matches!(detect_package_format(octets), Some(PackageType::Rpm)));
    }

    #[test]
    fn detecte_un_rpm_reduit_a_sa_signature() {
        let octets = b"\xED\xAB\xEE\xDB";
        assert!(matches!(detect_package_format(octets), Some(PackageType::Rpm)));
    }

    #[test]
    fn detecte_un_deb() {
        let octets = b"!<arch>\ndebian-binary   1700000000  0     0     100644  4         `\n";
        assert!(matches!(detect_package_format(octets), Some(PackageType::Deb)));
    }

    #[test]
    fn refuse_une_archive_ar_qui_n_est_pas_un_deb() {
        // Une bibliotheque statique (.a) utilise aussi le format ar
        let octets = b"!<arch>\nlibfoo.o/       1700000000  0     0     100644  4         `\n";
        assert!(detect_package_format(octets).is_none());
    }

    #[test]
    fn refuse_une_archive_ar_trop_courte() {
        let octets = b"!<arch>\ndeb";
        assert!(detect_package_format(octets).is_none());
    }

    #[test]
    fn refuse_un_fichier_texte() {
        assert!(detect_package_format(b"Bonjour, ceci est un fichier texte").is_none());
    }

    #[test]
    fn refuse_un_fichier_vide() {
        assert!(detect_package_format(b"").is_none());
    }

    #[test]
    fn signale_une_erreur_si_le_fichier_n_existe_pas() {
        let chemin = Path::new("/ce/fichier/n/existe/pas.deb");
        assert!(detect_file_format(chemin).is_err());
    }

    #[test]
    fn donne_la_bonne_extension() {
        assert_eq!(PackageType::Deb.get_extension(), "deb");
        assert_eq!(PackageType::Rpm.get_extension(), "rpm");
    }
}