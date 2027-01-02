// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! What this computer knows about files that end in `.heart`: that they are Heart's, that they hold text, and how they look.
//! Without it a desktop shows a page with a question mark, and can't look into it.
//!
//! A Mac learns such things only from an app. So Heart's folder gets one, `Heart.app`, that holds nothing else: it can't be
//! opened, and it isn't shown among the apps. A Linux desktop has a list of kinds of files and a folder of icons for each
//! user. Neither needs an administrator. The icons are made from the drawings in `assets/icon` by `heart-icons`.

use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A file that tells the computer about Heart's files, and what it says.
type Told = (PathBuf, Cow<'static, [u8]>);

fn run(program: &Path, args: &[&Path]) -> Result<(), String> {
    match Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{} didn't take it ({status})", program.display())),
        Err(e) => Err(format!("{}: {e}", program.display())),
    }
}

#[cfg(target_os = "macos")]
mod here {
    use super::{Cow, Path, PathBuf, Told, run};

    /// The system's own list of apps and of what each of them knows.
    const LIST: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";

    fn app(home: &Path) -> PathBuf {
        home.join("Heart.app")
    }

    fn about() -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleIdentifier</key>
	<string>com.joinhottub.heart.files</string>
	<key>CFBundleName</key>
	<string>Heart</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>{version}</string>
	<key>CFBundleVersion</key>
	<string>{version}</string>
	<key>CFBundleIconFile</key>
	<string>HeartFile</string>
	<key>LSBackgroundOnly</key>
	<true/>
	<key>UTExportedTypeDeclarations</key>
	<array>
		<dict>
			<key>UTTypeIdentifier</key>
			<string>com.joinhottub.heart-source</string>
			<key>UTTypeDescription</key>
			<string>Heart source code</string>
			<key>UTTypeReferenceURL</key>
			<string>{site}</string>
			<key>UTTypeConformsTo</key>
			<array>
				<string>public.source-code</string>
			</array>
			<key>UTTypeIconFile</key>
			<string>HeartFile.icns</string>
			<key>UTTypeTagSpecification</key>
			<dict>
				<key>public.filename-extension</key>
				<array>
					<string>heart</string>
				</array>
				<key>public.mime-type</key>
				<array>
					<string>text/x-heart</string>
				</array>
			</dict>
		</dict>
	</array>
</dict>
</plist>
"#,
            version = heart_core::HEART_VERSION,
            site = heart_core::HEART_SITE_URL
        )
    }

    pub fn files(home: &Path) -> Vec<Told> {
        let icon = include_bytes!("../../../assets/icon/heart-file.icns").as_slice();
        let inside = app(home).join("Contents");
        vec![(inside.join("Resources/HeartFile.icns"), Cow::Borrowed(icon)), (inside.join("Info.plist"), Cow::Owned(about().into_bytes()))]
    }

    /// What any Heart may have said, and this one takes back.
    pub fn ever(home: &Path) -> Vec<Told> {
        files(home)
    }

    /// Folders that are left empty go as well, up to this one.
    pub fn stays(home: &Path) -> PathBuf {
        home.parent().unwrap_or(home).to_path_buf()
    }

    pub fn listens() -> bool {
        true
    }

    pub fn written(home: &Path) -> Result<(), String> {
        run(Path::new(LIST), &[Path::new("-f"), &app(home)])
    }

    /// The list wants to see the app once more before it goes.
    pub fn going(home: &Path) -> Result<(), String> {
        run(Path::new(LIST), &[Path::new("-u"), &app(home)])
    }

    pub fn gone(_home: &Path) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(any(not(target_os = "macos"), test))]
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod linux {
    use super::{Cow, Path, PathBuf, Told, run};
    use crate::home;

    const KIND: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="text/x-heart">
    <comment>Heart source code</comment>
    <sub-class-of type="text/plain"/>
    <glob pattern="*.heart"/>
  </mime-type>
</mime-info>
"#;

    /// KDE's own sets of icons. It looks for a kind of file in the set that it uses, finds one for any text there, and asks no
    /// further. So a set that is installed gets Heart's icon as well, in this user's own folder.
    const SETS: [&str; 2] = ["breeze", "breeze-dark"];

    fn installed(set: &str) -> bool {
        let named = std::env::var_os("XDG_DATA_DIRS").filter(|d| !d.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        std::env::split_paths(&named).any(|folder| folder.join("icons").join(set).join("index.theme").is_file())
    }

    /// Where this user's own additions to the desktop are kept.
    pub fn data() -> Option<PathBuf> {
        let named = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|d| d.is_absolute());
        named.or_else(|| home::user().map(|u| u.join(".local/share")))
    }

    /// The name of an icon is the kind of file, with a dash.
    pub fn files_in(data: &Path, sets: &[&str]) -> Vec<Told> {
        const TINY: &[u8] = include_bytes!("../../../assets/icon/heart-file-16.png");
        const SMALL: &[u8] = include_bytes!("../../../assets/icon/heart-file-32.png");
        const DRAWN: &[u8] = include_bytes!("../../../assets/icon/heart-file.svg");
        let icon = |folder: &str, ending: &str, bytes: &'static [u8]| {
            (data.join("icons").join(folder).join("text-x-heart").with_extension(ending), Cow::Borrowed(bytes))
        };
        let mut files = vec![
            icon("hicolor/16x16/mimetypes", "png", TINY),
            icon("hicolor/32x32/mimetypes", "png", SMALL),
            icon("hicolor/48x48/mimetypes", "png", include_bytes!("../../../assets/icon/heart-file-48.png")),
            icon("hicolor/128x128/mimetypes", "png", include_bytes!("../../../assets/icon/heart-file-128.png")),
            icon("hicolor/scalable/mimetypes", "svg", DRAWN),
        ];
        for set in sets {
            files.push(icon(&format!("{set}/mimetypes/16"), "png", TINY));
            files.push(icon(&format!("{set}/mimetypes/32"), "png", SMALL));
            files.push(icon(&format!("{set}/mimetypes/64"), "svg", DRAWN));
        }
        files.push((data.join("mime/packages/heart.xml"), Cow::Borrowed(KIND.as_bytes())));
        files
    }

    pub fn files(_home: &Path) -> Vec<Told> {
        let sets: Vec<&str> = SETS.into_iter().filter(|set| installed(set)).collect();
        data().map(|data| files_in(&data, &sets)).unwrap_or_default()
    }

    /// Also for a set of icons that was here and is gone.
    pub fn ever(_home: &Path) -> Vec<Told> {
        data().map(|data| files_in(&data, &SETS)).unwrap_or_default()
    }

    pub fn stays(home: &Path) -> PathBuf {
        data().unwrap_or_else(|| home.to_path_buf())
    }

    /// A computer without a desktop has nobody to tell.
    pub fn listens() -> bool {
        home::on_path("update-mime-database").is_some()
    }

    pub fn written(_home: &Path) -> Result<(), String> {
        let (Some(data), Some(list)) = (data(), home::on_path("update-mime-database")) else { return Ok(()) };
        run(&list, &[&data.join("mime")])?;
        // A desktop that remembers its icons looks again when their folder is newer, and some keep a list of their own.
        let icons = data.join("icons/hicolor");
        if let Ok(folder) = std::fs::File::open(&icons) {
            let _ = folder.set_modified(std::time::SystemTime::now());
        }
        match home::on_path("gtk-update-icon-cache").filter(|_| icons.join("icon-theme.cache").is_file()) {
            Some(again) => run(&again, &[Path::new("-qtf"), &icons]),
            None => Ok(()),
        }
    }

    pub fn going(_home: &Path) -> Result<(), String> {
        Ok(())
    }

    /// The list is made again without Heart. Whoever makes it wants to see its folder, also when nothing is left in there.
    pub fn gone(home: &Path) -> Result<(), String> {
        if let Some(kinds) = data().map(|data| data.join("mime/packages")) {
            std::fs::create_dir_all(&kinds).map_err(|e| format!("{}: {e}", kinds.display()))?;
        }
        written(home)
    }
}
#[cfg(not(target_os = "macos"))]
use linux as here;

