// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Where Heart lives on a computer, and where the tools are that it calls.
//!
//! Heart's own part is small. The compiler is Blood's, and [`BLOOD`] is the one this Heart was tried with: `heart setup`
//! fetches exactly that one, from Blood's own release, and takes it only if its SHA-256 is the one written here.
//!
//! Ordinary Rust, like the rest of this command: it finds files and starts programs. What is proved about Heart is in
//! `heart-verified`.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The Blood compiler this Heart was tried with.
pub const BLOOD: &str = "0.0.30";

/// One of Blood's own archives of it.
#[derive(Debug, PartialEq, Eq)]
pub struct Archive {
    /// As Rust names the system and the processor.
    pub system: (&'static str, &'static str),
    pub name: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

pub const ARCHIVES: [Archive; 3] = [
    Archive {
        system: ("macos", "aarch64"),
        name: "blood-0.0.30-macos-arm64.tar.gz",
        bytes: 130_740_091,
        sha256: "302e8fa1c7cdf15822870f8c4577eb7fd1f4796f06beedba6f545f2ac55007ed",
    },
    Archive {
        system: ("linux", "x86_64"),
        name: "blood-0.0.30-linux-x86_64.tar.gz",
        bytes: 136_224_757,
        sha256: "634709a5df3dcea0b6922ad6d48c426cfe92987f1457c4a13e678ab4915cf1ab",
    },
    Archive {
        system: ("linux", "aarch64"),
        name: "blood-0.0.30-linux-arm64.tar.gz",
        bytes: 132_586_960,
        sha256: "db755c912a1de54152ba1cb7bebcc0cf7266356416df4f29e650df3bae96a387",
    },
];

impl Archive {
    /// The one for this computer.
    pub fn here() -> Option<&'static Archive> {
        ARCHIVES.iter().find(|a| a.system == (env::consts::OS, env::consts::ARCH))
    }

    pub fn address(&self) -> String {
        format!("https://github.com/anomalyco/blood/releases/download/v{BLOOD}/{}", self.name)
    }
}

/// Whether this processor has the instructions that Blood's compiler is made of. On x86-64 that is what Intel's have since
/// 2013 (Haswell) and AMD's since 2017 (Zen); an older one would only say "illegal instruction".
pub fn new_enough() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::is_x86_feature_detected as has;
        has!("avx2") && has!("bmi1") && has!("bmi2") && has!("fma") && has!("f16c") && has!("lzcnt") && has!("movbe")
    }
    #[cfg(not(target_arch = "x86_64"))]
    true
}

pub fn user() -> Option<PathBuf> {
    env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Heart's folder: `~/.heart`, or what `HEART_HOME` says.
pub fn home() -> Option<PathBuf> {
    env::var_os("HEART_HOME").filter(|h| !h.is_empty()).map(PathBuf::from).or_else(|| user().map(|u| u.join(".heart")))
}

/// What Heart can make again at any time, beside the compiler's `~/.cache/blood`.
pub fn cache() -> Option<PathBuf> {
    let named = env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|c| c.is_absolute());
    named.or_else(|| user().map(|u| u.join(".cache"))).map(|c| c.join("heart"))
}

/// Who looks after this Heart, when somebody else put it here: `brew`, from the file that Homebrew starts it with. Then
/// Heart neither copies itself nor touches the shell's files, and leaves updating and removing to them.
pub fn keeper() -> Option<String> {
    env::var("HEART_KEEPER").ok().filter(|k| !k.is_empty())
}

/// Where `heart setup` puts the compiler.
pub fn compiler_folder(home: &Path) -> PathBuf {
    home.join("compiler").join(format!("blood-{BLOOD}"))
}

/// The program `name` in the first folder of `PATH` that has one.
pub fn on_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?).map(|folder| folder.join(name)).find(|p| is_program(p))
}

/// LLVM's programs as Linux packages name and place them, the newest first: `clang-18` on the path, or
/// `/usr/lib/llvm-18/bin/clang`.
fn numbered(name: &'static str) -> impl Iterator<Item = PathBuf> {
    (16..=40).rev().flat_map(move |n| {
        let placed = PathBuf::from(format!("/usr/lib/llvm-{n}/bin/{name}"));
        on_path(&format!("{name}-{n}")).into_iter().chain([placed])
    })
}

pub fn is_program(path: &Path) -> bool {
    let Ok(what) = path.metadata() else { return false };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        what.is_file() && what.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    what.is_file()
}

/// What a program says first when asked with `args`, if it can be started at all.
pub fn says(program: &Path, args: &[&str]) -> Option<String> {
    let said = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&said.stdout);
    text.lines().next().map(str::to_string).filter(|_| said.status.success())
}

/// The version in `blood 0.0.30 (#76630ce8, …)`.
pub fn version_of(compiler: &Path) -> Option<String> {
    says(compiler, &["--version"])?.strip_prefix("blood ")?.split_whitespace().next().map(str::to_string)
}

