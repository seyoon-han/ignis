//! What goes into the package besides the studio's files: the web app manifest and the headers.

use crate::bundle::{Body, Resource};
use crate::web::WebBuild;
use crate::{Error, Result};
use ignis_record::game::{Game, Graphics, WindowMode};
use serde_json::json;

const MANIFEST: &str = ".well-known/manifest.webmanifest";
const OURS: &str = ".well-known/ignis/";

/// In an isolated app every one of these is off unless the manifest names it. Camera, microphone and
/// the like are left out on purpose; a game that needs them needs a field in `ignis.game.json` first.
const FEATURES: [&str; 7] = [
    "autoplay",
    "clipboard-write",
    "cross-origin-isolated",
    "fullscreen",
    "gamepad",
    "keyboard-map",
    "screen-wake-lock",
];

/// The resources of the package, and how many of them at the front belong to the start (see [`start_files`]).
pub fn resources(game: &Game, web: &WebBuild, icon: Vec<u8>) -> Result<(Vec<Resource>, usize)> {
    let taken =
        |n: &str| n.starts_with(OURS) || [MANIFEST, ".well-known/_generated_install_page.html"].contains(&n);
    if let Some(f) = web.files.iter().find(|f| taken(&f.name.to_ascii_lowercase())) {
        return Err(Error::Web(format!("{:?} is a name that the package needs itself", f.name)));
    }

    let policy = policy(&game.servers);
    let resource = |name: &str, body| Resource {
        name: name.into(),
        headers: vec![
            ("content-security-policy", policy.clone()),
            ("content-type", content_type(name).into()),
        ],
        body,
    };
    let own = |name: &str, data: Vec<u8>| resource(&format!("{OURS}{name}"), Body::Bytes(data));
    let json = |v: serde_json::Value| v.to_string().into_bytes();

    let mut out = vec![];
    out.extend(web.files.iter().map(|f| {
        let body = Body::File { path: f.path.clone(), offset: 0, size: f.size, sha256: Some(f.sha256) };
        resource(&f.name, body)
    }));

    let size = u32::from_be_bytes(icon[16..20].try_into().expect("a PNG made by this tool"));
    let policy: serde_json::Map<_, _> = FEATURES.iter().map(|f| (f.to_string(), json!(["self"]))).collect();
    let mut manifest = json!({
        // Chromium wants exactly these two values in an isolated app.
        "id": "/",
        "scope": "/",
        "name": game.name,
        "short_name": game.name,
        // A version of the web app has at most four numbers. This one is the only one that always grows.
        "version": game.version.to_string(),
        "start_url": format!("/{}", crate::bundle::escape(&game.start.page)),
        "display": if game.window.mode == WindowMode::Fullscreen { "fullscreen" } else { "standalone" },
        "background_color": "#000000",
        "permissions_policy": policy,
        "icons": [{
            "src": format!("/{OURS}icon.png"),
            "sizes": format!("{size}x{size}"),
            "type": "image/png",
            "purpose": "any",
        }],
    });
    if let Some(url) = &game.update {
        manifest["update_manifest_url"] = json!(url);
    }
    // Browser patch 0044 gives such a game what any web page gets. It stands here, in the signed package,
    // because a command line could be changed. Without the entry a game has the game tier.
    if game.graphics == Graphics::Standard {
        manifest["ignis_graphics"] = json!("standard");
    }
    out.push(resource(MANIFEST, Body::Bytes(json(manifest))));
    out.push(own("icon.png", icon));

    let names = start_files(game, web)?;
    Ok(start_first(out, &names))
}

/// What a game reads first, in this order: the manifest and the icon (read when it is installed), the first
/// page, what that page loads (scripts, style sheets, module preloads), then the start files of
/// `ignis.game.json`. The package keeps these files together at its front, so the runtime checks few groups before the first picture.
fn start_files(game: &Game, web: &WebBuild) -> Result<Vec<String>> {
    let read = |name: &str| -> Result<Vec<u8>> {
        match web.files.iter().find(|f| f.name == name) {
            Some(f) => std::fs::read(&f.path).map_err(|e| Error::Web(format!("{name}: {e}"))),
            None => Ok(vec![]),
        }
    };
    let mut names = vec![MANIFEST.to_string(), format!("{OURS}icon.png"), game.start.page.clone()];
    names.extend(page_links(&game.start.page, &read(&game.start.page)?));
    names.extend(game.start.files.iter().cloned());
    Ok(names)
}