fn is_told((at, says): &Told) -> bool {
    fs::read(at).is_ok_and(|now| now == says.as_ref())
}

fn write((at, says): &Told) -> Result<(), String> {
    let done = at.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(at, says));
    done.map_err(|e| format!("{}: {e}", at.display()))
}

/// Takes the files away, and the folders that are empty without them.
fn take_back(files: &[Told], stays: &Path) -> Result<bool, String> {
    let mut any = false;
    for (at, _) in files {
        match fs::remove_file(at) {
            Ok(()) => any = true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", at.display())),
        }
        let mut folders = at.ancestors().skip(1).take_while(|folder| *folder != stays && folder.starts_with(stays));
        while folders.next().is_some_and(|folder| fs::remove_dir(folder).is_ok()) {}
    }
    Ok(any)
}

/// Whether there is a desktop here that would show an icon.
pub fn shown() -> bool {
    here::listens()
}

/// Whether the computer was told, and told what this Heart would say.
pub fn known(home: &Path) -> bool {
    let files = here::files(home);
    !files.is_empty() && files.iter().all(is_told)
}

/// Whether anything of it is here, also what an earlier Heart said.
pub fn begun(home: &Path) -> bool {
    here::ever(home).iter().any(|(at, _)| at.exists())
}

/// Tells the computer what `.heart` files are. Saying it again does no harm.
pub fn make_known(home: &Path) -> Result<(), String> {
    here::files(home).iter().filter(|told| !is_told(told)).try_for_each(write)?;
    here::written(home)
}

