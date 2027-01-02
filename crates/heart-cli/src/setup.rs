// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! `heart setup`, `heart doctor` and `heart remove`.
//!
//! Setup asks nothing, needs no administrator, and can be run again at any time. It writes into Heart's own folder, and one
//! line into the file your shell reads at its start, unless `--no-path` is given. And it tells the computer what `.heart` files
//! are ([`files`]). `heart remove` takes all of it back.

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use hottub_seal_core::Sha256;
use hottub_web_primitives::JsonValue;

use crate::home::{self, Archive, BLOOD, Clang};
use crate::{files, project, start};

/// The end of the line that Heart writes for a shell. Heart takes back only lines that end like this.
const MARK: &str = "# heart";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether a file is the archive, by its length and its fingerprint.
fn is_the_archive(file: &Path, archive: &Archive) -> Result<(), String> {
    let bytes = file.metadata().map_err(|e| format!("{}: {e}", file.display()))?.len();
    if bytes != archive.bytes {
        return Err(format!("{} should have {} bytes and has {bytes}. Nothing was installed from it.", archive.name, archive.bytes));
    }
    let mut from = fs::File::open(file).map_err(|e| e.to_string())?;
    let (mut hash, mut part) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        match from.read(&mut part).map_err(|e| e.to_string())? {
            0 => break,
            n => {
                hash.update(&part[..n]);
            }
        }
    }
    let found = hex(&hash.finalize());
    if found == archive.sha256 {
        Ok(())
    } else {
        Err(format!("the fingerprint of {} is {found}, and it should be {}. Nothing was installed from it.", archive.name, archive.sha256))
    }
}

/// Runs a program of the system, and says in plain words if it fails.
fn system(program: &str, args: &[&str], failed: &str) -> Result<(), String> {
    match Command::new(program).args(args).stdin(Stdio::null()).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(failed.into()),
        Err(_) => Err(format!("{program} is missing on this computer, and Heart needs it for this step")),
    }
}

/// Puts the compiler into Heart's folder: from a file, or from Blood's own release.
fn fetch_compiler(home: &Path, archive: &Archive, from: Option<&Path>) -> Result<(), String> {
    let (place, part) = (home::compiler_folder(home), home.join("compiler").join(format!("part-{}", std::process::id())));
    let _ = fs::remove_dir_all(&part);
    fs::create_dir_all(part.join("new")).map_err(|e| format!("{}: {e}", part.display()))?;
    let done = (|| {
        let file = match from {
            Some(file) => file.to_path_buf(),
            None => {
                let file = part.join(archive.name);
                let (to, address) = (file.display().to_string(), archive.address());
                let shown = if io::stderr().is_terminal() { "--progress-bar" } else { "-sS" };
                system(
                    "curl",
                    &["-fL", "--proto", "=https", "--proto-redir", "=https", "--retry", "3", "--connect-timeout", "20", shown, "-o", &to, &address],
                    &format!("the compiler could not be fetched from {address}"),
                )?;
                file
            }
        };
        is_the_archive(&file, archive)?;
        let (file, to) = (file.display().to_string(), part.join("new").display().to_string());
        system("tar", &["-xzf", &file, "-C", &to], "the compiler could not be unpacked. About 400 MB must be free")?;
        match home::version_of(&part.join("new/blood")).as_deref() {
            Some(BLOOD) => {}
            _ => {
                let said = Command::new(part.join("new/blood")).arg("--version").output();
                let why = said.map_or_else(|e| e.to_string(), |s| format!("{} {}", String::from_utf8_lossy(&s.stderr).trim(), s.status));
                return Err(format!("the compiler was unpacked but does not start on this computer: {}", why.trim()));
            }
        }
        let _ = fs::remove_dir_all(&place);
        fs::rename(part.join("new"), &place).map_err(|e| format!("{}: {e}", place.display()))
    })();
    let _ = fs::remove_dir_all(&part);
    // Earlier compilers of Heart's own are not needed any more.
    if done.is_ok() {
        for old in home.join("compiler").read_dir().ok().into_iter().flatten().flatten().map(|e| e.path()).filter(|p| *p != place) {
            let _ = fs::remove_dir_all(old);
        }
    }
    done
}

