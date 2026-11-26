// La distro du conteneur dans lequel on installe un paquet.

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