/// A named compiler comes first, then Heart's own, then one of Blood's that is already here: the version Heart was tried
/// with before any other.
pub fn compiler() -> Option<PathBuf> {
    let named = ["HEART_COMPILER_BIN", "BLOOD_BIN"].into_iter().filter_map(env::var_os).map(PathBuf::from);
    let own = home().map(|h| compiler_folder(&h).join("blood"));
    let theirs = user().map(|u| u.join(".blood"));
    let tried = theirs.as_ref().map(|b| b.join("toolchains").join(format!("v{BLOOD}")).join("blood"));
    let other = theirs.map(|b| b.join("bin/blood"));
    named.chain(own).chain(tried).chain(other).find(|p| is_program(p)).or_else(|| on_path("blood"))
}

/// A C compiler, which Blood needs to make a program for this computer.
#[derive(Debug, PartialEq, Eq)]
pub enum Clang {
    Good { at: PathBuf, says: String },
    Old { at: PathBuf, says: String },
    None,
}

/// What Blood 0.0.30 asks for: Clang 16, or 18 on ARM; of Apple's own, 17.
pub fn good_clang(says: &str, arch: &str) -> bool {
    let Some(at) = says.find("clang version ") else { return false };
    let major: u32 = says[at + 14..].split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()).unwrap_or(0);
    major >= match (says.starts_with("Apple"), arch) {
        (true, _) => 17,
        (false, "aarch64") => 18,
        (false, _) => 16,
    }
}

pub fn clang() -> Clang {
    let named = env::var_os("BLOOD_CC").map(PathBuf::from);
    let brew = ["/opt/homebrew/opt/llvm/bin/clang", "/home/linuxbrew/.linuxbrew/opt/llvm/bin/clang"].map(PathBuf::from);
    let mut old = Clang::None;
    for at in named.into_iter().chain(on_path("clang")).chain(brew).chain(numbered("clang")).filter(|p| is_program(p)) {
        // Without Apple's tools, /usr/bin/clang is a door that opens a window asking to install them. Ask first.
        if env::consts::OS == "macos" && at == Path::new("/usr/bin/clang") && says(Path::new("/usr/bin/xcode-select"), &["-p"]).is_none() {
            continue;
        }
        let Some(words) = says(&at, &["--version"]) else { continue };
        if good_clang(&words, env::consts::ARCH) {
            return Clang::Good { at, says: words };
        }
        if old == Clang::None {
            old = Clang::Old { at, says: words };
        }
    }
    old
}

/// A linker for WebAssembly: a named one, one on the path or in the usual places, or the one that comes with Rust.
pub fn wasm_linker() -> Option<PathBuf> {
    let named = env::var_os("BLOOD_WASM_LD").map(PathBuf::from);
    let usual = ["/opt/homebrew/bin", "/opt/homebrew/opt/lld/bin", "/opt/homebrew/opt/llvm/bin", "/usr/local/bin", "/home/linuxbrew/.linuxbrew/bin"]
        .map(|folder| Path::new(folder).join("wasm-ld"));
    let found = named.into_iter().chain(on_path("wasm-ld")).chain(usual).chain(numbered("wasm-ld")).find(|p| is_program(p));
    found.or_else(|| {
        let rustup = env::var_os("RUSTUP_HOME").map(PathBuf::from).or_else(|| user().map(|u| u.join(".rustup")))?;
        let folders = |at: PathBuf| at.read_dir().ok().into_iter().flatten().flatten().map(|e| e.path());
        folders(rustup.join("toolchains"))
            .flat_map(|t| folders(t.join("lib/rustlib")))
            .map(|t| t.join("bin/gcc-ld/wasm-ld"))
            .find(|p| is_program(p))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_archive_is_named_and_sealed() {
        for a in &ARCHIVES {
            assert!(a.name.contains(BLOOD) && a.address().ends_with(a.name), "{}", a.name);
            assert!(a.sha256.len() == 64 && a.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{}", a.name);
            assert!(a.bytes > 100_000_000, "{}", a.name);
        }
    }

    #[test]
    fn old_c_compilers_are_known_as_such() {
        for (says, arch, good) in [
            ("Apple clang version 21.0.0 (clang-2100.5.3.3)", "aarch64", true),
            ("Apple clang version 16.0.0 (clang-1600.0.26.4)", "aarch64", false),
            ("Homebrew clang version 23.1.0", "aarch64", true),
            ("Ubuntu clang version 14.0.0-1ubuntu1.1", "x86_64", false),
            ("Ubuntu clang version 16.0.6", "x86_64", true),
            ("Ubuntu clang version 16.0.6", "aarch64", false),
            ("gcc (Ubuntu 13.3.0) 13.3.0", "x86_64", false),
        ] {
            assert_eq!(good_clang(says, arch), good, "{says} on {arch}");
        }
    }
}