/// The files a shell reads at its start, in which Heart's folder is made known. The first is for every kind of shell that
/// zsh starts, also the ones a coding agent uses.
fn shell_files(user: &Path, shell: &str) -> Vec<PathBuf> {
    match Path::new(shell).file_name().and_then(|n| n.to_str()).unwrap_or_default() {
        "zsh" => vec![env::var_os("ZDOTDIR").map_or_else(|| user.to_path_buf(), PathBuf::from).join(".zshenv")],
        "bash" => {
            let login = [".bash_profile", ".bash_login"].map(|f| user.join(f)).into_iter().find(|f| f.exists());
            vec![user.join(".bashrc"), login.unwrap_or_else(|| user.join(".profile"))]
        }
        "fish" => vec![user.join(".config/fish/conf.d/heart.fish")],
        _ => vec![user.join(".profile")],
    }
}

/// The line, with `$HOME` where it may stand: people share these files between their computers.
fn shell_line(bin: &Path, file: &Path, user: &Path) -> String {
    let bin = bin.strip_prefix(user).map_or_else(|_| bin.display().to_string(), |below| format!("$HOME/{}", below.display()));
    if file.extension().is_some_and(|e| e == "fish") { format!("fish_add_path \"{bin}\" {MARK}") } else { format!("export PATH=\"{bin}:$PATH\" {MARK}") }
}

/// Adds Heart's line to a file of the shell, once.
fn make_known(file: &Path, line: &str) -> Result<bool, String> {
    let old = fs::read_to_string(file).unwrap_or_default();
    if old.lines().any(|l| l == line) {
        return Ok(false);
    }
    let gap = if old.is_empty() || old.ends_with('\n') { "" } else { "\n" };
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(file, format!("{old}{gap}{line}\n")).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(true)
}

/// Takes Heart's lines out of a file of the shell, and leaves the rest as it is.
fn forget(file: &Path) -> Result<bool, String> {
    let Ok(old) = fs::read_to_string(file) else { return Ok(false) };
    let ours = |l: &str| l.trim_end().ends_with(MARK) && l.contains("/bin") && (l.starts_with("export PATH=") || l.starts_with("fish_add_path "));
    if !old.lines().any(ours) {
        return Ok(false);
    }
    let new: String = old.split_inclusive('\n').filter(|l| !ours(l.trim_end_matches('\n'))).collect();
    let done = if new.is_empty() { fs::remove_file(file) } else { fs::write(file, new) };
    done.map(|()| true).map_err(|e| format!("{}: {e}", file.display()))
}

/// The user's home as `~`, as people write it.
fn short(path: &Path) -> String {
    home::user().and_then(|u| path.strip_prefix(u).ok().map(|p| format!("~/{}", p.display()))).unwrap_or_else(|| path.display().to_string())
}

fn line(what: &str, says: &str) {
    println!("  {what:<12}{says}");
}

/// What the computer knows about `.heart` files, in words.
fn files_say(known: bool) -> &'static str {
    match (files::shown(), known) {
        (false, _) => "no desktop here that would show an icon for .heart files",
        (true, true) => ".heart files have their icon, and open as text",
        (true, false) => ".heart files don't have their icon yet. heart setup gives it to them",
    }
}

/// Writes the first program into a folder that is thrown away, and runs its tests.
fn try_it(heart: &Path) -> Result<(), String> {
    let folder = env::temp_dir().join(format!("heart-trial-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let said = start::write(&folder.join("trial")).and_then(|_| {
        Command::new(heart).arg("test").current_dir(folder.join("trial")).output().map_err(|e| e.to_string())
    });
    let _ = fs::remove_dir_all(&folder);
    let said = said?;
    if said.status.success() {
        return Ok(());
    }
    Err(format!("the tests of a first program did not pass:\n{}{}", String::from_utf8_lossy(&said.stdout), String::from_utf8_lossy(&said.stderr)))
}

fn clang_says() -> (bool, String) {
    let get = if env::consts::OS == "macos" { "xcode-select --install" } else { "the package clang, 18 or newer (16 is enough on x86-64)" };
    match home::clang() {
        Clang::Good { says, .. } => (true, says),
        Clang::Old { says, .. } => (false, format!("{says} is too old. heart run and heart build need a newer one: {get}")),
        Clang::None => (false, format!("none found. Tests work without one; heart run and heart build need it: {get}")),
    }
}