/// The start files first, in their order; then all others sorted by name, so that the order stays the same
/// from one version to the next. Returns how many lead.
fn start_first(mut all: Vec<Resource>, start: &[String]) -> (Vec<Resource>, usize) {
    let mut front = vec![];
    for name in start {
        if let Some(i) = all.iter().position(|r| &r.name == name) {
            front.push(all.remove(i));
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    let n = front.len();
    front.extend(all);
    (front, n)
}

/// The files that an HTML page loads at once, as names in the package. Simple on purpose: `<script src>`
/// and `<link href>` with rel stylesheet, modulepreload or preload, relative or from the root; anything
/// else (other servers, data:, names that are not in the package) does not matter for the order.
pub fn page_links(page: &str, html: &[u8]) -> Vec<String> {
    use regex::bytes::Regex;
    let tag = Regex::new(r"(?is)<(script|link)\b([^>]*)>").expect("valid");
    let attr =
        Regex::new(r#"(?is)\b(src|href|rel)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>"']+))"#).expect("valid");
    let mut out = vec![];
    for t in tag.captures_iter(html) {
        let is_script = t[1].eq_ignore_ascii_case(b"script");
        let (mut src, mut rel) = (None, String::new());
        for a in attr.captures_iter(&t[2]) {
            let value = a.get(2).or(a.get(3)).or(a.get(4)).map_or(&b""[..], |m| m.as_bytes());
            let value = String::from_utf8_lossy(value).trim().to_string();
            match a[1].to_ascii_lowercase().as_slice() {
                b"rel" => rel = value.to_ascii_lowercase(),
                b"src" if is_script => src = Some(value),
                b"href" if !is_script => src = Some(value),
                _ => {}
            }
        }
        let loads = is_script
            || rel.split_whitespace().any(|r| ["stylesheet", "modulepreload", "preload"].contains(&r));
        if let (true, Some(src)) = (loads, src) {
            out.extend(resolve(page, &src));
        }
    }
    out
}

/// `src` as seen from `page`, as a name in the package.
fn resolve(page: &str, src: &str) -> Option<String> {
    let src = src.split(['?', '#']).next().unwrap_or("");
    let has_scheme = src.split('/').next().is_some_and(|first| first.contains(':'));
    if src.is_empty() || src.starts_with("//") || has_scheme {
        return None;
    }
    let mut parts: Vec<&str> = match src.strip_prefix('/') {
        Some(_) => vec![],
        None => page.split('/').collect::<Vec<_>>().split_last().map_or(vec![], |(_, dir)| dir.to_vec()),
    };
    for p in src.trim_start_matches('/').split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    Some(unescape(&joined))
}

pub(crate) fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (b[i], b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, _, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Narrows the policy that Chromium gives every isolated app: that one allows any https server. The
/// headers for cross-origin isolation are not here, because Chromium 159 sets them itself.
pub(crate) fn policy(servers: &[String]) -> String {
    let all: String = servers.iter().map(|s| format!(" {s}")).collect();
    let https: String = servers.iter().filter(|s| s.starts_with("https:")).map(|s| format!(" {s}")).collect();
    let mut p = format!("connect-src 'self' blob: data:{all}");
    for kind in ["img-src", "media-src", "frame-src"] {
        p += &format!("; {kind} 'self' blob: data:{https}");
    }
    p
}

pub(crate) fn content_type(name: &str) -> &'static str {
    let end = name.rsplit('/').next().and_then(|n| n.rsplit_once('.')).map(|(_, e)| e.to_ascii_lowercase());
    match end.as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("wasm") => "application/wasm",
        Some("xml") => "application/xml",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("mp3") => "audio/mpeg",
        Some("ogg" | "oga" | "opus") => "audio/ogg",
        Some("wav") => "audio/wav",
        Some("flac") => "audio/flac",
        Some("m4a") => "audio/mp4",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "application/octet-stream",
    }
}
