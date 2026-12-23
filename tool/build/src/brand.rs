//! The game's name and icon in the finished game's own copy of the runtime, for the places where the system reads
//! the runtime's files: Task Manager on Windows; the menu bar, the Dock and Force Quit on macOS. Only the copy in
//! the output folder is written, and before its files are listed in the record, so the launcher checks the named ones.

use crate::{At, Error, Result};
use ignis_record::record::Platform;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What came of it: the runtime carries the game's name, or it keeps its own, with the reason.
#[derive(Debug, PartialEq, Eq)]
pub enum Named {
    Yes,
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
    match platform {
        Platform::Windows => windows(&dir.join(program), name, ico),
        Platform::Macos => match program.split_once(".app/") {
            Some((app, _)) => macos(&dir.join(format!("{app}.app")), name, icns, identity),
            None => Ok(Named::Kept("its program is not inside an app".into())),
        },
    }
}

/// The file description (what Task Manager shows) and the main icon of the program.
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
    }
    resources.set_version_info(&version).map_err(|e| bad(e.to_string()))?;
    image.set_resource_directory(resources).map_err(|e| bad(e.to_string()))?;
    image.write_file(program).map_err(|e| bad(e.to_string()))?;
    Ok(Named::Yes)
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

/// `CFBundleName`, `CFBundleDisplayName` and the icon of the runtime's app. A signature over the whole app is made
/// again: ad hoc for one that was ad hoc, with `identity` for one that somebody signed.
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
    dict.insert("CFBundleName".into(), name.into());
    dict.insert("CFBundleDisplayName".into(), name.into());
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
    if let Some(identity) = sign_with {
        let done = Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", identity, "--preserve-metadata=identifier,entitlements,flags,runtime"])
            .arg(app)
            .output()
            .at(app)?;
        if !done.status.success() {
            return Err(bad(format!("codesign: {}", String::from_utf8_lossy(&done.stderr).trim())));
        }
    }
    Ok(Named::Yes)
}

/// The team that signed the app; `None` for an ad hoc signature.
fn team(app: &Path) -> Result<Option<String>> {
    let said = Command::new("/usr/bin/codesign").arg("-dvv").arg(app).output().at(app)?;
    let text = String::from_utf8_lossy(&said.stderr);
    Ok(text
        .lines()
        .find_map(|l| l.strip_prefix("TeamIdentifier="))
        .filter(|t| *t != "not set")
        .map(str::to_string))
}
