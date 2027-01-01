// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! A project whose files end in `.heart`.
//!
//! The compiler that Heart shares with Blood reads `.blood` files. So the project is laid out once more in
//! `.heart-build/`, with the endings the compiler knows; it works there, and what it says comes back with the files' own
//! names. What it makes lands where you stand, and what it changes (`heart pkg add`, `heart lint --fix`) is carried back
//! into your files.
//!
//! A project of `.blood` files is left alone: the compiler works in it directly.
//!
//! One file without a project (`heart test FILE.heart`) gets a small project, made for it alone.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, IsTerminal, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use crate::home;

/// The folder Heart works in, inside the project.
pub const WORK: &str = ".heart-build";
/// More files than any project has that was written by hand: somebody's home folder, rather.
const MOST_FILES: usize = 20_000;
/// A larger file is no source, and the compiler does not miss it.
const MOST_BYTES: u64 = 64 << 20;

pub struct Project {
    /// The folder of `workspace.heart`, or of `package.heart`.
    pub root: PathBuf,
    /// Where you stand below it.
    here: PathBuf,
    /// A file you named from outside: what the compiler calls it, and what you call it.
    named: Option<(String, String)>,
}

/// The name the compiler knows a file by.
pub fn theirs(name: &str) -> String {
    name.strip_suffix(".heart").map_or_else(|| name.to_string(), |n| format!("{n}.blood"))
}

/// A word of the command line: a file's name gets the ending the compiler knows, also in `file.heart:12`.
fn word(arg: &str) -> String {
    match arg.strip_suffix(".heart") {
        Some(name) => format!("{name}.blood"),
        None => arg.replace(".heart:", ".blood:"),
    }
}

/// The compiler's commands that are Heart's commands too.
pub const VERBS: [&str; 16] = [
    "bench", "build", "cache", "check", "guide", "lint", "load", "map", "new", "pkg", "profile", "rewrite", "run", "show", "test", "toolchain",
];

