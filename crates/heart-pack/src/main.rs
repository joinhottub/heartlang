// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![forbid(unsafe_code)]

//! Packs the built `heart` command into the archives that people download:
//!
//! ```text
//! heart-pack OUT Darwin-arm64=PATH Linux-x86_64=PATH Linux-aarch64=PATH
//! ```
//!
//! Each archive is named the way the computer it is for names itself (`uname -sm`), and holds one folder, `.heart`, so that
//! `tar -xzC ~` puts Heart where it belongs. The same files always give the same bytes: no time of day, no names of people.
//! `SHA256SUMS.txt` lists what was made. Needs `gzip`.

use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

type Done<T> = Result<T, Box<dyn Error>>;

/// What lies beside the command, from the root of the repository.
const BESIDE: [(&str, &str); 5] = [
    (".heart/README.md", "crates/heart-pack/home.md"),
    (".heart/NOTICE", "NOTICE"),
    (".heart/LICENSE-BLOOD.txt", "LICENSE"),
    (".heart/LICENSE-MIT.txt", "HEART_LICENSE_MIT.txt"),
    (".heart/LICENSE-APACHE.txt", "HEART_LICENSE_APACHE.txt"),
];

/// Midnight on January 1, 2027, in every archive.
const TIME: u64 = 1_798_761_600;

/// One entry of a tar archive (ustar), padded to whole blocks. A name that ends with `/` is a folder.
fn entry(name: &str, program: bool, bytes: &[u8]) -> Done<Vec<u8>> {
    if name.len() > 99 || !name.starts_with(".heart/") || name.contains("..") {
        return Err(format!("{name} does not belong into the archive").into());
    }
    let folder = name.ends_with('/');
    let mut head = vec![0u8; 512];
    let mut put = |at: usize, text: &str| head[at..at + text.len()].copy_from_slice(text.as_bytes());
    put(0, name);
    put(100, if folder || program { "0000755\0" } else { "0000644\0" });
    put(108, "0000000\0");
    put(116, "0000000\0");
    put(124, &format!("{:011o}\0", bytes.len()));
    put(136, &format!("{TIME:011o}\0"));
    put(148, "        ");
    put(156, if folder { "5" } else { "0" });
    put(257, "ustar\x0000");
    let sum: u32 = head.iter().map(|b| u32::from(*b)).sum();
    head[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    head.extend_from_slice(bytes);
    head.resize(head.len().next_multiple_of(512), 0);
    Ok(head)
}

fn archive(root: &Path, heart: &[u8]) -> Done<Vec<u8>> {
    let mut tar = entry(".heart/", false, b"")?;
    tar.extend(entry(".heart/bin/", false, b"")?);
    tar.extend(entry(".heart/bin/heart", true, heart)?);
    for (name, file) in BESIDE {
        tar.extend(entry(name, false, &fs::read(root.join(file)).map_err(|e| format!("{file}: {e}"))?)?);
    }
    tar.resize(tar.len() + 1024, 0);
    Ok(tar)
}

fn gzip(bytes: &[u8]) -> Done<Vec<u8>> {
    let mut child = Command::new("gzip").args(["-n", "-9", "-c"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut to = child.stdin.take().ok_or("gzip takes nothing")?;
    let bytes = bytes.to_vec();
    let feeding = std::thread::spawn(move || to.write_all(&bytes));
    let out = child.wait_with_output()?;
    feeding.join().map_err(|_| "gzip was not fed")??;
    if out.status.success() { Ok(out.stdout) } else { Err("gzip failed".into()) }
}

/// Whether a program is for the computer its archive is named after: an archive with the wrong one would be worse than none.
fn is_for(name: &str, program: &[u8]) -> bool {
    match name {
        "Darwin-arm64" => program.starts_with(&[0xcf, 0xfa, 0xed, 0xfe, 0x0c, 0, 0, 1]),
        "Linux-x86_64" => program.starts_with(b"\x7fELF\x02\x01") && program.get(18..20) == Some(&[0x3e, 0]),
        "Linux-aarch64" => program.starts_with(b"\x7fELF\x02\x01") && program.get(18..20) == Some(&[0xb7, 0]),
        _ => false,
    }
}

fn main() -> Done<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, programs) = args.split_first().filter(|(_, p)| !p.is_empty()).ok_or("usage: heart-pack OUT Darwin-arm64=PATH …")?;
    // The project is where you stand, if it is one: a tool built on another computer would look for it over there.
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (out, root) = (Path::new(out), if Path::new("crates/heart-pack/home.md").is_file() { ".".into() } else { built });
    fs::create_dir_all(out)?;
    let mut sums = String::new();
    for pair in programs {
        let (name, path) = pair.split_once('=').ok_or_else(|| format!("{pair}: which computer is it for?"))?;
        let heart = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        if !is_for(name, &heart) {
            return Err(format!("{path} is no program for {name}").into());
        }
        let (file, bytes) = (format!("heart-{name}.tar.gz"), gzip(&archive(&root, &heart)?)?);
        fs::write(out.join(&file), &bytes)?;
        let sum: String = hottub_seal_core::sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        println!("{sum}  {file}  {} bytes", bytes.len());
        sums += &format!("{sum}  {file}\n");
    }
    fs::write(out.join("SHA256SUMS.txt"), sums)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_is_whole_blocks_with_a_right_sum() {
        let e = entry(".heart/bin/heart", true, &[7; 600]).unwrap();
        assert_eq!(e.len(), 512 + 1024);
        let told = u32::from_str_radix(std::str::from_utf8(&e[148..154]).unwrap(), 8).unwrap();
        let sum: u32 = e[..512].iter().enumerate().map(|(i, b)| if (148..156).contains(&i) { 32 } else { u32::from(*b) }).sum();
        assert_eq!(told, sum);
        for bad in ["/etc/passwd", ".heart/../.zshrc", ".zshrc"] {
            assert!(entry(bad, false, b"").is_err(), "{bad}");
        }
    }

    #[test]
    fn a_program_for_another_computer_is_refused() {
        let elf = |machine: u8| [b"\x7fELF\x02\x01\x01".as_slice(), &[0; 11], &[machine, 0]].concat();
        assert!(is_for("Linux-x86_64", &elf(0x3e)) && is_for("Linux-aarch64", &elf(0xb7)));
        assert!(!is_for("Linux-x86_64", &elf(0xb7)) && !is_for("Darwin-arm64", &elf(0x3e)) && !is_for("Windows", &elf(0x3e)));
    }
}
