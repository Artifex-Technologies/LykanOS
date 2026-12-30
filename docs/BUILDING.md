# Building the ISO

The short version is the [README](../README.md).

Building requires an Arch Linux (or Arch container) environment with
`archiso` and Rust installed — it will not run on Windows/macOS directly. See
[tools/src/build.rs](../tools/src/build.rs) and
[ARCHITECTURE.md](ARCHITECTURE.md) for details.

```bash
sudo pacman -S --needed archiso curl git rust
git clone https://github.com/Artifex-Technologies/LykanOS.git
cd LykanOS

# LykanOS's own programs, as yourself; then the ISO as root (mkarchiso requires it)
(cd tools && cargo build --release --locked)
sudo tools/target/release/lykanos-build
```

No package is built locally: every package comes from a repository; only LykanOS's own three programs are built (`tools/`,
Rust). `lykanos-build` installs BlackArch's key (BlackArch's `strap.sh`), trusts the Labyrinth package key and CachyOS's (the
kernel is CachyOS's; each fetched, then checked against its full fingerprint before it is signed locally), makes the systemd service links in a work copy of the
profile, puts `lykanos-install-cleanup` and `lykanos-tool-menu` in its `/usr/local/bin` and runs `mkarchiso`. Until 2026-11-07 a first
step built `sarina-git` into a local package repository from `packages/sarina`, a copy of Sarina that had been
removed on 2026-10-08.

The resulting ISO is written to `out/`. Set `LYKANOS_WORK_DIR` and
`LYKANOS_OUT_DIR` to put the build tree and output on a different filesystem
(CI uses this to reach a larger disk). CI keeps each ISO it builds as the
workflow artifact `lykanos-iso`.

### Building under WSL

On Windows, WSL2 with an Arch distribution works. **Clone into the WSL
filesystem** (`~/`), never `/mnt/c`: Windows drives don't preserve Unix
permissions, and a build tree there would also try to sync to OneDrive.

## How it is tested

Every change to the profile, the packages or the build scripts builds the whole ISO from scratch in
the `Build ISO` workflow (an Arch container, `mkarchiso`, the image kept as a download), so a package that is missing or
does not install fails there. Booting that image in a VM and installing it are not automated yet; what has and has not been
checked is written down in [INSTALLER.md](INSTALLER.md).

## Repository layout

```text
LykanOS/
├── profile/                  # archiso profile used to build the live/install ISO
│   ├── profiledef.sh         # ISO metadata (name, label, boot modes, etc.)
│   ├── packages.x86_64       # package list installed into the ISO/target system
│   ├── pacman.conf           # repos for the build: core/extra/multilib + [blackarch] + [labyrinth]
│   ├── syslinux/, efiboot/   # releng's boot menus (BIOS and UEFI) with LykanOS's names
│   └── airootfs/             # files overlaid onto the live system's root (greetd, Yggdrasil integration files, the
│                             #   installed system's pacman.conf, the tool menu's pacman hook, Heimdall's switch
│                             #   files, Agora's LykanOS catalog, logo, icon, wallpaper)
├── assets/logo/              # the logo: my picture (lykanos-original.jpg), its straightened outline and the colour set
├── docs/                     # ARCHITECTURE.md, DESKTOP.md (Yggdrasil), INSTALLER.md, YGGDRASIL_MOVE.md
├── tools/                    # LykanOS's own programs, in Rust: lykanos-build (the ISO), lykanos-install-cleanup (the
│                             #   installer's last step in the new system), lykanos-tool-menu (the tools' menu entries),
│                             #   lykanos-art (the logo set and the wallpaper, made on my computer)
├── CLAUDE.md                 # Guidance for AI agents working in this repo
├── THIRD_PARTY_NOTICES.md    # what is adapted from other projects
└── .github/workflows/        # CI: builds the ISO and keeps it as a workflow artifact
```