/// `blood test` becomes `heart test`, wherever a command is meant.
fn commands(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find("blood ") {
        let (before, after) = (&rest[..at], &rest[at + 6..]);
        out.push_str(before);
        let starts = before.chars().next_back().is_none_or(|c| !c.is_alphanumeric() && !"./_-".contains(c));
        let verb = after.split(|c: char| !c.is_ascii_lowercase()).next().unwrap_or_default();
        out.push_str(if starts && VERBS.contains(&verb) { "heart " } else { "blood " });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// What the compiler said, with the files' own names and places, and with the command you have in place of its own.
pub fn in_heart(line: &str, stage: &str, root: &str) -> String {
    let line = commands(&line.replace(stage, root));
    let mut out = String::with_capacity(line.len());
    let mut rest = line.as_str();
    while let Some(at) = rest.find(".blood") {
        let (before, after) = (&rest[..at], &rest[at + 6..]);
        out.push_str(before);
        // `~/.blood/` is a folder of Blood's and `.bloodhound` is no ending. What Heart did not lay out keeps its name: the
        // library's own files, and those of a fetched package, which lie in the compiler's store.
        let word = before.rsplit(|c: char| c.is_whitespace() || "(\"'`".contains(c)).next().unwrap_or_default();
        let theirs = word.starts_with("std/") || word.contains("/v1/pkgs/");
        let name = word.chars().next_back().is_some_and(|c| c.is_alphanumeric() || "_-*)}".contains(c)) && !theirs;
        let ends = after.chars().next().is_none_or(|c| !c.is_alphanumeric() && c != '_');
        out.push_str(if name && ends { ".heart" } else { ".blood" });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Every file of the project, by its name below `folder`. Hidden folders and built things are not part of it.
fn gather(folder: &Path, below: &str, into: &mut Vec<String>) -> Result<(), String> {
    let list = folder.read_dir().map_err(|e| format!("{}: {e}", folder.display()))?;
    for entry in list {
        let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let kind = entry.file_type().map_err(|e| format!("{}: {e}", entry.path().display()))?;
        if kind.is_dir() {
            gather(&entry.path(), &format!("{below}{name}/"), into)?;
        } else if kind.is_file() {
            into.push(format!("{below}{name}"));
        }
        if into.len() > MOST_FILES {
            return Err(format!("there are more than {MOST_FILES} files here. Is this folder really a Heart project?"));
        }
    }
    Ok(())
}

/// A path without `.` and `..`, whether or not it exists.
fn plain(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut so_far, part| {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                so_far.pop();
            }
            part => so_far.push(part),
        }
        so_far
    })
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Makes a folder that only you can look into. `or_there`: one that is there already will do.
fn own_folder(at: &Path, or_there: bool) -> io::Result<()> {
    let mut maker = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut maker, 0o700);
    maker.recursive(or_there).create(at)
}

/// A folder for this one time. It is a new one: in a folder that everybody may write to, somebody else may have been first.
fn passing_folder() -> Result<PathBuf, String> {
    let folder = env::temp_dir();
    let mut names = (0..100).map(|n| folder.join(format!("heart-{}-{n}", std::process::id())));
    names.find(|at| own_folder(at, false).is_ok()).ok_or_else(|| format!("there is no place to work in: {} is closed", folder.display()))
}

impl Project {
    /// The project around a folder: the nearest `workspace.heart` above it, or else the nearest `package.heart`.
    pub fn around(here: &Path) -> Option<Project> {
        let at = |name: &str| here.ancestors().find(|folder| folder.join(name).is_file());
        let root = at("workspace.heart").or_else(|| at("package.heart"))?;
        Some(Project { root: root.to_path_buf(), here: here.strip_prefix(root).ok()?.to_path_buf(), named: None })
    }

    /// The project around a file, when you stand somewhere else.
    fn of(file: &str, at: &Path) -> Option<Project> {
        let project = Project::around(at.parent()?)?;
        let name = theirs(at.strip_prefix(&project.root).ok()?.to_str()?);
        Some(Project { here: PathBuf::new(), named: Some((name, file.to_string())), ..project })
    }

    /// A small project for one file that has none, and whether it is for this one time only.
    ///
    /// It doesn't say what the file may reach, so that is everything, as with `heart run FILE.heart`. The same file always
    /// gets the same place, where the compiler knows it again: in a new place it takes four times as long and leaves 6 MB in
    /// its cache, every time. Only where nobody may write there (in the fence of a coding agent, say) the place is a
    /// passing one.
    fn for_one(file: &str, at: &Path, text: &[u8], cache: Option<PathBuf>) -> Result<(Project, bool), String> {
        let name = at.file_name().and_then(|n| n.to_str()).ok_or_else(|| format!("{file} has a name that can't be read"))?;
        let fill = |root: &Path| {
            write(&root.join("package.heart"), b"Package { name: \"file\" }\n").and_then(|()| write(&root.join("src").join(name), text))
        };
        let known = cache.filter(|c| own_folder(c, true).is_ok()).map(|c| c.join("files").join(at.strip_prefix("/").unwrap_or(at)));
        let known = known.filter(|root| fill(root).is_ok());
        let passing = known.is_none();
        let root = match known {
            Some(root) => root,
            None => passing_folder().and_then(|root| fill(&root).map(|()| root))?,
        };
        // macOS has two names for the folder of temporary files, and the compiler uses the longer one.
        let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
        Ok((Project { root, here: PathBuf::new(), named: Some((format!("src/{}", theirs(name)), file.to_string())) }, passing))
    }

    fn stage(&self) -> PathBuf {
        self.root.join(WORK).join("laid-out")
    }

    /// Lays the project out for the compiler, and returns the names of what is laid out. Only what changed is written, so
    /// the compiler sees what did not.
    pub fn lay_out(&self) -> Result<BTreeSet<String>, String> {
        let (stage, list) = (self.stage(), self.root.join(WORK).join("laid-out.txt"));
        let mut names = Vec::new();
        gather(&self.root, "", &mut names)?;
        let mut laid = BTreeSet::new();
        for name in &names {
            let from = self.root.join(name);
            if from.metadata().is_ok_and(|m| m.len() > MOST_BYTES) {
                continue;
            }
            let to = theirs(name);
            if !laid.insert(to.clone()) {
                let other = name.replace(".heart", ".blood");
                return Err(format!("there are both {name} and {other}, and the compiler can only have one of them"));
            }
            let bytes = fs::read(&from).map_err(|e| format!("{name}: {e}"))?;
            if fs::read(stage.join(&to)).is_ok_and(|old| old == bytes) {
                continue;
            }
            write(&stage.join(&to), &bytes)?;
        }
        fs::create_dir_all(stage.join(&self.here)).map_err(|e| format!("{}: {e}", stage.display()))?;
        // What was laid out before and is gone from the project.
        for old in fs::read_to_string(&list).unwrap_or_default().lines().filter(|old| !laid.contains(*old)) {
            let _ = fs::remove_file(stage.join(old));
        }
        write(&list, laid.iter().map(|n| format!("{n}\n")).collect::<String>().as_bytes())?;
        Ok(laid)
    }

    /// The command line as the compiler gets it. What it makes is asked for where you stand, not where it works.
    fn words(&self, args: &[String], stand: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut made = false;
        for arg in args {
            if made || ["-o=", "--emit-header="].iter().any(|flag| arg.starts_with(flag)) {
                let (flag, path) = if made { ("", arg.as_str()) } else { arg.split_at(arg.find('=').map_or(0, |at| at + 1)) };
                out.push(format!("{flag}{}", plain(&stand.join(path)).display()));
                made = false;
                continue;
            }
            made = arg == "-o" || arg == "--emit-header";
            let path = Path::new(arg);
            let inside = path.is_absolute().then(|| path.strip_prefix(&self.root).ok()).flatten();
            out.push(word(&inside.map_or_else(|| arg.clone(), |p| self.stage().join(p).display().to_string())));
        }
        out
    }

    /// What stands in the folder the compiler works in and was not laid out there.
    fn made(&self, laid: &BTreeSet<String>) -> Vec<String> {
        let folder = self.stage().join(&self.here);
        let names = folder.read_dir().ok().into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file()));
        let below = |name: &str| self.here.join(name).display().to_string();
        names.filter_map(|e| e.file_name().into_string().ok()).filter(|n| !n.starts_with('.') && !laid.contains(&below(n))).collect()
    }

    /// A line of the compiler's with your name for the file you named, also in the command that runs a test again.
    fn in_your_words(&self, line: &str) -> String {
        let Some((its, yours)) = &self.named else { return line.to_string() };
        let line = line.replace(&format!("{}/{its}", self.stage().display()), yours).replace(its, yours);
        line.replace("rerun: blood test ", &format!("rerun: blood test {} ", in_shell(yours)))
    }

    /// Starts the compiler in the laid-out project and passes on what it says.
    fn compile(&self, compiler: &Path, verb: &str, args: &[String], env: &[(&str, &str)]) -> Result<u8, String> {
        let stand = self.root.join(&self.here);
        let mut command = Command::new(compiler);
        command.arg(verb).args(self.words(args, &stand)).current_dir(self.stage().join(&self.here)).envs(env.iter().copied());
        outfit(&mut command, Some(&self.root.join(WORK)));
        let colored = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
        if colored && ["check", "test", "build", "lint"].contains(&verb) && !args.iter().any(|a| a == "--json" || a.contains("color")) {
            command.args(["--color", "always"]);
        }
        let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("{}: {e}", compiler.display()))?;
        let (stage, root) = (&self.stage().display().to_string(), &self.root.display().to_string());
        // What lies where you stand needs no address.
        let stand = &format!("{}/", plain(&stand).display());
        let (said, warned) = (child.stdout.take(), child.stderr.take());
        std::thread::scope(|both| {
            let testing = verb == "test";
            let heart = move |l: &str| in_heart(&self.in_your_words(l), stage, root).replace(stand, "");
            let words = move |l: &str| testing.then(|| summed_up(l)).flatten().unwrap_or_else(|| heart(l));
            both.spawn(move || pass_on(said, io::stdout(), words));
            both.spawn(move || pass_on(warned, io::stderr(), words));
        });
        let status = child.wait().map_err(|e| e.to_string())?;
        Ok(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1))
    }

    /// One of the compiler's commands, in this project.
    pub fn run(&self, compiler: &Path, verb: &str, args: &[String], env: &[(&str, &str)]) -> Result<u8, String> {
        let laid = self.lay_out()?;
        for old in self.made(&laid) {
            let _ = fs::remove_file(self.stage().join(&self.here).join(old));
        }
        if verb == "run" {
            return self.build_and_start(compiler, args);
        }
        let code = self.compile(compiler, verb, args, env)?;
        if verb == "build" && code == 0 {
            for name in self.made(&laid) {
                let (from, to) = (self.stage().join(&self.here).join(&name), self.root.join(&self.here).join(&name));
                fs::rename(&from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
            }
        }
        if ["pkg", "lint", "rewrite"].contains(&verb) {
            self.carry_back(&laid)?;
        }
        Ok(code)
    }

    /// Builds the program, then starts it where you stand, with your keyboard and your screen and nothing between.
    fn build_and_start(&self, compiler: &Path, args: &[String]) -> Result<u8, String> {
        let split = args.iter().position(|a| a == "--").unwrap_or(args.len());
        let (ours, its) = (&args[..split], args.get(split + 1..).unwrap_or_default());
        let program = self.root.join(WORK).join("program");
        let mut build = ours.to_vec();
        if !ours.iter().any(|a| a == "--release" || a == "--dev") {
            build.push("--dev".into());
        }
        build.extend(["-o".into(), program.display().to_string()]);
        // Nobody who runs a program wants to read that it was built.
        let quiet = Quiet::new();
        let code = self.compile(compiler, "build", &build, &[])?;
        drop(quiet);
        if code != 0 {
            return Ok(code);
        }
        let status = Command::new(&program).args(its).status().map_err(|e| format!("the program was built but does not start: {e}"))?;
        Ok(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1))
    }

    /// Carries what the compiler changed in its copies back into your files.
    fn carry_back(&self, laid: &BTreeSet<String>) -> Result<(), String> {
        let lock = (!laid.contains("package.lock")).then(|| "package.lock".to_string());
        for name in laid.iter().cloned().chain(lock) {
            let Ok(now) = fs::read(self.stage().join(&name)) else { continue };
            let own = name.strip_suffix(".blood").map(|n| self.root.join(format!("{n}.heart"))).filter(|p| p.exists());
            let own = own.unwrap_or_else(|| self.root.join(&name));
            if fs::read(&own).is_ok_and(|then| then == now) {
                continue;
            }
            write(&own, &now)?;
        }
        Ok(())
    }
}

