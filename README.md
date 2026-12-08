# Sled

## What is Sled?

Sled is a tool that lets you install any package on any distribution by using containers. This means you can install a .deb on Fedora or on Arch.

## Why Sled?

Much more advanced projects already exist, such as AppImage or Flatpak. However, the main goal of Sled is to improve my programming skills and my knowledge of containers. The secondary goal is to try to solve problems with existing technologies. With Sled, there is no need to wait for someone to create a Flatpak: you can use the package that is already available.

Distrobox already solves part of the problem, but it still requires many manual steps.

## How it works

The user gives a package to Sled. Sled detects its format automatically, installs it in the image of the right distribution family, then exports it as a native app.

## Commands

| Command | Purpose | Example |
| --- | --- | --- |
| `install` | Installs a local package in the right container | `sled install app.deb` |

## Roadmap

The prototype (v0.1) works. This roadmap aims to take the project to a stable v1 in eight phases, then to open the door to Windows apps with Wine.

## Current status

The prototype installs a .deb or .rpm package in the right container and makes it usable as a native app. In practice, it can already:

- recognize a .deb or a .rpm from its signature, with automated tests;
- choose between Debian, Ubuntu and Fedora by reading the version of a .deb;
- create the container if it is missing, with access to the display (Wayland and X11), sound, the graphics card and the home folder;
- install the package and its dependencies;
- export visible apps to the KDE Plasma and rofi launchers, with one launch script per app.

What is mostly missing: keeping track of what is installed, uninstalling, isolating apps and following the desktop theme.

## Coming next

### v0.2 - Foundations

Keep track of installed applications, list them, uninstall them, and add a command to launch an app from the command line. All of this without leaving unnecessary leftover files.

### v0.3 - Arch packages (no AUR)

Add Arch packages to the supported packages. However, packages from the AUR will not be supported, for security reasons.

### v0.4 - Desktop integration and theming

Make applications installed with Sled use the user's current system theme: same theme, same colors, same fonts.

### v0.5 - Disk space optimization

Make Sled and the applications installed with it take up as little disk space as possible. This will involve lighter images and a cleanup command.

### v0.6 to v0.7 - Isolation, level by level

To improve security, Sled will need to isolate applications properly, without breaking what makes Sled useful.

### v0.8 - Double-click installer

Allow packages to be installed by double-clicking their icon. This will open a small installation window, to make Sled more intuitive for less experienced users.

### v0.9 - GNOME support

For now, Sled works on KDE, but the plan is to make it compatible with more desktop environments later.

### v1.0 - The future of the app

In the future, I would like Sled to also install Windows applications with Wine, and macOS applications with Darling once it is more mature.
