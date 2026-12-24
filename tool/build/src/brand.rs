//! The game's name and icon in the finished game's own copy of the runtime, for the places where the system reads
//! the runtime's files: Task Manager and the file's properties on Windows; the menu bar, the Dock, Force Quit and the
//! camera and microphone questions on macOS. There the copy also stops offering itself as a web browser. Only the copy
//! in the output folder is written, and before its files are listed in the record, so the launcher checks the named ones.

use crate::{At, Error, Result};
use ignis_record::files::FileList;
use ignis_record::record::Platform;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What came of it: the runtime carries the game's name, or it keeps its own, with the reason.
#[derive(Debug, PartialEq, Eq)]
pub enum Named {
    /// The files that naming writes, below the folder it was given. One that ends in `/` stands for all below it.
    Yes(Vec<String>),
    Kept(String),
}

/// `dir` is the copy of the runtime, `program` the runtime's program below it.
pub fn apply(
    platform: Platform,
    dir: &Path,
    program: &str,
    name: &str,
    ico: &[u8],
    icns: &[u8],
    identity: Option<&str>,
) -> Result<Named> {
    let (named, below) = match platform {
        Platform::Windows => (windows(&dir.join(program), name, ico)?, String::new()),
        Platform::Macos => match program.split_once(".app/") {
            Some((app, _)) => {
                (macos(&dir.join(format!("{app}.app")), name, icns, identity)?, format!("{app}.app/"))
            }
            None => (Named::Kept("its program is not inside an app".into()), String::new()),
        },
    };
    Ok(match named {
        // The program is written too: by the change itself on Windows, by the new signature on macOS.
        Named::Yes(files) => {
            Named::Yes(files.iter().map(|f| format!("{below}{f}")).chain([program.to_string()]).collect())
        }
        kept => kept,
    })
}

/// The named copy against the runtime's own list: apart from the files naming writes (`may`), nothing is new, gone or
/// changed. The copy is listed and signed for the game after this, so anything else would be signed with it.
pub fn only_named(may: &[String], before: &FileList, after: &FileList) -> Result<()> {
    let allowed = |p: &str| may.iter().any(|m| m == p || (m.ends_with('/') && p.starts_with(m.as_str())));
    let files =
        |l: &FileList| l.files.iter().map(|f| (f.path.clone(), f.clone())).collect::<BTreeMap<_, _>>();
    let links =
        |l: &FileList| l.links.iter().map(|l| (l.path.clone(), l.target.clone())).collect::<BTreeMap<_, _>>();
    let changed = |path: &str| {
        Err(Error::Runtime(format!("{path:?} of the runtime is not as it was, and naming does not write it")))
    };
    let (was, is) = (files(before), files(after));
    for path in was.keys().chain(is.keys()).collect::<BTreeSet<_>>() {
        if !allowed(path) && was.get(path) != is.get(path) {
            return changed(path);
        }
    }
    let (was, is) = (links(before), links(after));
    for path in was.keys().chain(is.keys()).collect::<BTreeSet<_>>() {
        if was.get(path) != is.get(path) {
            return changed(path);
        }
    }
    Ok(())
}

/// The file description (what Task Manager shows), the product name and the main icon of the program. The original file
/// name, the internal name and the copyright stay the runtime's, so that anybody can see what the program is made of.
pub fn windows(program: &Path, name: &str, ico: &[u8]) -> Result<Named> {
    let data = fs::read(program).at(program)?;
    if !data.starts_with(b"MZ") {
        return Ok(Named::Kept("its program is not a Windows program".into()));
    }
    let bad = |why: String| Error::Runtime(format!("{} cannot take the game's name: {why}", program.display()));
    let mut image = editpe::Image::parse(data).map_err(|e| bad(e.to_string()))?;
    if image.data_directory(editpe::DataDirectoryType::CertificateTable).is_some_and(|d| d.size != 0) {
        return Ok(Named::Kept("it is signed already, and the signature would no longer hold".into()));
    }
    let mut resources = image.resource_directory().cloned().unwrap_or_default();
    first_icon(&mut resources, ico).ok_or_else(|| bad("it has no icon to replace".into()))?;
    let version = resources.get_version_info().map_err(|e| bad(e.to_string()))?;
    let Some(mut version) = version.filter(|v| !v.strings.is_empty()) else {
        return Err(bad("it has no version resource".into()));
    };
    for table in &mut version.strings {
        table.strings.insert("FileDescription".into(), name.into());
        table.strings.insert("ProductName".into(), name.into());
    }
    resources.set_version_info(&version).map_err(|e| bad(e.to_string()))?;
    image.set_resource_directory(resources).map_err(|e| bad(e.to_string()))?;
    image.write_file(program).map_err(|e| bad(e.to_string()))?;
    Ok(Named::Yes(vec![]))
}

