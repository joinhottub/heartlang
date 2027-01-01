// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! `heart new NAME`: a small program to begin with, that already has a rhythm and two tests.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

/// Each file of it, with `hello` where the name goes. They lie in `start/`, so that the tests and the compiler read the
/// same ones.
pub const FILES: [(&str, &str); 5] = [
    ("package.heart", include_str!("../start/package.heart")),
    ("src/hello.heart", include_str!("../start/src/hello.heart")),
    ("src/hello_tests.heart", include_str!("../start/src/hello_tests.heart")),
    ("AGENTS.md", include_str!("../start/AGENTS.md")),
    (".gitignore", "/.heart-build/\n/hello\n"),
];

/// The words that Blood 0.0.30 keeps for itself: each was tried as a package's name, and the compiler refused it.
const TAKEN: [&str; 26] = [
    "break", "const", "continue", "else", "ensures", "enum", "false", "fn", "for", "if", "let", "loop", "match", "move", "mut",
    "namespace", "priv", "region", "requires", "return", "self", "std", "struct", "test", "true", "while",
];

/// The name a program gets from its folder's name.
pub fn name_from(folder: &str) -> Result<String, String> {
    let name: String = folder.chars().map(|c| if c == '-' || c == ' ' { '_' } else { c.to_ascii_lowercase() }).collect();
    let good = name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !good || name.len() > 64 {
        return Err(format!("\"{folder}\" can't be a program's name: start with a letter, then letters, digits and _"));
    }
    if TAKEN.contains(&name.as_str()) {
        return Err(format!("\"{name}\" is a word of the language. Take another name, my_{name} for example"));
    }
    Ok(name)
}

pub fn write(folder: &Path) -> Result<String, String> {
    let name = name_from(folder.file_name().and_then(|n| n.to_str()).ok_or("heart new needs a name, like: heart new hello")?)?;
    // An empty folder is as good as none. A file, or a folder with something in it, stays as it is.
    if folder.exists() && !folder.read_dir().is_ok_and(|mut list| list.next().is_none()) {
        return Err(format!("{} is there already", folder.display()));
    }
    for (file, text) in FILES {
        let at = folder.join(file.replace("hello", &name));
        if let Some(parent) = at.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&at, text.replace("hello", &name)).map_err(|e| format!("{}: {e}", at.display()))?;
    }
    Ok(name)
}

pub fn command(args: &[String]) -> ExitCode {
    let [folder] = args else {
        eprintln!("usage: heart new NAME");
        return ExitCode::from(2);
    };
    match write(Path::new(folder)) {
        Ok(name) => {
            println!(
                "{folder}\n  package.heart           its name, and what it may reach\n  src/{name}.heart{0}the program\n  src/{name}_tests.heart{1}its tests\n  AGENTS.md               for a coding agent\n\nNext:\n  cd {folder}\n  heart test\n  heart run",
                " ".repeat(14usize.saturating_sub(name.len()).max(1)),
                " ".repeat(8usize.saturating_sub(name.len()).max(1)),
            );
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("heart new: {why}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_gives_its_program_a_name() {
        assert_eq!(name_from("hello").as_deref(), Ok("hello"));
        assert_eq!(name_from("My-Beat 2").as_deref(), Ok("my_beat_2"));
        for bad in ["", "2beats", "über", "a/b", "test", "std", ".hidden"] {
            assert!(name_from(bad).is_err(), "{bad}");
        }
        assert!(TAKEN.is_sorted());
    }

    #[test]
    fn a_program_is_written_under_its_own_name_and_never_over_another() {
        let at = std::env::temp_dir().join(format!("heart-new-{}", std::process::id())).join("my-beat");
        let _ = fs::remove_dir_all(&at);
        assert_eq!(write(&at).as_deref(), Ok("my_beat"));
        assert!(fs::read_to_string(at.join("src/my_beat.heart")).unwrap().starts_with("namespace my_beat\n"));
        assert!(fs::read_to_string(at.join("package.heart")).unwrap().contains("entry: \"my_beat.main\""));
        assert!(write(&at).unwrap_err().contains("already"));
        fs::remove_dir_all(at.parent().unwrap()).unwrap();
    }
}
