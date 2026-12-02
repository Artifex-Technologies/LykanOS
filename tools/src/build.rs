//! The LykanOS ISO. Runs on Arch Linux (bare metal, a VM or an archlinux container) as root (mkarchiso requires it), after
//! `cargo build --release` in tools/ as a normal user (this program puts that build's other programs into the image):
//!
//!   1. BlackArch's signing key and mirror list on this build host, through BlackArch's own strap.sh, unless present;
//!   2. Labyrinth OS's package signing key trusted on this build host by its full fingerprint: the desktop (Yggdrasil), Sarina
//!      and Heimdall come from Labyrinth's signed repository ([labyrinth] in profile/pacman.conf);
//!   3. CachyOS's signing key trusted by its full fingerprint, and its keyring and mirror list installed, unless its mirror
//!      list is there already: the kernel comes from CachyOS's repository ([cachyos]);
//!   4. a work copy of profile/ with the service links made there and LykanOS's own programs (lykanos-install-cleanup,
//!      lykanos-tool-menu) put in its /usr/local/bin;
//!   5. mkarchiso on that copy.
//!
//! Output: out/*.iso (or $LYKANOS_OUT_DIR). LYKANOS_WORK_DIR and LYKANOS_OUT_DIR move work/ and out/ to another file system
//! (a full BlackArch and desktop pacstrap needs far more room than a CI runner's root disk has; CI points them at its scratch
//! disk).

use std::path::{Path, PathBuf};

/// Labyrinth's package signing key, trusted only by this full fingerprint.
pub const LABYRINTH_FPR: &str = "C9CE784C8BD9B661042075972D3BD4B1E7CD07A5";
const LABYRINTH_KEY_URL: &str =
    "https://raw.githubusercontent.com/Artifex-Technologies/Labyrinth_OS/main/packages/pkgbuilds/labyrinth-keyring/labyrinth.gpg";
const BLACKARCH_STRAP: &str = "https://blackarch.org/strap.sh";
/// CachyOS's package signing key, by its full fingerprint (a short id can be forged), as published at https://cachyos.org and
/// trusted by Labyrinth's build.
pub const CACHYOS_FPR: &str = "882DCFE48E2051D48E2562ABF3B607488DB35A47";
const CACHYOS_REPO: &str = "https://mirror.cachyos.org/repo/x86_64/cachyos";
/// What the build host needs from CachyOS's repository before pacman can read [cachyos].
const CACHYOS_HOST: [&str; 2] = ["cachyos-keyring", "cachyos-mirrorlist"];

/// LykanOS's own programs the image carries in /usr/local/bin, from this crate's build.
pub const PROGRAMS: [&str; 2] = ["lykanos-install-cleanup", "lykanos-tool-menu"];

/// The systemd links made in the work copy, as (link under airootfs/etc/systemd/system, target). They are made here, not
/// kept in git: mkarchiso copies airootfs over the pacstrapped root as it is, and a checkout without symlinks
/// (core.symlinks=false, as this repository's first checkout was) turns a committed link into a text file holding its
/// target, which systemd reads as a broken unit (until 2026-11-07 the login screen, the network and the default target were
/// such files).
pub const LINKS: [(&str, &str); 6] = [
    ("default.target", "/usr/lib/systemd/system/graphical.target"),
    // the login screen: greetd with Yggdrasil's greeter (on the live medium it signs the live user in, greetd.service.d/live.conf)
    (
        "display-manager.service",
        "/usr/lib/systemd/system/greetd.service",
    ),
    (
        "multi-user.target.wants/NetworkManager.service",
        "/usr/lib/systemd/system/NetworkManager.service",
    ),
    (
        "bluetooth.target.wants/bluetooth.service",
        "/usr/lib/systemd/system/bluetooth.service",
    ),
    (
        "multi-user.target.wants/pacman-init.service",
        "/etc/systemd/system/pacman-init.service",
    ),
    ("systemd-firstboot.service", "/dev/null"),
];

/// Where things are: the repository, the work and output folders, and the folder this crate's programs were built in.
pub struct Places {
    pub repo: PathBuf,
    pub work: PathBuf,
    pub out: PathBuf,
    pub programs: PathBuf,
}