/// Puts `ico` (one image) into the program's first group of icons, which is the one the system shows for it. The
/// group keeps its name and place: the browser finds its other icons by their position, and the system looks names
/// up in sorted order, so no group is added.
fn first_icon(resources: &mut editpe::ResourceDirectory, ico: &[u8]) -> Option<()> {
    use editpe::{ResourceData, ResourceEntry, ResourceEntryName, ResourceTable};
    let (entry, image) = (ico.get(6..18)?, ico.get(22..)?);
    let data = |bytes: Vec<u8>| {
        let mut d = ResourceData::default();
        d.set_data(bytes);
        ResourceEntry::Data(d)
    };
    let (images, groups) = (ResourceEntryName::ID(3), ResourceEntryName::ID(14));
    let root = resources.root_mut();
    let table = root.get_mut(&images)?.as_table_mut()?;
    let used = table.entries().into_iter().filter_map(|n| match n {
        ResourceEntryName::ID(id) => Some(*id),
        ResourceEntryName::Name(_) => None,
    });
    let id = u16::try_from(used.max().unwrap_or(0) + 1).ok()?;
    let mut languages = ResourceTable::default();
    languages.insert(ResourceEntryName::ID(1033), data(image.to_vec()));
    table.insert(ResourceEntryName::ID(id.into()), ResourceEntry::Table(languages));
    // The group's own form of one entry: the file's, with the image's id in place of its position.
    let group = [&[0, 0, 1, 0, 1, 0], entry, &id.to_le_bytes()].concat();
    let table = root.get_mut(&groups)?.as_table_mut()?;
    let first = (*table.entries().first()?).clone();
    let languages = table.get_mut(&first)?.as_table_mut()?;
    for language in languages.entries().into_iter().cloned().collect::<Vec<_>>() {
        match languages.get_mut(&language)? {
            ResourceEntry::Data(d) => d.set_data(group.clone()),
            ResourceEntry::Table(_) => return None,
        }
    }
    Some(())
}

/// `CFBundleName`, `CFBundleDisplayName`, the icon and the camera and microphone texts of the runtime's app, without
/// what offers it as a web browser. A signature over the whole app is made again, if the old one holds: ad hoc for one
/// that was ad hoc, with `identity` for one that somebody signed.
pub fn macos(app: &Path, name: &str, icns: &[u8], identity: Option<&str>) -> Result<Named> {
    let file = app.join("Contents/Info.plist");
    if !file.is_file() {
        return Ok(Named::Kept("its app has no Info.plist".into()));
    }
    let bad = |why: String| Error::Runtime(format!("{} cannot take the game's name: {why}", app.display()));
    // Without this file only the single programs are signed (as the linker leaves them), and they do not cover
    // Info.plist.
    let sealed = app.join("Contents/_CodeSignature/CodeResources").is_file();
    let mut sign_with = None;
    if sealed {
        if !cfg!(target_os = "macos") {
            return Ok(Named::Kept("its app is signed, and only macOS can sign it again".into()));
        }
        // What is signed again is what was signed: not an app that was damaged or changed since.
        let holds = Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", "--deep"])
            .arg(app)
            .output()
            .at(app)?;
        if !holds.status.success() {
            return Err(bad(format!(
                "its signature does not hold: {}",
                String::from_utf8_lossy(&holds.stderr).trim()
            )));
        }
        sign_with = match (team(app)?, identity) {
            (None, _) => Some(identity.unwrap_or("-")),
            (Some(_), Some(identity)) => Some(identity),
            (Some(team), None) => {
                return Ok(Named::Kept(format!(
                    "its app is signed by team {team}: give the same identity with --sign-macos, so that it can be signed again"
                )));
            }
        };
    }
    let mut plist = plist::Value::from_file(&file).map_err(|e| bad(format!("Info.plist: {e}")))?;
    let Some(dict) = plist.as_dictionary_mut() else {
        return Err(bad("Info.plist is not a dictionary".into()));
    };
    let own = dict.get("CFBundleName").and_then(|v| v.as_string()).unwrap_or_default().to_string();
    dict.insert("CFBundleName".into(), name.into());
    dict.insert("CFBundleDisplayName".into(), name.into());
    // A game opens no address and no file, so it is not offered as a web browser or under "Open With".
    dict.remove("CFBundleURLTypes");
    dict.remove("CFBundleDocumentTypes");
    let left = dict.get_mut("NSUserActivityTypes").and_then(|v| v.as_array_mut()).map(|kinds| {
        kinds.retain(|k| k.as_string() != Some("NSUserActivityTypeBrowsingWeb"));
        kinds.len()
    });
    if left == Some(0) {
        dict.remove("NSUserActivityTypes");
    }
    // With this key macOS takes the icon from Assets.car and never looks at the .icns file.
    dict.remove("CFBundleIconName");
    let mut icon = dict.get("CFBundleIconFile").and_then(|v| v.as_string()).unwrap_or("app.icns").to_string();
    if !icon.ends_with(".icns") {
        icon.push_str(".icns");
    }
    if icon.contains(['/', '\\']) {
        return Err(bad(format!("CFBundleIconFile {icon:?} is not a plain file name")));
    }
    dict.insert("CFBundleIconFile".into(), icon.clone().into());
    let resources: PathBuf = app.join("Contents/Resources");
    fs::create_dir_all(&resources).at(&resources)?;
    fs::write(resources.join(&icon), icns).at(&resources)?;
    plist.to_file_xml(&file).map_err(|e| bad(format!("Info.plist: {e}")))?;
    let mut wrote = vec!["Contents/Info.plist".to_string(), format!("Contents/Resources/{icon}")];
    wrote.extend(questions(&resources, &own, name)?);
    if let Some(identity) = sign_with {
        let done = Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", identity, "--preserve-metadata=identifier,entitlements,flags,runtime"])
            .arg(app)
            .output()
            .at(app)?;
        if !done.status.success() {
            return Err(bad(format!("codesign: {}", String::from_utf8_lossy(&done.stderr).trim())));
        }
        wrote.push("Contents/_CodeSignature/".into());
    }
    Ok(Named::Yes(wrote))
}

