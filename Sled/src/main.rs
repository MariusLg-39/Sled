mod container;
mod format;
mod distro;
mod export;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use distro::choose_distro;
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
                    let distro = choose_distro(&format, &path)?;
                    println!("Distro choisie : {:?}", distro);
                    ensure_container(&distro)?;
                    let before = export::list_desktop_files(distro.container_name())?;
                    install_package(&distro, &format, &path)?;
                    let after = export::list_desktop_files(distro.container_name())?;

                    let nouvelles = export::new_desktop_files(&before, &after);
                    for fichier in &nouvelles {
                        let contenu = export::read_desktop_file(distro.container_name(), fichier)?;
                        if export::is_visible_app(&contenu) {
                            export::export_app(distro.container_name(), fichier, &contenu)?;
                        }
                    }
                    export::refresh_menus();
                    println!("Paquet installé avec succès dans {} !", distro.container_name());
                }
                None => println!("paquet inconnu"),
            }
        }
    }
    Ok(())
}