mod container;
mod format;
mod distro;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use distro::Distro;
use container::{ensure_container, install_package};
use format::{detect_file_format, PackageType};

#[derive(Parser)]
#[command(name = "Sled", version, about = "Installeur de paquet universel")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Donne des informations sur le paquet
    Info { path: PathBuf },
    /// Installe un paquet dans le bon conteneur
    Install { path: PathBuf },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Info { path } => {
            match detect_file_format(&path)? {
                Some(PackageType::Rpm) => println!("paquet RPM"),
                Some(PackageType::Deb) => println!("paquet Deb"),
                None => println!("paquet inconnu"),
            }
        }
        Commands::Install { path } => {
            match detect_file_format(&path)? {
                Some(format) => {
                    let distro = match format {
                        PackageType::Deb => Distro::Debian,
                        PackageType::Rpm => Distro::Fedora,
                    };
                    ensure_container(&distro)?;
                    install_package(&distro, &format, &path)?;
                    println!("Paquet installé avec succès dans {} !", distro.container_name());
                }
                None => println!("paquet inconnu"),
            }
        }
    }
    Ok(())
}