/// The work copy of the profile: profile/ copied, the service links made, LykanOS's programs put in /usr/local/bin.
pub fn work_profile(p: &Places) -> Result<PathBuf, String> {
    let dir = p.work.join("profile");
    let _ = std::fs::remove_dir_all(&dir);
    crate::copy_tree(&p.repo.join("profile"), &dir)
        .map_err(|e| format!("could not copy profile/ to {}: {e}", dir.display()))?;
    let sysd = dir.join("airootfs/etc/systemd/system");
    for (link, target) in LINKS {
        let at = sysd.join(link);
        let made = std::fs::create_dir_all(at.parent().unwrap_or(&sysd)).and_then(|_| {
            let _ = std::fs::remove_file(&at);
            std::os::unix::fs::symlink(target, &at)
        });
        made.map_err(|e| format!("could not link {}: {e}", at.display()))?;
    }
    let bin = dir.join("airootfs/usr/local/bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("could not make {}: {e}", bin.display()))?;
    for prog in PROGRAMS {
        let built = p.programs.join(prog);
        if !built.is_file() {
            return Err(format!("{} is not built: run `cargo build --release` in tools/ first (as yourself, not root)", built.display()));
        }
        std::fs::copy(&built, bin.join(prog))
            .map_err(|e| format!("could not put {prog} in the image: {e}"))?;
    }
    Ok(dir)
}

/// The newest file of package `name` in a repository's listing (its HTML): name-VERSION-REL-ARCH.pkg.tar.zst, not a .sig.
pub fn newest(listing: &str, name: &str) -> Option<String> {
    let prefix = format!("{name}-");
    let mut found: Vec<String> = vec![];
    let mut rest = listing;
    while let Some(i) = rest.find(&prefix) {
        let tail = &rest[i..];
        let end = tail
            .find(['"', '\'', '<', '>', ' ', '\n'])
            .unwrap_or(tail.len());
        let file = &tail[..end];
        let version_starts = file[prefix.len()..].starts_with(|c: char| c.is_ascii_digit());
        // the name must not run on into another package's ("cachyos-keyring-" is not "cachyos-keyring-tools-")
        let before = listing.len() - rest.len() + i;
        let whole = before == 0
            || !listing[..before].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-');
        if version_starts && whole && file.ends_with(".pkg.tar.zst") {
            found.push(file.to_string());
        }
        rest = &tail[end.max(1)..];
    }
    found.sort_by(|a, b| version_cmp(a, b));
    found.pop()
}

/// Compares file names as `sort -V` does: runs of digits as numbers, the rest as text.
fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn chunks(s: &str) -> Vec<(bool, &str)> {
        let mut out = vec![];
        let mut start = 0;
        let b = s.as_bytes();
        for i in 1..=b.len() {
            if i == b.len() || b[i].is_ascii_digit() != b[start].is_ascii_digit() {
                out.push((b[start].is_ascii_digit(), &s[start..i]));
                start = i;
            }
        }
        out
    }
    for (x, y) in chunks(a).into_iter().zip(chunks(b)) {
        let o = match (x, y) {
            ((true, x), (true, y)) => x
                .parse::<u128>()
                .unwrap_or(0)
                .cmp(&y.parse::<u128>().unwrap_or(0)),
            ((_, x), (_, y)) => x.cmp(y),
        };
        if o != std::cmp::Ordering::Equal {
            return o;
        }
    }
    a.len().cmp(&b.len())
}

/// Trusts a key on this build host by its full fingerprint: fetched with `fetch`, its fingerprint compared, only then signed
/// locally.
fn trust_key(fpr: &str, who: &str, fetch: &[&str]) -> Result<(), String> {
    if !crate::run_shown(fetch) {
        return Err(format!("could not fetch {who}'s key"));
    }
    let finger = std::process::Command::new("pacman-key")
        .args(["--finger", fpr])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).replace(' ', ""))
        .unwrap_or_default();
    if !finger.contains(fpr) {
        return Err(format!(
            "the {who} key fetched does not have fingerprint {fpr}"
        ));
    }
    if !crate::run_shown(&["pacman-key", "--lsign-key", fpr]) {
        return Err(format!("could not sign {who}'s key locally"));
    }
    Ok(())
}