/// The compiler sums up its tests as `ok listed=0 picked=2 executed=2 passed=2 failed=0 skipped=0 refused=0`. In words:
/// `ok: 2 tests passed`. Any other line comes back as it is.
fn summed_up(line: &str) -> Option<String> {
    let (good, rest) = line.trim_end().strip_prefix("ok ").map_or((false, line.trim_end()), |rest| (true, rest));
    let mut counts = [0u64; 7];
    let mut parts = rest.split(' ');
    for (count, name) in counts.iter_mut().zip(["listed", "picked", "executed", "passed", "failed", "skipped", "refused"]) {
        *count = parts.next()?.strip_prefix(name)?.strip_prefix('=')?.parse().ok()?;
    }
    let [listed, picked, _, passed, failed, skipped, refused] = counts;
    let tests = |n: u64| if n == 1 { "1 test".to_string() } else { format!("{n} tests") };
    if parts.next().is_some() || listed > 0 {
        return None;
    }
    let skipped = (skipped > 0).then(|| format!("{} skipped", tests(skipped)));
    let said: Vec<String> = match (good, picked) {
        (true, 0) => vec!["there are no tests here, or none with that name".into()],
        (true, _) => [Some(format!("ok: {} passed", tests(passed))), skipped].into_iter().flatten().collect(),
        (false, 0) => vec!["nothing was tested, see above".into()],
        (false, _) => {
            let failed = (failed > 0).then(|| format!("{failed} of {} failed", tests(picked)));
            let refused = (refused > 0).then(|| format!("{} could not run, see above", tests(refused)));
            [failed, refused, skipped].into_iter().flatten().collect()
        }
    };
    Some(format!("{}\n", said.join(", ")))
}

