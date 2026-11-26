// La distro du conteneur dans lequel on installe un paquet.
use std::path::Path;
use crate::container::read_deb_version;
use crate::format::PackageType;

#[derive(Debug)]
pub enum Distro {
    Debian,
    Ubuntu,
    Fedora,
}

impl Distro {
    pub fn container_name(&self) -> &'static str {
        match self {
            Distro::Debian => "sled-debian",
            Distro::Ubuntu => "sled-ubuntu",
            Distro::Fedora => "sled-fedora",
        }
    }

    pub fn image(&self) -> &'static str {
        match self {
            Distro::Debian => "docker.io/library/debian:stable-slim",
            Distro::Ubuntu => "docker.io/library/ubuntu:26.04",
            Distro::Fedora => "registry.fedoraproject.org/fedora",
        }
    }

    pub fn package_manager(&self) -> &'static str {
        match self {
            Distro::Debian => "apt-get",
            Distro::Ubuntu => "apt-get",
            Distro::Fedora => "dnf",
        }
    }
}

pub fn choose_distro(format: &PackageType, path: &Path) -> Result<Distro, Box<dyn std::error::Error>> {
    match format {
        PackageType::Rpm => Ok(Distro::Fedora),
        PackageType::Deb => {
            let version = read_deb_version(path)?;
            // un if … else qui renvoie Ubuntu ou Debian
            if version.contains("ubuntu"){
                Ok(Distro::Ubuntu)
            } else {
                Ok(Distro::Debian)
            }
        }
    }
}