fn linker_says() -> (bool, String) {
    let get = if env::consts::OS == "macos" { "brew install lld" } else { "the package lld" };
    match home::wasm_linker() {
        Some(at) => (true, short(&at)),
        None => (false, format!("none found. Only heart build-wasm needs one: {get}")),
    }
}

pub fn setup(args: &[String]) -> ExitCode {
    let (mut path, mut from) = (true, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--no-path" => path = false,
            "--compiler" => match rest.next() {
                Some(file) => from = Some(PathBuf::from(file)),
                None => return wrong("--compiler needs the file"),
            },
            _ => return wrong(&format!("unknown word {arg}")),
        }
    }
    match set_up(path, from.as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("\nheart setup: {why}");
            ExitCode::from(1)
        }
    }
}

fn wrong(what: &str) -> ExitCode {
    eprintln!("heart setup: {what}\nusage: heart setup [--no-path] [--compiler FILE]\n  --no-path        leave the shell's files alone\n  --compiler FILE  take the compiler from this archive instead of fetching it");
    ExitCode::from(2)
}

fn set_up(path: bool, from: Option<&Path>) -> Result<(), String> {
    let home = home::home().ok_or("this computer doesn't say where your home folder is (HOME)")?;
    let archive = Archive::here().ok_or_else(|| {
        format!("there is no compiler for {} on {}. Heart runs on a Mac with Apple silicon, and on Linux with an x86-64 or ARM processor", env::consts::OS, env::consts::ARCH)
    })?;
    if !home::new_enough() {
        return Err("this computer's processor is too old for Blood's compiler. It needs an Intel processor from 2013 or later (Haswell), or an AMD Ryzen or newer".into());
    }
    println!("Heart {}", heart_core::HEART_VERSION);

    // Heart itself, also when it was unpacked somewhere else. But where somebody else keeps it, there it stays.
    let running = env::current_exe().and_then(|e| e.canonicalize()).map_err(|e| e.to_string())?;
    let keeper = home::keeper();
    let heart = if keeper.is_some() { running.clone() } else { home.join("bin/heart") };
    if heart.canonicalize().ok().as_ref() != Some(&running) {
        fs::create_dir_all(home.join("bin")).map_err(|e| format!("{}: {e}", home.display()))?;
        let _ = fs::remove_file(&heart);
        fs::copy(&running, &heart).map_err(|e| format!("{}: {e}", heart.display()))?;
    }
    line("heart", &keeper.as_ref().map_or_else(|| short(&heart), |k| format!("kept by {k}")));

    let own = home::compiler_folder(&home).join("blood");
    let good = |at: &Path| home::version_of(at).as_deref() == Some(BLOOD);
    match home::compiler().filter(|at| from.is_none() && good(at)) {
        Some(at) => line("compiler", &format!("Blood {BLOOD}, already here: {}", short(&at))),
        None => {
            line("compiler", &format!("Blood {BLOOD}, {} MB from {}", archive.bytes / 1_000_000, from.map_or_else(|| "github.com/anomalyco/blood".into(), short)));
            fetch_compiler(&home, archive, from)?;
            line("", &format!("its fingerprint is right: {}", short(&own)));
        }
    }

    try_it(&heart)?;
    line("tried", "the tests of a first program pass");
    line("C compiler", &clang_says().1);
    line("wasm-ld", &linker_says().1);

    let bin = home.join("bin");
    let known = keeper.is_some() || home::on_path("heart").and_then(|p| p.canonicalize().ok()) == heart.canonicalize().ok();
    let mut call = "heart".to_string();
    let mut in_a_new_terminal = false;
    if known {
        line("PATH", "knows heart");
    } else if path && let Some(user) = home::user() {
        let shell = env::var("SHELL").unwrap_or_default();
        for file in shell_files(&user, &shell) {
            let said = if make_known(&file, &shell_line(&bin, &file, &user))? { "a line was added to" } else { "there is a line in" };
            line("PATH", &format!("{said} {}", short(&file)));
        }
        call = short(&heart);
        in_a_new_terminal = true;
    } else {
        line("PATH", &format!("left alone. Add {} to it yourself", short(&bin)));
        call = short(&heart);
    }
    // An icon is no reason to stop.
    match if files::shown() { files::make_known(&home) } else { Ok(()) } {
        Ok(()) => line("files", files_say(true)),
        Err(why) => line("files", &format!(".heart files get no icon: {why}")),
    }

    println!("\nNext:\n  {call} new hello\n  cd hello\n  {call} test\n  {call} run");
    if in_a_new_terminal {
        println!("\nIn a new terminal it is just heart.");
    }
    Ok(())
}