/// macOS loads a library into a signed program only if the same team signed it, so the shop's own signature is not
/// enough.
pub fn sign_library(file: &Path, identity: &str) -> Result<()> {
    let done = Command::new("/usr/bin/codesign")
        .args(["--force", "--options", "runtime", "--sign", identity])
        .arg(file)
        .output()
        .at(file)?;
    if !done.status.success() {
        let said = String::from_utf8_lossy(&done.stderr);
        return Err(Error::Runtime(format!("{}: codesign: {}", file.display(), said.trim())));
    }
    Ok(())
}

/// macOS asks a player for the camera or the microphone with a text of the app, in the player's language, and that text
/// names the runtime (`own`). In the game's copy it names the game. Gives the files it wrote, below the app.
fn questions(resources: &Path, own: &str, name: &str) -> Result<Vec<String>> {
    const KEYS: [&str; 2] = ["NSCameraUsageDescription", "NSMicrophoneUsageDescription"];
    let mut wrote = vec![];
    if own.is_empty() {
        return Ok(wrote);
    }
    // The texts are lines of `key = "value";`.
    let name = name.replace('\\', r"\\").replace('"', r#"\""#);
    for folder in fs::read_dir(resources).at(resources)? {
        let folder = folder.at(resources)?.file_name();
        let Some(folder) = folder.to_str().filter(|f| f.ends_with(".lproj")) else {
            continue;
        };
        let file = resources.join(folder).join("InfoPlist.strings");
        if !file.is_file() {
            continue;
        }
        let was = fs::read_to_string(&file).at(&file)?;
        let is: String = was
            .split_inclusive('\n')
            .map(|line| match line.split_once('=') {
                Some((key, value)) if KEYS.contains(&key.trim().trim_matches('"')) => {
                    format!("{key}={}", value.replace(own, &name))
                }
                _ => line.to_string(),
            })
            .collect();
        if is != was {
            fs::write(&file, is).at(&file)?;
            wrote.push(format!("Contents/Resources/{folder}/InfoPlist.strings"));
        }
    }
    Ok(wrote)
}

/// The team that signed the app; `None` for an ad hoc signature.
fn team(app: &Path) -> Result<Option<String>> {
    let said = Command::new("/usr/bin/codesign").arg("-dvv").arg(app).output().at(app)?;
    let text = String::from_utf8_lossy(&said.stderr);
    if !said.status.success() {
        return Err(Error::Runtime(format!("{}: codesign -dvv failed: {}", app.display(), text.trim())));
    }
    Ok(text
        .lines()
        .find_map(|l| l.strip_prefix("TeamIdentifier="))
        .filter(|t| *t != "not set")
        .map(str::to_string))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn a_signature_that_cannot_be_read_is_an_error_not_ad_hoc() {
        let dir = tempfile::tempdir().unwrap();
        for app in [dir.path().join("Missing.app"), dir.path().to_path_buf()] {
            assert!(super::team(&app).is_err(), "{}", app.display());
        }
    }
}
