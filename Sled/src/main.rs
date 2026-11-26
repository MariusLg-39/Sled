use clap::{Parser, Subcommand};
use std::fs::File;
use std::io::Read;
use std::path::{PathBuf};

#[derive(Parser)]
#[command(name="Sled", version, about = "Installeur de paquet universel")]
struct Cli {
    #[command(subcommand)]
    command: Commands
}

#[derive(Debug)]
enum PackageType {
    Deb,
    Rpm,
}

#[derive(Subcommand)]
enum Commands{
    ///Donne des information sur le paquet
    Info{ path: PathBuf },
}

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
    return None;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Info{path} => {
            let mut fichier = File::open(&path)?; //ouverture du fichier
            let mut tampon = [0u8; 32]; //création du tampon de 32 octets
            let n = fichier.read(&mut tampon)?; //lecture du début du fichier
            match detect_package_format(&tampon[..n])  {
                Some(PackageType::Rpm) => println!("paquet RPM"),
                Some(PackageType::Deb) => println!("paquet Deb"),
                None => println!("paquet inconnue"),
            };
        }
    }
    Ok(())
}