/// What Heart finds on this computer.
pub fn doctor(args: &[String]) -> ExitCode {
    let compiler = home::compiler();
    let version = compiler.as_deref().and_then(home::version_of);
    let ((c, clang), (w, linker)) = (clang_says(), linker_says());
    let at = |p: Option<PathBuf>| p.map_or(JsonValue::Null, |p| JsonValue::Str(p.display().to_string()));
    let known = home::on_path("heart");
    let icon = files::shown() && home::home().is_some_and(|h| files::known(&h));
    if args.iter().any(|a| a == "--json") {
        let found = [
            ("ok", JsonValue::Bool(version.is_some())),
            ("heart", JsonValue::Str(heart_core::HEART_VERSION.into())),
            ("heartPath", at(env::current_exe().ok())),
            ("onPath", JsonValue::Bool(known.is_some())),
            ("home", at(home::home())),
            ("compiler", at(compiler)),
            ("compilerVersion", version.clone().map_or(JsonValue::Null, JsonValue::Str)),
            ("compilerTried", JsonValue::Str(BLOOD.into())),
            ("canTest", JsonValue::Bool(version.is_some())),
            ("canRun", JsonValue::Bool(version.is_some() && c)),
            ("canBuildWasm", JsonValue::Bool(version.is_some() && c && w)),
            ("clang", JsonValue::Str(clang)),
            ("wasmLinker", JsonValue::Str(linker)),
            ("fileIcon", JsonValue::Bool(icon)),
        ];
        println!("{}", JsonValue::Object(found.map(|(k, v)| (k.to_string(), v)).into_iter().collect()).to_json_string());
    } else {
        println!("Heart {}", heart_core::HEART_VERSION);
        match (&compiler, &version) {
            (Some(at), Some(v)) if v == BLOOD => line("compiler", &format!("Blood {v}: {}", short(at))),
            (Some(at), Some(v)) => line("compiler", &format!("Blood {v}: {}. Heart was tried with {BLOOD}; heart setup fetches that one", short(at))),
            (Some(at), None) => line("compiler", &format!("{} does not start", short(at))),
            (None, _) => line("compiler", "isn't here yet. heart setup fetches it"),
        }
        line("C compiler", &clang);
        line("wasm-ld", &linker);
        line("PATH", &known.map_or_else(|| "doesn't know heart in this shell".into(), |p| format!("knows heart: {}", short(&p))));
        line("files", files_say(icon));
    }
    if version.is_some() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

/// Fetches the newest Heart and sets it up. The same as the line that Heart was fetched with.
pub fn update() -> ExitCode {
    if let Some(keeper) = home::keeper() {
        println!("{keeper} looks after this Heart. For a newer one: {keeper} upgrade heart");
        return ExitCode::SUCCESS;
    }
    let done = (|| {
        let home = home::home().ok_or("this computer doesn't say where your home folder is (HOME)")?;
        let name = match (env::consts::OS, env::consts::ARCH) {
            ("macos", "aarch64") => "Darwin-arm64",
            ("linux", "x86_64") => "Linux-x86_64",
            ("linux", "aarch64") => "Linux-aarch64",
            _ => return Err("there is no Heart for this computer".to_string()),
        };
        let address = format!("{}/releases/latest/download/heart-{name}.tar.gz", heart_core::HEART_REPO_URL);
        let part = home.join(format!("part-{}", std::process::id()));
        fs::create_dir_all(&part).map_err(|e| format!("{}: {e}", part.display()))?;
        let done = (|| {
            let (file, to) = (part.join("heart.tar.gz").display().to_string(), part.display().to_string());
            let curl = ["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--retry", "3", "--connect-timeout", "20", "-o", &file, &address];
            system("curl", &curl, &format!("nothing could be fetched from {address}"))?;
            system("tar", &["-xzf", &file, "-C", &to], "what was fetched could not be unpacked")?;
            let new = part.join(".heart/bin/heart");
            let says = home::says(&new, &["--version"]).ok_or("the new Heart does not start on this computer. The one you have stays")?;
            println!("{} -> {says}", format_args!("heart {}", heart_core::HEART_VERSION));
            let heart = home.join("bin/heart");
            fs::create_dir_all(home.join("bin")).and_then(|()| fs::rename(&new, &heart)).map_err(|e| format!("{}: {e}", heart.display()))?;
            Command::new(&heart).args(["setup", "--no-path"]).status().map_err(|e| e.to_string())
        })();
        let _ = fs::remove_dir_all(&part);
        done
    })();
    match done {
        Ok(status) => ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1)),
        Err(why) => {
            eprintln!("heart update: {why}");
            ExitCode::from(1)
        }
    }
}