/// Takes it back. Whether there was anything to take.
pub fn forget(home: &Path) -> Result<bool, String> {
    if !begun(home) {
        return Ok(false);
    }
    let asked = here::going(home);
    let any = take_back(&here::ever(home), &here::stays(home))?;
    asked.and_then(|()| here::gone(home)).map(|()| any)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!("heart-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        at
    }

    #[test]
    fn a_linux_desktop_is_told_and_forgets_without_a_trace() {
        let data = folder("linux");
        // Somebody else's icon lies in one of the same folders.
        let other = data.join("icons/hicolor/48x48/mimetypes/other.png");
        write(&(other.clone(), Cow::Borrowed(b"x"))).unwrap();
        let files = linux::files_in(&data, &["breeze"]);
        assert!(!files.iter().any(is_told));
        files.iter().try_for_each(write).unwrap();
        assert!(files.iter().all(is_told));
        let names: Vec<String> = files.iter().map(|(at, _)| at.strip_prefix(&data).unwrap().display().to_string()).collect();
        assert!(names.contains(&"icons/hicolor/16x16/mimetypes/text-x-heart.png".into()) && names.contains(&"icons/hicolor/scalable/mimetypes/text-x-heart.svg".into()));
        assert!(names.contains(&"icons/breeze/mimetypes/64/text-x-heart.svg".into()) && !names.iter().any(|name| name.contains("breeze-dark")));
        assert_eq!((take_back(&files, &data), take_back(&files, &data)), (Ok(true), Ok(false)));
        let left: Vec<_> = data.read_dir().unwrap().flatten().map(|e| e.file_name()).collect();
        assert!(left == ["icons"] && other.is_file() && !data.join("icons/hicolor/16x16").exists() && !data.join("icons/breeze").exists());
        fs::remove_dir_all(&data).unwrap();
    }

    /// The pictures are the sizes that their folders say.
    #[test]
    fn every_icon_lies_in_the_folder_of_its_size() {
        for (at, bytes) in linux::files_in(Path::new("/d"), &["breeze"]).iter().filter(|(at, _)| at.extension().is_some_and(|e| e == "png")) {
            let (wide, name) = (u32::from_be_bytes(bytes[16..20].try_into().unwrap()), at.to_str().unwrap());
            assert!(name.contains(&format!("/{wide}x{wide}/mimetypes/")) || name.contains(&format!("/mimetypes/{wide}/")), "{name}");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_mac_is_told_by_an_app_that_apple_can_read() {
        let home = folder("mac");
        let files = here::files(&home);
        files.iter().try_for_each(write).unwrap();
        assert!(known(&home) && begun(&home));
        let list = home.join("Heart.app/Contents/Info.plist");
        let ask = |key: &str| {
            let said = Command::new("/usr/bin/plutil").args(["-extract", key, "raw", "-o", "-"]).arg(&list).output().unwrap();
            String::from_utf8_lossy(&said.stdout).trim().to_string()
        };
        let kind = |key: &str| ask(&format!("UTExportedTypeDeclarations.0.{key}"));
        assert_eq!(kind("UTTypeIdentifier"), "com.joinhottub.heart-source");
        assert_eq!(kind("UTTypeConformsTo.0"), "public.source-code");
        assert_eq!(kind("UTTypeTagSpecification.public\\.filename-extension.0"), "heart");
        assert_eq!(ask("CFBundleVersion"), heart_core::HEART_VERSION);
        assert!(list.with_file_name("Resources").join(kind("UTTypeIconFile")).is_file());
        // An earlier Heart said something else.
        fs::write(&list, b"old").unwrap();
        assert!(!known(&home) && begun(&home));
        assert_eq!(take_back(&files, &here::stays(&home)), Ok(true));
        assert!(!home.exists() && here::stays(&home).is_dir());
    }
}
