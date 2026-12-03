use std::process::Command;
use std::fs;
use std::os::unix::fs::PermissionsExt;
pub fn list_desktop_files(name: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let output = Command::new("podman")
        .args(["exec", name, "ls", "/usr/share/applications"])
        .output()?;

    // Le dossier peut ne pas exister encore dans une image neuve
    if !output.status.success() {
        return Ok(Vec::new());
    }

    let texte = String::from_utf8_lossy(&output.stdout);
    let fichiers = texte.lines().filter(|ligne| ligne.ends_with(".desktop")).map(|ligne| ligne.to_string()).collect();

    Ok(fichiers)
}

pub fn new_desktop_files(before: &[String], after: &[String]) -> Vec<String> {
    after.iter().filter(|fichier| !before.contains(fichier)).cloned().collect()
}

pub fn read_desktop_file(name: &str, file: &str) -> Result<String, Box<dyn std::error::Error>> {
    let chemin = format!("/usr/share/applications/{}", file);
    let output = Command::new("podman")
        .args(["exec", name, "cat", chemin.as_str()])
        .output()?;

    if !output.status.success() {
        return Err("Impossible de lire la fiche .desktop".into());
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn is_visible_app(contenu: &str) -> bool {
    let est_une_appli = contenu.lines().any(|ligne| ligne.trim() == "Type=Application");
    let est_masquee = contenu.lines().any(|ligne| ligne.trim() == "NoDisplay=true" || ligne.trim() == "Hidden=true");
    est_une_appli && !est_masquee
}

fn exec_command(contenu: &str) -> Option<String> {
    let ligne = contenu.lines().find(|l| l.starts_with("Exec="))?;
    let commande = ligne.strip_prefix("Exec=")?;
    let mots: Vec<&str> = commande.split_whitespace().filter(|mot| !mot.starts_with('%')).collect();
    Some(mots.join(" "))
}

fn write_launcher(container: &str, app: &str, commande: &str) -> Result<String, Box<dyn std::error::Error>> {
    let home = std::env::var("HOME")?;
    let dossier = format!("{}/.local/bin", home);
    fs::create_dir_all(&dossier)?;

    let chemin = format!("{}/sled-{}", dossier, app);
    let script = format!(
        "#!/bin/sh\npodman start {c} > /dev/null 2>&1\nexec podman exec {c} {cmd} \"$@\"\n",
        c = container,
        cmd = commande,
    );

    fs::write(&chemin, script)?;
    fs::set_permissions(&chemin, fs::Permissions::from_mode(0o755))?;
    Ok(chemin)
}

fn write_desktop(contenu: &str, app: &str, launcher: &str) -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var("HOME")?;
    let dossier = format!("{}/.local/share/applications", home);
    fs::create_dir_all(&dossier)?;

    let lignes: Vec<String> = contenu
        .lines()
        .filter(|l| !l.starts_with("TryExec="))
        .map(|l| {
            if l.starts_with("Exec=") {
                format!("Exec={} %U", launcher)
            } else {
                l.to_string()
            }
        })
        .collect();

    let chemin = format!("{}/sled-{}.desktop", dossier, app);
    fs::write(chemin, lignes.join("\n"))?;
    Ok(())
}

pub fn export_app(container: &str, fichier: &str, contenu: &str) -> Result<(), Box<dyn std::error::Error>> {
    let commande = exec_command(contenu).ok_or("Pas de ligne Exec dans la fiche")?;
    let app = fichier.trim_end_matches(".desktop");
    let launcher = write_launcher(container, app, &commande)?;
    write_desktop(contenu, app, &launcher)?;
    println!("Appli exportée : {}", app);
    Ok(())
}

pub fn refresh_menus() {
    let _ = Command::new("kbuildsycoca6").status();
}