/// Takes Heart off this computer. Without `--yes` it only says what would go.
pub fn remove(args: &[String]) -> ExitCode {
    let (Some(home), Some(user)) = (home::home(), home::user()) else { return ExitCode::from(1) };
    let sure = args.iter().any(|a| a == "--yes");
    let files: Vec<PathBuf> = ["zsh", "bash", "fish", "sh"].iter().flat_map(|s| shell_files(&user, s)).collect();
    // Only a folder that Heart made: it has Heart's command in it.
    let ours = home.join("bin/heart").is_file();
    let cache = home::cache().filter(|c| c.is_dir());
    let icon = files::begun(&home);
    if let Some(keeper) = home::keeper() {
        println!("{keeper} looks after this Heart. To take it away: {keeper} uninstall heart");
        if !ours && !icon {
            return ExitCode::SUCCESS;
        }
    }
    if !sure {
        println!("This would remove:");
        for folder in ours.then_some(&home).into_iter().chain(&cache) {
            println!("  {}", short(folder));
        }
        if icon {
            println!("  the icon of .heart files");
        }
        let marked = |f: &&PathBuf| fs::read_to_string(f).is_ok_and(|t| t.lines().any(|l| l.trim_end().ends_with(MARK)));
        let mut told = Vec::new();
        for file in files.iter().filter(marked).filter(|f| !told.contains(f) && { told.push(f); true }) {
            println!("  Heart's line in {}", short(file));
        }
        println!("Your programs stay, and so does ~/.cache/blood, which Blood uses too.\nTo do it: heart remove --yes");
        return ExitCode::SUCCESS;
    }
    for file in &files {
        match forget(file) {
            Ok(true) => println!("  Heart's line is out of {}", short(file)),
            Ok(false) => {}
            Err(why) => eprintln!("heart remove: {why}"),
        }
    }
    match files::forget(&home) {
        Ok(true) => println!("  .heart files are like any others again"),
        Ok(false) => {}
        Err(why) => eprintln!("heart remove: {why}"),
    }
    if ours {
        if let Err(e) = fs::remove_dir_all(&home) {
            eprintln!("heart remove: {}: {e}", home.display());
            return ExitCode::from(1);
        }
        println!("  {} is gone", short(&home));
    }
    if let Some(cache) = cache.filter(|c| fs::remove_dir_all(c).is_ok()) {
        println!("  {} is gone", short(&cache));
    }
    ExitCode::SUCCESS
}