/// Leaves out the line in which the compiler says that it built something.
struct Quiet;

static QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Quiet {
    fn new() -> Quiet {
        QUIET.store(true, std::sync::atomic::Ordering::Relaxed);
        Quiet
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        QUIET.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Passes one of the compiler's two streams on, line by line as they come.
fn pass_on(from: Option<impl io::Read>, mut to: impl Write, heart: impl Fn(&str) -> String) {
    let Some(from) = from else { return };
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        let text = String::from_utf8_lossy(&line);
        if !(QUIET.load(std::sync::atomic::Ordering::Relaxed) && text.starts_with("ok: built ")) {
            let _ = to.write_all(heart(&text).as_bytes()).and_then(|()| to.flush());
        }
        line.clear();
    }
}

/// Gives the compiler what it would not find by itself: a linker for WebAssembly, and, where nobody may write into the
/// usual folder (in the fence of a coding agent, say), a place for its cache.
pub fn outfit(command: &mut Command, work: Option<&Path>) {
    if env::var_os("BLOOD_WASM_LD").is_none()
        && let Some(linker) = home::wasm_linker()
    {
        command.env("BLOOD_WASM_LD", linker);
    }
    if env::var_os("BLOOD_CC").is_none()
        && home::on_path("clang").is_none()
        && let home::Clang::Good { at, .. } = home::clang()
    {
        command.env("BLOOD_CC", at);
    }
    if env::var_os("BLOOD_CACHE_DIR").is_none()
        && let Some(work) = work
        && !usual_cache_is_open()
    {
        let cache = work.join("cache");
        if fs::create_dir_all(&cache).is_ok() {
            command.env("BLOOD_CACHE_DIR", cache);
        }
    }
}

fn usual_cache_is_open() -> bool {
    let Some(cache) = home::user().map(|u| u.join(".cache/blood")) else { return false };
    let trial = cache.join(format!(".heart-{}", std::process::id()));
    fs::create_dir_all(&cache).and_then(|()| fs::write(&trial, b"")).and_then(|()| fs::remove_file(&trial)).is_ok()
}

/// `heart run FILE.heart`: one file, without a project around it.
fn one_file(compiler: &Path, file: &str, rest: &[String]) -> Result<u8, String> {
    let name = Path::new(file).file_stem().and_then(|n| n.to_str()).ok_or_else(|| format!("{file} has no name"))?;
    let folder = env::temp_dir().join(format!("heart-run-{}", std::process::id()));
    let copy = folder.join(format!("{name}.blood"));
    write(&copy, &fs::read(file).map_err(|e| format!("{file}: {e}"))?)?;
    let mut command = Command::new(compiler);
    command.arg("run").arg(&copy).args(rest).stderr(Stdio::piped());
    outfit(&mut command, Some(&folder));
    let done = command.spawn().and_then(|mut child| {
        // macOS has two names for the folder of temporary files.
        let places = [fs::canonicalize(&copy).unwrap_or_default(), copy.clone()].map(|p| p.display().to_string());
        pass_on(child.stderr.take(), io::stderr(), |l| in_heart(&l.replace(&places[0], file).replace(&places[1], file), "\0", ""));
        child.wait()
    });
    let _ = fs::remove_dir_all(&folder);
    Ok(u8::try_from(done.map_err(|e| format!("{}: {e}", compiler.display()))?.code().unwrap_or(1)).unwrap_or(1))
}

/// A file's name, so that a shell takes it for one word.
fn in_shell(file: &str) -> String {
    let plain = file.chars().all(|c| c.is_alphanumeric() || "/._-+,@".contains(c));
    if plain { file.to_string() } else { format!("'{}'", file.replace('\'', "'\\''")) }
}

/// Whether a word of the command line is one of your files.
fn is_yours(arg: &str) -> bool {
    arg.ends_with(".heart") && Path::new(arg).is_file()
}

/// `heart test FILE.heart`, also check and lint: a file that is not in the project you stand in. The project around it does
/// it, or else a small one made for it.
fn from_outside(compiler: &Path, verb: &str, args: &[String], which: usize, env: &[(&str, &str)]) -> Result<u8, String> {
    let (file, mut rest) = (&args[which], args.to_vec());
    let at = Path::new(file).canonicalize().map_err(|e| format!("{file}: {e}"))?;
    if let Some(project) = Project::of(file, &at) {
        rest[which] = at.display().to_string();
        return project.run(compiler, verb, &rest, env);
    }
    rest.remove(which);
    if let Some(second) = rest.iter().find(|a| is_yours(a)) {
        return Err(format!("without a project it is one file at a time, and {second} is another. `heart new NAME` begins a project"));
    }
    let text = fs::read(&at).map_err(|e| format!("{file}: {e}"))?;
    let (project, passing) = Project::for_one(file, &at, &text, home::cache())?;
    let mut done = project.run(compiler, verb, &rest, env);
    // What `heart lint --fix` changed belongs into your file.
    let copy = at.file_name().map(|name| project.root.join("src").join(name));
    if let Some(now) = copy.and_then(|copy| fs::read(copy).ok()).filter(|now| verb == "lint" && done.is_ok() && *now != text) {
        done = write(&at, &now).and(done);
    }
    if passing {
        let _ = fs::remove_dir_all(&project.root);
    }
    done
}

/// What to say when there is nothing to read: no project around you, and no file named. Where Blood's own files lie, the
/// compiler may say it.
fn nothing_to_read(verb: &str, args: &[String], here: &Path) -> Option<String> {
    let bloods = |folder: &Path| ["workspace.blood", "package.blood"].iter().any(|name| folder.join(name).is_file());
    let named = args.iter().take_while(|a| *a != "--").find(|a| a.ends_with(".heart") || a.ends_with(".blood"));
    match named {
        _ if here.ancestors().any(bloods) || args.iter().any(|a| a.starts_with("--db")) => None,
        Some(file) => (!Path::new(file).exists()).then(|| format!("there is no file {file}")),
        None => Some(format!("there is no project here. `heart {verb} FILE.heart` takes one file, and `heart new NAME` begins a project")),
    }
}

/// Any of the compiler's commands, wherever you are.
pub fn command(verb: &str, args: &[String], env: &[(&str, &str)]) -> ExitCode {
    let Some(compiler) = home::compiler() else {
        eprintln!("heart {verb}: the compiler isn't here yet. `heart setup` fetches it.");
        return ExitCode::from(1);
    };
    let here = env::current_dir().and_then(|d| d.canonicalize()).unwrap_or_default();
    let project = Project::around(&here);
    let asks_for_help = args.iter().any(|a| a == "-h" || a == "--help");
    let reads = ["check", "lint", "run", "test"].contains(&verb) && !asks_for_help;
    let file = args.iter().position(|a| is_yours(a)).filter(|_| reads);
    let inside = |file: &str| project.as_ref().is_some_and(|p| Path::new(file).canonicalize().is_ok_and(|at| at.starts_with(&p.root)));
    let missing = || nothing_to_read(verb, args, &here).filter(|_| reads && env::var_os("BLOOD_DB").is_none());
    let done = match (&project, file) {
        (_, Some(0)) if verb == "run" => one_file(&compiler, &args[0], &args[1..]),
        (_, Some(which)) if verb != "run" && !inside(&args[which]) => from_outside(&compiler, verb, args, which, env),
        (Some(project), _) if !asks_for_help && !["guide", "toolchain", "cache", "lsp"].contains(&verb) => {
            project.run(&compiler, verb, args, env)
        }
        (None, _) if let Some(why) = missing() => Err(why),
        _ => {
            let mut command = Command::new(&compiler);
            command.arg(verb).args(args).envs(env.iter().copied());
            outfit(&mut command, None);
            command.status().map(|s| u8::try_from(s.code().unwrap_or(1)).unwrap_or(1)).map_err(|e| format!("{}: {e}", compiler.display()))
        }
    };
    match done {
        Ok(code) => ExitCode::from(code),
        Err(why) => {
            eprintln!("heart {verb}: {why}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let at = env::temp_dir().join(format!("heart-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).expect("a folder for the test");
        at.canonicalize().expect("it is there")
    }

    #[test]
    fn files_keep_their_own_names_in_what_the_compiler_says() {
        let heart = |line: &str| in_heart(line, "/p/.heart-build/laid-out", "/p");
        assert_eq!(heart("  --> src/hello.blood:18:5"), "  --> src/hello.heart:18:5");
        assert_eq!(heart("error: /p/.heart-build/laid-out/pulse/package.blood: 1:25: expected"), "error: /p/pulse/package.heart: 1:25: expected");
        assert_eq!(heart("try `blood test --engine vm`."), "try `heart test --engine vm`.");
        assert_eq!(heart("`blood new app && cd app && blood test`"), "`heart new app && cd app && heart test`");
        assert_eq!(heart("(`package.blood` + `.blood` files)"), "(`package.heart` + `.blood` files)");
        let fetched = "/u/j s/.cache/blood/v1/pkgs/9772/lib.blood:";
        assert_eq!(heart(fetched), fetched);
        assert_eq!(heart("  src/a.blood: fn a"), "  src/a.heart: fn a");
        for same in ["std/bytes.blood:", "in ~/.blood/toolchains", "Blood requires Clang 18+", "a .bloodhound", "x.bloody", "blood cells", "bin/blood test", "blood update"] {
            assert_eq!(heart(same), same);
        }
    }

    #[test]
    fn tests_are_summed_up_in_words() {
        let words = |numbers: [u64; 7]| {
            let [l, p, e, passed, f, s, r] = numbers;
            let ok = if f == 0 && r == 0 { "ok " } else { "" };
            summed_up(&format!("{ok}listed={l} picked={p} executed={e} passed={passed} failed={f} skipped={s} refused={r}\n"))
        };
        assert_eq!(words([0, 2, 2, 2, 0, 0, 0]).as_deref(), Some("ok: 2 tests passed\n"));
        assert_eq!(words([0, 3, 2, 1, 0, 1, 0]).as_deref(), Some("ok: 1 test passed, 1 test skipped\n"));
        assert_eq!(words([0, 3, 3, 2, 1, 0, 0]).as_deref(), Some("1 of 3 tests failed\n"));
        assert_eq!(words([0, 4, 3, 2, 1, 0, 1]).as_deref(), Some("1 of 4 tests failed, 1 test could not run, see above\n"));
        assert_eq!(words([0, 2, 1, 1, 0, 0, 1]).as_deref(), Some("1 test could not run, see above\n"));
        assert_eq!(words([0, 0, 0, 0, 0, 0, 1]).as_deref(), Some("nothing was tested, see above\n"));
        assert_eq!(words([0, 0, 0, 0, 0, 0, 0]).as_deref(), Some("there are no tests here, or none with that name\n"));
        // A list of tests, and anything else, stays as the compiler says it.
        assert_eq!(words([4, 4, 0, 0, 0, 0, 0]), None);
        assert_eq!(summed_up("ok: check\n"), None);
    }

    #[test]
    fn a_project_is_laid_out_and_kept_in_step() {
        let at = folder("lay");
        for (name, text) in [("package.heart", "a"), ("src/one.heart", "b"), ("src/one_tests.heart", "c"), ("words.txt", "d"), (".git/x.heart", "e"), ("target/y.heart", "f")] {
            write(&at.join(name), text.as_bytes()).unwrap();
        }
        let p = Project::around(&at.join("src")).expect("a project");
        assert_eq!((p.root.as_path(), p.here.as_path()), (at.as_path(), Path::new("src")));
        let laid: Vec<String> = p.lay_out().unwrap().into_iter().collect();
        assert_eq!(laid, ["package.blood", "src/one.blood", "src/one_tests.blood", "words.txt"]);
        assert_eq!(fs::read_to_string(p.stage().join("src/one.blood")).unwrap(), "b");
        // One file goes, another changes.
        fs::remove_file(at.join("words.txt")).unwrap();
        write(&at.join("src/one.heart"), b"new").unwrap();
        p.lay_out().unwrap();
        assert!(!p.stage().join("words.txt").exists());
        assert_eq!(fs::read_to_string(p.stage().join("src/one.blood")).unwrap(), "new");
        // The compiler changes its copy of the package, and writes a lock.
        let laid = p.lay_out().unwrap();
        write(&p.stage().join("package.blood"), b"with a dep").unwrap();
        write(&p.stage().join("package.lock"), b"lock").unwrap();
        p.carry_back(&laid).unwrap();
        assert_eq!(fs::read_to_string(at.join("package.heart")).unwrap(), "with a dep");
        assert_eq!(fs::read_to_string(at.join("package.lock")).unwrap(), "lock");
        assert!(!at.join("package.blood").exists());
        // Two files for one place.
        write(&at.join("src/one.blood"), b"x").unwrap();
        assert!(p.lay_out().unwrap_err().contains("both"));
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_workspace_counts_before_the_package_in_it() {
        let at = folder("workspace");
        write(&at.join("workspace.heart"), b"").unwrap();
        write(&at.join("one/package.heart"), b"").unwrap();
        let p = Project::around(&at.join("one")).unwrap();
        assert_eq!((p.root.as_path(), p.here.as_path()), (at.as_path(), Path::new("one")));
        fs::remove_dir_all(&at).unwrap();
        assert!(Project::around(Path::new("/")).is_none());
    }

    #[test]
    fn what_is_made_lands_where_you_stand() {
        let p = Project { root: "/p".into(), here: "app".into(), named: None };
        let words = |args: &[&str]| p.words(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), Path::new("/p/app"));
        assert_eq!(words(&["app.main", "-o", "../out/app"]), ["app.main", "-o", "/p/out/app"]);
        assert_eq!(words(&["-o=demo"]), ["-o=/p/app/demo"]);
        assert_eq!(words(&["-o", "/tmp/x.heart"]), ["-o", "/tmp/x.heart"]);
        assert_eq!(words(&["src/a_tests.heart", "/p/app/b.heart:12"]), ["src/a_tests.blood", "/p/.heart-build/laid-out/app/b.blood:12"]);
    }

    #[test]
    fn one_file_gets_a_small_project_always_in_the_same_place() {
        let at = folder("one");
        let (file, cache) = (at.join("my letter.heart"), at.join("cache"));
        let made = |text: &[u8], cache: PathBuf| Project::for_one("my letter.heart", &file, text, Some(cache)).unwrap();
        let (first, passing) = made(b"a", cache.clone());
        assert!(!passing && first.root.starts_with(&cache));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&cache.metadata().unwrap().permissions()) & 0o777, 0o700);
        assert_eq!(first.lay_out().unwrap().into_iter().collect::<Vec<_>>(), ["package.blood", "src/my letter.blood"]);
        // It was changed: the same place, the new text.
        let (second, _) = made(b"b", cache);
        second.lay_out().unwrap();
        assert_eq!(second.root, first.root);
        assert_eq!(fs::read_to_string(first.stage().join("src/my letter.blood")).unwrap(), "b");
        // Nobody may write there: a file lies where the folder would be.
        write(&at.join("closed"), b"").unwrap();
        let (once, passing) = made(b"c", at.join("closed"));
        assert!(passing && !once.root.starts_with(&at));
        assert_eq!(fs::read_to_string(once.root.join("src/my letter.heart")).unwrap(), "c");
        fs::remove_dir_all(&once.root).unwrap();
        // The place for one time is never one that was there.
        let (one, other) = (passing_folder().unwrap(), passing_folder().unwrap());
        assert_ne!(one, other);
        for at in [one, other] {
            fs::remove_dir(at).unwrap();
        }
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_file_belongs_to_the_project_around_it() {
        let at = folder("of");
        write(&at.join("app/package.heart"), b"").unwrap();
        let p = Project::of("../app/src/one.heart", &at.join("app/src/one.heart")).expect("a project");
        assert_eq!((p.root.as_path(), p.here.as_path()), (at.join("app").as_path(), Path::new("")));
        assert_eq!(p.named, Some(("src/one.blood".to_string(), "../app/src/one.heart".to_string())));
        assert!(Project::of("one.heart", &at.join("one.heart")).is_none());
        fs::remove_dir_all(&at).unwrap();
    }

    #[test]
    fn a_file_named_from_outside_keeps_the_name_you_gave_it() {
        let named = Some(("src/my letter.blood".to_string(), "../my letter.heart".to_string()));
        let p = Project { root: "/c/my letter.heart".into(), here: PathBuf::new(), named };
        let heart = |line: &str| in_heart(&p.in_your_words(line), "/c/my letter.heart/.heart-build/laid-out", "/c/my letter.heart");
        assert_eq!(heart("   --> src/my letter.blood:106:31"), "   --> ../my letter.heart:106:31");
        assert_eq!(heart("error: /c/my letter.heart/.heart-build/laid-out/src/my letter.blood: 1:25: expected"), "error: ../my letter.heart: 1:25: expected");
        assert_eq!(heart("  rerun: blood test 'a.b c' --engine vm"), "  rerun: heart test '../my letter.heart' 'a.b c' --engine vm");
        assert_eq!(heart("  hint: see `package.blood`"), "  hint: see `package.heart`");
        for (file, word) in [("a/b-1_2.heart", "a/b-1_2.heart"), ("über.heart", "über.heart"), ("~a.heart", "'~a.heart'"), ("it's.heart", "'it'\\''s.heart'")] {
            assert_eq!(in_shell(file), word);
        }
    }

    #[test]
    fn what_is_missing_is_said_in_plain_words() {
        let at = folder("missing");
        let says = |verb: &str, args: &[&str]| nothing_to_read(verb, &args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), &at);
        assert_eq!(says("test", &["--engine", "vm", "nowhere.heart"]).as_deref(), Some("there is no file nowhere.heart"));
        assert!(says("test", &["--engine", "vm"]).is_some_and(|why| why.contains("`heart test FILE.heart` takes one file")));
        // Behind the two dashes stand the program's own words.
        assert!(says("run", &["--", "nowhere.heart"]).is_some_and(|why| why.starts_with("there is no project here")));
        // Blood's own store, or its files: that is the compiler's to say.
        assert_eq!(says("test", &["--db", "x"]), None);
        write(&at.join("package.blood"), b"").unwrap();
        assert_eq!(says("test", &[]), None);
        fs::remove_dir_all(&at).unwrap();
    }
}
