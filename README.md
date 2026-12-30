<p align="center"><img src="assets/logo/lykanos-duo.png" width="180" alt="LykanOS logo: a wolf's head made of a maze"></p>

<h1 align="center">LykanOS</h1>

<p align="center">An Arch-based system for security research and authorized penetration testing, with a desktop you would want<br>
to use every day.</p>

<p align="center">
  <a href="#build-it">Build it</a> ·
  <a href="docs/OVERVIEW.md">The whole idea</a> ·
  <a href="docs/DESKTOP.md">The desktop</a> ·
  <a href="docs/INSTALLER.md">Installing</a>
</p>

<p align="center">
  <a href="https://github.com/Artifex-Technologies/LykanOS/actions/workflows/build-iso.yml"><img src="https://github.com/Artifex-Technologies/LykanOS/actions/workflows/build-iso.yml/badge.svg" alt="Build ISO"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue.svg" alt="License"></a>
</p>

> **Early.** The ISO builds, but it has not been started or installed yet, not even in a virtual machine. There is no release to
> download, and this is not a system to rely on today.

## What it is made of

| | |
| --- | --- |
| [Arch Linux](https://archlinux.org/) | the base: always current |
| [BlackArch](https://github.com/BlackArch/blackarch) | the catalog of security tools, added as a repository |
| [Yggdrasil](https://github.com/Artifex-Technologies/Yggdrasil) | the desktop, the same as in [Labyrinth OS](https://github.com/Artifex-Technologies/Labyrinth_OS), in LykanOS's own colors |
| [Heimdall](https://github.com/Artifex-Technologies/Heimdall) | the security monitor, off until its rules are tested with the tools |
| [Sarina](https://github.com/Artifex-Technologies/Sarina) | the assistant, to pick tools and to make sense of what they print |

## What makes it different

- **Few tools, chosen by hand.** 26 of them come with the system, for recon, capture, wireless, passwords, web, exploitation, reverse
  engineering, and forensics. The rest is one install away.
- **Works without a network.** The live system is meant for places where there is none.
- **Tools you can find.** Each installed one gets an entry in the start menu's Security folder.
- **The desktop and its updates come from Labyrinth OS,** signed, on the same day.

It is for work you have permission to do.

## Build it

On Arch Linux, or in an Arch container:

```bash
sudo pacman -S --needed archiso curl git rust
git clone https://github.com/Artifex-Technologies/LykanOS.git && cd LykanOS

(cd tools && cargo build --release --locked)      # LykanOS's own programs, as yourself
sudo tools/target/release/lykanos-build           # the ISO, into out/
```

The live system has an **Install LykanOS** launcher. It copies the live system to the disk, encrypted if you like, and needs no network,
but a UEFI computer.

## More

| | |
| --- | --- |
| Why another security system, and what is not there yet | [Overview](docs/OVERVIEW.md) |
| Building in detail, also on Windows with WSL | [Building](docs/BUILDING.md) |
| How it is put together | [Architecture](docs/ARCHITECTURE.md) |
| LykanOS's own tools and their repository | [Tools](docs/TOOLS.md) |
| For other programs | [Contracts](docs/CONTRACTS.md) |
| What is adapted from other projects | [Notices](THIRD_PARTY_NOTICES.md) |

<details>
<summary><b>The Artifex Ecosystem</b></summary>

| Repository | What it is |
| --- | --- |
| [Labyrinth_OS](https://github.com/Artifex-Technologies/Labyrinth_OS) | privacy- and security-first Linux distribution (CachyOS-based), made for gaming too |
| [LykanOS](https://github.com/Artifex-Technologies/LykanOS) | **this repository**: the security edition, built on the same desktop and tools |
| [Yggdrasil](https://github.com/Artifex-Technologies/Yggdrasil) | the desktop environment both systems use (panel, Settings, Agora, Minos, the compositor) |
| [Sarina](https://github.com/Artifex-Technologies/Sarina) | optional local AI assistant that runs on this computer |
| [Heimdall](https://github.com/Artifex-Technologies/Heimdall) | the security agent: watches the computer, its network and Sarina |
| [Limbo](https://github.com/Artifex-Technologies/Limbo) | disposable sandboxes for apps, Windows programs and untrusted files |
| [Kairos](https://github.com/Artifex-Technologies/Kairos) | frame generation for games (a Vulkan layer) |
| [Argus_App](https://github.com/Artifex-Technologies/Argus_App) | desktop console for the Flipper Zero (a qFlipper fork) |
| [Argus_Firmware](https://github.com/Artifex-Technologies/Argus_Firmware) | Flipper Zero firmware fork |
| [Daedalus_CAD](https://github.com/Artifex-Technologies/Daedalus_CAD) | 3D modelling and CAD (SketchUp-style) |
| [Icarus](https://github.com/Artifex-Technologies/Icarus) | vehicle diagnostics and tuning |

</details>