/// `heart skill`: what a coding agent should read before it writes Heart. Heart's own part comes first; the language's comes
/// with the compiler, so it always fits it.
pub fn skill(args: &[String]) -> ExitCode {
    let own = include_str!("../../../skills/heart/SKILL.md");
    let theirs = home::compiler().and_then(|c| c.canonicalize().ok()).and_then(|c| fs::read_to_string(c.parent()?.join("share/skill/SKILL.md")).ok());
    let mut text = own.to_string();
    if let Some(theirs) = theirs {
        let body = theirs.strip_prefix("---\n").and_then(|t| t.split_once("\n---\n")).map_or(theirs.as_str(), |(_, body)| body);
        text += "\n---\n\nFrom here on: the guide that comes with Blood's compiler (MIT, © Anomaly), with Heart's command and endings.\n";
        // All but its chapter on installing Blood: that is done, and Heart does it another way.
        let mut installing = false;
        for l in body.split_inclusive('\n') {
            installing = if l.starts_with("## ") { l.trim_end() == "## Install" } else { installing };
            if !installing {
                text += &project::in_heart(l, "\0", "");
            }
        }
    }
    match args {
        [] => print!("{text}"),
        [flag, folder] if flag == "--write" => {
            let at = Path::new(folder).join("heart/SKILL.md");
            let done = at.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&at, &text));
            if let Err(e) = done {
                eprintln!("heart skill: {}: {e}", at.display());
                return ExitCode::from(1);
            }
            println!("{}", at.display());
        }
        _ => {
            eprintln!("usage: heart skill [--write FOLDER]\n  --write FOLDER  save it as FOLDER/heart/SKILL.md, for example in ~/.claude/skills");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let at = env::temp_dir().join(format!("heart-setup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        at
    }

    /// A file that is not the archive is refused before anything is unpacked, and leaves nothing behind.
    #[test]
    fn nothing_else_is_taken_for_the_compiler() {
        let at = folder("archive");
        let file = at.join("blood.tar.gz");
        fs::write(&file, b"abc").unwrap();
        let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let archive = |bytes, sha256| Archive { system: ("macos", "aarch64"), name: "blood.tar.gz", bytes, sha256 };
        assert_eq!(is_the_archive(&file, &archive(3, sha)), Ok(()));
        assert!(is_the_archive(&file, &archive(4, sha)).unwrap_err().contains("has 3"));
        let other = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ae";
        assert!(is_the_archive(&file, &archive(3, other)).unwrap_err().contains("fingerprint"));
        assert!(fetch_compiler(&at.join("home"), &archive(3, other), Some(&file)).is_err());
        assert_eq!(at.join("home/compiler").read_dir().unwrap().count(), 0);
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_shell_learns_of_heart_once_and_forgets_it_without_a_trace() {
        let at = folder("shell");
        let (rc, fish) = (at.join(".zshenv"), at.join(".config/fish/conf.d/heart.fish"));
        let before = "export A=1\n# heart of gold\nexport PATH=\"/x/bin:$PATH\"";
        fs::write(&rc, before).unwrap();
        let (bin, me) = (Path::new("/Users/me/.heart/bin"), Path::new("/Users/me"));
        for (file, first) in [(&rc, true), (&rc, false), (&fish, true)] {
            assert_eq!(make_known(file, &shell_line(bin, file, me)), Ok(first));
        }
        assert!(fs::read_to_string(&rc).unwrap().ends_with("\nexport PATH=\"$HOME/.heart/bin:$PATH\" # heart\n"));
        assert_eq!(fs::read_to_string(&fish).unwrap(), "fish_add_path \"$HOME/.heart/bin\" # heart\n");
        assert_eq!(shell_line(Path::new("/opt/heart/bin"), &rc, me), "export PATH=\"/opt/heart/bin:$PATH\" # heart");
        assert_eq!((forget(&rc), forget(&rc), forget(&fish)), (Ok(true), Ok(false), Ok(true)));
        assert_eq!(fs::read_to_string(&rc).unwrap(), format!("{before}\n"));
        assert!(!fish.exists());
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn each_shell_has_its_own_files() {
        let at = folder("files");
        let names = |shell: &str| shell_files(&at, shell).iter().map(|f| f.strip_prefix(&at).unwrap().display().to_string()).collect::<Vec<_>>();
        assert_eq!(names("/bin/zsh"), [".zshenv"]);
        assert_eq!(names("/usr/bin/bash"), [".bashrc", ".profile"]);
        fs::write(at.join(".bash_profile"), "").unwrap();
        assert_eq!(names("bash"), [".bashrc", ".bash_profile"]);
        assert_eq!(names(""), [".profile"]);
        fs::remove_dir_all(&at).unwrap();
    }
}
