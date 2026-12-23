use super::*;

/// The header and footer are put together here, so that this file holds no key that a repository scanner
/// would report.
fn head(kind: &str) -> String {
    format!("-----{} {kind}-----", "BEGIN")
}
fn foot(kind: &str) -> String {
    format!("-----{} {kind}-----", "END")
}

/// Letters like those of a key; no key.
const LINE: &str = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC7VJTUt9Us8cKj";

fn refused(name: &str, data: &[u8]) -> Vec<&'static str> {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(name), data).unwrap();
    let files = crate::web::read(dir.path()).unwrap().files;
    scan(&files, &[], &[]).unwrap().refused.iter().map(|f| f.rule).collect()
}

fn pem(kind: &str, headers: &str, lines: &[&str]) -> String {
    format!("{}\n{headers}{}\n{}\n", head(kind), lines.join("\n"), foot(kind))
}

/// A module with one data segment, as a compiler lays out a program's texts.
fn wasm(data: &[u8]) -> Vec<u8> {
    let number = |mut n: usize| {
        let mut out = vec![];
        loop {
            let low = (n & 0x7f) as u8;
            n >>= 7;
            out.push(if n > 0 { low | 0x80 } else { low });
            if n == 0 {
                return out;
            }
        }
    };
    let mut segment = vec![1, 0, 0x41, 0, 0x0b];
    segment.extend(number(data.len()));
    segment.extend_from_slice(data);
    let mut module = b"\0asm\x01\0\0\0\x05\x03\x01\0\x01\x0b".to_vec();
    module.extend(number(segment.len()));
    module.extend(segment);
    module
}

#[test]
fn a_private_key_is_refused_however_it_is_written() {
    let k = "PRIVATE KEY";
    let lines = [LINE, LINE, "q8Qh1mSZc3x2bJ4="];
    let escaped =
        |sep: &str| format!("{{\"key\":\"{}{sep}{}{sep}{}{sep}\"}}", head(k), lines.join(sep), foot(k));
    let cases: Vec<(&str, String)> = vec![
        ("rsa", pem("RSA PRIVATE KEY", "", &lines)),
        ("ec", pem("EC PRIVATE KEY", "", &lines)),
        ("pkcs8", pem(k, "", &lines)),
        ("encrypted pkcs8", pem("ENCRYPTED PRIVATE KEY", "", &lines)),
        (
            "encrypted rsa",
            pem("RSA PRIVATE KEY", "Proc-Type: 4,ENCRYPTED\nDEK-Info: AES-256-CBC,9F1C0D\n\n", &lines),
        ),
        (
            "openssh",
            pem(
                "OPENSSH PRIVATE KEY",
                "",
                &["b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAMwAAAAtz", LINE],
            ),
        ),
        (
            "pgp",
            format!(
                "{}\nVersion: GnuPG v2\n\n{LINE}\n{LINE}\n=ab12\n{}\n",
                head("PGP PRIVATE KEY BLOCK"),
                foot("PGP PRIVATE KEY BLOCK")
            ),
        ),
        (
            "ed25519, one line of data",
            pem(k, "", &["MC4CAQAwBQYDK2VwBCIEINTuctv5E1hK1bbY8fdp+K06/nwoy/HU++CXqI9EdVhC"]),
        ),
        ("windows line ends", pem(k, "", &lines).replace('\n', "\r\n")),
        ("in a json string", escaped("\\n")),
        ("in a json string, \\r\\n", escaped("\\r\\n")),
        ("in a string inside a string", escaped("\\\\n")),
        ("on one line", format!("k='{}{LINE}{LINE}{}'", head(k), foot(k))),
        (
            "joined with +",
            format!(
                "const k = \"{}\\n\" +\n  \"{LINE}\\n\" +\n  \"{LINE}\\n\" +\n  \"{}\";\n",
                head(k),
                foot(k)
            ),
        ),
        (
            "short pieces joined",
            format!(
                "k=\"{}\\n\"+\"{}\"+\n\"{}\"+\"{}\"+\"\\n{}\"",
                head(k),
                &LINE[..20],
                &LINE[20..40],
                &LINE[40..],
                foot(k)
            ),
        ),
        (
            "template string",
            format!("const k = `\n    {}\n    {LINE}\n    {LINE}\n    {}`;", head(k), foot(k)),
        ),
        (
            "a list of lines",
            format!("k=[\"{}\",\"{LINE}\",\"{LINE}\",\"{}\"].join(\"\\n\")", head(k), foot(k)),
        ),
        ("footer cut off", format!("{}\n{LINE}\n{LINE}\n", head(k))),
    ];
    for (what, text) in &cases {
        assert_eq!(refused("a.js", text.as_bytes()), ["private key"], "{what}:\n{text}");
    }
    let mut data = b"error\0".to_vec();
    data.extend(pem("RSA PRIVATE KEY", "", &lines).bytes());
    data.push(0);
    assert_eq!(refused("a.wasm", &wasm(&data)), ["private key"], "in the data of a wasm module");
}

#[test]
fn the_words_of_a_header_are_no_key() {
    let k = "PRIVATE KEY";
    let rsa = "RSA PRIVATE KEY";
    let cases: Vec<(&str, String)> = vec![
        ("the header alone", head(k)),
        // Godot's engine: its TLS library holds these texts one after the other.
        ("strings of a program", format!("{}\n\0{}\n\0{}\n\0{}\n\0", head(rsa), foot(rsa), head(k), foot(k))),
        ("an empty block", format!("{}\n{}\n", head(k), foot(k))),
        ("a placeholder", format!("{}\nyour key goes here\n{}", head(k), foot(k))),
        ("a shortened example", format!("{}\nMIIEvg...\n{}", head(k), foot(k))),
        ("filled in when it runs", format!("`{}\n${{process.env.KEY}}\n{}`", head(k), foot(k))),
        (
            "put together in code",
            format!("\"{}\\n\" + wrapInLinesOf64(base64) + \"\\n{}\"", head(k), foot(k)),
        ),
        // A table of strings with no byte between them (Unity's global-metadata.dat).
        (
            "the next string of a table",
            format!(
                "{}ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/{}",
                head(rsa),
                head(k)
            ),
        ),
        (
            "reading code",
            format!(
                "if (pem.startsWith(\"{}\")) decodeEncryptedKeyWithPassword(pem);",
                head("ENCRYPTED PRIVATE KEY")
            ),
        ),
    ];
    for (what, text) in &cases {
        assert_eq!(refused("a.js", text.as_bytes()), Vec::<&str>::new(), "{what}:\n{text}");
    }
    let godot = format!("{}\n\0{}\n\0mbedtls_pk_parse_key\0", head(rsa), foot(rsa));
    assert_eq!(refused("index.wasm", &wasm(godot.as_bytes())), Vec::<&str>::new());
}