/// CachyOS's key, keyring and mirror list on this build host, unless its mirror list is there (a CachyOS host has them).
fn cachyos_host() -> Result<(), String> {
    println!("==> CachyOS's key, keyring and mirror list on the build host");
    if Path::new("/etc/pacman.d/cachyos-mirrorlist").exists() {
        println!("    already present");
        return Ok(());
    }
    trust_key(
        CACHYOS_FPR,
        "CachyOS",
        &[
            "pacman-key",
            "--recv-keys",
            CACHYOS_FPR,
            "--keyserver",
            "keyserver.ubuntu.com",
        ],
    )?;
    let listing = std::process::Command::new("curl")
        .args(["-fsSL", &format!("{CACHYOS_REPO}/")])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .ok_or_else(|| format!("could not read {CACHYOS_REPO}/"))?;
    let mut install = vec!["pacman".to_string(), "-U".into(), "--noconfirm".into()];
    for name in CACHYOS_HOST {
        let file = newest(&listing, name)
            .ok_or_else(|| format!("could not find {name} at {CACHYOS_REPO}"))?;
        install.push(format!("{CACHYOS_REPO}/{file}"));
    }
    let argv: Vec<&str> = install.iter().map(String::as_str).collect();
    // pacman checks the packages' signatures against the key just trusted
    if !crate::run_shown(&argv) {
        return Err("could not install CachyOS's keyring and mirror list".into());
    }
    Ok(())
}

