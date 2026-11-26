// Tout ce qui pilote Podman : vérifier, créer les conteneurs, installer les paquets.
use std::path::Path;
use std::process::Command;
use crate::distro::Distro;
use crate::format::PackageType;


fn container_exists(name: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let status = Command::new("podman").args(["container", "exists", name]).status()?;
    Ok(status.success())
}

pub fn ensure_container(distro: &Distro) -> Result<(), Box<dyn std::error::Error>> {
    let name = distro.container_name();
    if container_exists(name)? {
        return Ok(());
    }

    println!("Il n'y a pas encore de container compatible créé pour ce paquet. ");
    println!("Création du container...");

    let status = Command::new("podman").args(["run", "-d", "--name", name, distro.image(), "sleep", "infinity"]).status()?;

    if !status.success() {
        return Err("Impossible de créer le conteneur".into());
    }

    if matches!(distro, Distro::Debian | Distro::Ubuntu) {
        println!("Mise à jour des dépôts...");
        let status = Command::new("podman").args(["exec", name, "apt-get", "update"]).status()?;
        if !status.success() {
            return Err("Impossible de mettre à jour les dépôts".into());
        }
    }

    Ok(())
}

pub fn install_package(distro: &Distro, format: &PackageType, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let name = distro.container_name();
    let dest = format!("/tmp/paquet.{}", format.get_extension());
    let target = format!("{}:{}", name, dest);

    //copier le fichier dans le conteneur
    println!("Copie du paquet dans le conteneur...");
    let status = Command::new("podman")
        .arg("cp")
        .arg(path)
        .arg(&target)
        .status()?;

    if !status.success() {
        return Err("Impossible de copier le paquet dans le conteneur".into());
    }

    //installer le paquet
    println!("Installation du paquet...");
    let status = Command::new("podman")
        .args(["exec", name, distro.package_manager(), "install", "-y", dest.as_str()])
        .status()?;

    if !status.success() {
        return Err("L'installation du paquet a échoué".into());
    }

    Ok(())
}

pub fn read_deb_version(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    ensure_container(&Distro::Debian)?;
    let name = Distro::Debian.container_name();
    let dest = "/tmp/inspect.deb";
    let target = format!("{}:{}", name, dest);

    let status = Command::new("podman")
        .arg("cp")
        .arg(path)
        .arg(&target)
        .status()?;

    if !status.success() {
        return Err("Impossible de copier le paquet pour l'inspecter".into());
    }

    let output = Command::new("podman")
        .args(["exec", name, "dpkg-deb", "-f", dest, "Version"])
        .output()?;

    if !output.status.success() {
        return Err("Impossible de lire la version du paquet".into());
    }

    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(version)
}
