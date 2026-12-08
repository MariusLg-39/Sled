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
        println!("Le conteneur adéquat existe déjà.");
        return Ok(());
    }

    println!("Il n'y a pas encore de conteneur compatible créé pour ce paquet.");
    println!("Création du conteneur...");

    // Lire les informations de la session
    let home = std::env::var("HOME")?;
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")?;

    // Construire la liste des arguments
    let mut args: Vec<String> = Vec::new();
    args.push("run".to_string());
    args.push("-d".to_string());
    args.push("--name".to_string());
    args.push(name.to_string());
    args.push("--userns=keep-id".to_string());
    args.push("--security-opt".to_string());
    args.push("label=disable".to_string());
    args.push("--device".to_string());
    args.push("/dev/dri".to_string());
    args.push("-e".to_string());
    args.push("WAYLAND_DISPLAY".to_string());
    args.push("-e".to_string());
    args.push("DISPLAY".to_string());
    args.push("-e".to_string());
    args.push("XDG_RUNTIME_DIR".to_string());
    args.push("-v".to_string());
    args.push(format!("{}:{}", runtime_dir, runtime_dir));
    args.push("-v".to_string());
    args.push("/tmp/.X11-unix:/tmp/.X11-unix".to_string());

    // Le dossier personnel, partagé au même chemin
    args.push("-v".to_string());
    args.push(format!("{}:{}", home, home));

    // X11 : le jeton d'autorisation, seulement s'il existe
    if let Ok(xauth) = std::env::var("XAUTHORITY") {
        args.push("-e".to_string());
        args.push("XAUTHORITY".to_string());
        args.push("-v".to_string());
        args.push(format!("{}:{}:ro", xauth, xauth));
    }

    // Les applis Electron choisissent seules entre Wayland et X11
    args.push("-e".to_string());
    args.push("ELECTRON_OZONE_PLATFORM_HINT=auto".to_string());

    // L'image et la commande viennent toujours en dernier
    args.push(distro.image().to_string());
    args.push("sleep".to_string());
    args.push("infinity".to_string());

    let status = Command::new("podman").args(&args).status()?;

    if !status.success() {
        return Err("Impossible de créer le conteneur".into());
    }

    if matches!(distro, Distro::Debian | Distro::Ubuntu) {
        println!("Mise à jour des dépôts...");
        let status = Command::new("podman").args(["exec", "-u", "root", name, "apt-get", "update"]).status()?;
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
        .args(["exec", "-u", "root", name, distro.package_manager(), "install", "-y", dest.as_str()])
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
        .args(["exec", "-u", "root", name, "dpkg-deb", "-f", dest, "Version"])
        .output()?;

    if !output.status.success() {
        return Err("Impossible de lire la version du paquet".into());
    }

    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(version)
}