/// The whole build: keys on this host, the work profile, mkarchiso.
pub fn build(p: &Places) -> Result<(), String> {
    if !crate::is_root() {
        return Err(
            "run as root (mkarchiso requires it), e.g.: sudo tools/target/release/lykanos-build"
                .into(),
        );
    }
    if crate::which("mkarchiso").is_none() {
        return Err("mkarchiso not found: install archiso (pacman -S --needed archiso)".into());
    }
    if Path::new("/etc/pacman.d/blackarch-mirrorlist").exists() {
        println!("==> BlackArch mirror list already present, skipping strap.sh");
    } else {
        println!("==> Installing BlackArch's keyring and mirror list on this build host");
        let strap = std::env::temp_dir().join("blackarch-strap.sh");
        let strap_s = strap.to_string_lossy();
        if !crate::run_shown(&["curl", "-fsSL", BLACKARCH_STRAP, "-o", &strap_s])
            || !crate::run_shown(&["bash", &strap_s])
        {
            return Err("BlackArch's strap.sh failed".into());
        }
    }
    println!("==> Labyrinth's package signing key on the build host");
    if crate::run_quiet(&["pacman-key", "--list-keys", LABYRINTH_FPR]) {
        println!("    already present");
    } else {
        let key = std::env::temp_dir().join(format!("labyrinth-{}.gpg", std::process::id()));
        let key_s = key.to_string_lossy().into_owned();
        let added = if crate::run_shown(&["curl", "-fsSL", LABYRINTH_KEY_URL, "-o", &key_s]) {
            trust_key(LABYRINTH_FPR, "Labyrinth", &["pacman-key", "--add", &key_s])
        } else {
            Err("could not fetch Labyrinth's key".to_string())
        };
        let _ = std::fs::remove_file(&key);
        added?;
    }
    cachyos_host()?;
    println!("==> Preparing the work copy of profile/");
    let profile = work_profile(p)?;
    println!("==> Running mkarchiso");
    std::fs::create_dir_all(&p.out)
        .map_err(|e| format!("could not make {}: {e}", p.out.display()))?;
    let (iso_work, out, prof) = (
        p.work.join("iso"),
        p.out.to_string_lossy().into_owned(),
        profile.to_string_lossy().into_owned(),
    );
    if !crate::run_shown(&[
        "mkarchiso",
        "-v",
        "-w",
        &iso_work.to_string_lossy(),
        "-o",
        &out,
        &prof,
    ]) {
        return Err("mkarchiso failed".into());
    }
    println!("==> Done: {out}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every security tool of the image's core is in the rule that keeps Heimdall's package scan away from it: a tool added to
    /// the core without it would raise a critical alert for files ClamAV knows on purpose.
    #[test]
    fn the_package_scan_leaves_out_every_tool_of_the_core() {
        let names = |text: &str| -> Vec<String> {
            text.lines()
                .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let packages = include_str!("../../profile/packages.x86_64");
        let start = packages
            .find("# --- security tooling")
            .expect("the core's section");
        let core = &packages[start..];
        let core = &core[..core[1..].find("\n# ---").map_or(core.len(), |i| i + 1)];
        let tools: Vec<String> = names(core)
            .into_iter()
            .filter(|n| n != "blackarch-keyring")
            .collect();
        assert!(tools.len() >= 20, "{tools:?}");
        let rules = names(include_str!(
            "../../profile/airootfs/etc/heimdall/pkgscan-skip.d/lykanos.conf"
        ));
        for t in &tools {
            assert!(
                rules.contains(t),
                "{t} is in the core but not in lykanos.conf"
            );
        }
        // a rule is a package name (Heimdall ignores, and says, any other line)
        for r in &rules {
            assert!(
                r.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"@._+-".contains(&c)),
                "{r}"
            );
        }
    }

    #[test]
    fn every_session_may_go_back_to_normal_priority() {
        let lines: Vec<&str> =
            include_str!("../../profile/airootfs/etc/security/limits.d/20-lykanos-nice.conf")
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect();
        let words: Vec<Vec<&str>> = lines
            .iter()
            .map(|l| l.split_whitespace().collect())
            .collect();
        assert_eq!(
            words,
            [vec!["*", "-", "nice", "0"]],
            "RLIMIT_NICE 20 for every sign-in, nothing else"
        );
    }

    #[test]
    fn the_newest_package_in_a_listing() {
        let listing = r#"<a href="cachyos-keyring-20240331-1-any.pkg.tar.zst">x</a>
<a href="cachyos-keyring-20240331-1-any.pkg.tar.zst.sig">x</a>
<a href="cachyos-keyring-20251210-1-any.pkg.tar.zst">x</a>
<a href="cachyos-keyring-tools-99999999-1-any.pkg.tar.zst">x</a>
<a href="cachyos-mirrorlist-18-1-any.pkg.tar.zst">x</a>
<a href="cachyos-mirrorlist-9-1-any.pkg.tar.zst">x</a>
<a href="cachyos-v3-mirrorlist-22-1-any.pkg.tar.zst">x</a>"#;
        assert_eq!(
            newest(listing, "cachyos-keyring").as_deref(),
            Some("cachyos-keyring-20251210-1-any.pkg.tar.zst")
        );
        assert_eq!(
            newest(listing, "cachyos-mirrorlist").as_deref(),
            Some("cachyos-mirrorlist-18-1-any.pkg.tar.zst"),
            "18 after 9"
        );
        assert_eq!(newest(listing, "cachyos-hello"), None);
    }

    #[test]
    fn the_work_profile_has_the_links_and_the_programs() {
        let base = std::env::temp_dir().join(format!("lykanos-build-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let repo = base.join("repo");
        std::fs::create_dir_all(repo.join("profile/airootfs/etc")).unwrap();
        std::fs::write(repo.join("profile/profiledef.sh"), "iso_name=\"lykanos\"\n").unwrap();
        std::fs::write(repo.join("profile/airootfs/etc/hostname"), "lykanos\n").unwrap();
        let programs = base.join("target");
        std::fs::create_dir_all(&programs).unwrap();
        let places = Places {
            repo: repo.clone(),
            work: base.join("work"),
            out: base.join("out"),
            programs: programs.clone(),
        };
        let missing = work_profile(&places).unwrap_err();
        assert!(
            missing.contains("lykanos-install-cleanup is not built"),
            "{missing}"
        );
        for prog in PROGRAMS {
            std::fs::write(programs.join(prog), format!("binary {prog}")).unwrap();
        }
        let dir = work_profile(&places).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("profiledef.sh")).unwrap(),
            "iso_name=\"lykanos\"\n"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join("airootfs/etc/hostname")).unwrap(),
            "lykanos\n"
        );
        for (link, target) in LINKS {
            assert_eq!(
                std::fs::read_link(dir.join("airootfs/etc/systemd/system").join(link)).unwrap(),
                Path::new(target)
            );
        }
        for prog in PROGRAMS {
            assert_eq!(
                std::fs::read_to_string(dir.join("airootfs/usr/local/bin").join(prog)).unwrap(),
                format!("binary {prog}")
            );
        }
        // made again over an old copy: the same
        assert_eq!(work_profile(&places).unwrap(), dir);
        let _ = std::fs::remove_dir_all(&base);
    }
}
