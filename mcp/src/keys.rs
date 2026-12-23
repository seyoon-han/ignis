//! Names of keys, as in KeyboardEvent.code ("KeyW") or .key ("w", "Enter"), with "Control+Shift+A" for held modifiers.

use serde_json::{Value, json};

pub struct Key {
    pub code: String,
    key: String,
    vk: u32,
    text: String,
    location: u32,
}

pub const ALT: u32 = 1;
pub const CONTROL: u32 = 2;
pub const META: u32 = 4;
pub const SHIFT: u32 = 8;

impl Key {
    pub fn modifier(&self) -> u32 {
        match self.key.as_str() {
            "Alt" => ALT,
            "Control" => CONTROL,
            "Meta" => META,
            "Shift" => SHIFT,
            _ => 0,
        }
    }
    pub fn event(&self, down: bool, modifiers: u32) -> Value {
        let text = if modifiers & (ALT | CONTROL | META) != 0 { "" } else { &self.text };
        let kind = if !down {
            "keyUp"
        } else if text.is_empty() {
            "rawKeyDown"
        } else {
            "keyDown"
        };
        let mut v = json!({"type": kind, "code": self.code, "key": self.key, "windowsVirtualKeyCode": self.vk, "modifiers": modifiers, "location": self.location});
        if down && !text.is_empty() {
            v["text"] = text.into();
        }
        v
    }
}

const NAMED: [(&str, u32, &str); 24] = [
    ("Enter", 13, "\r"),
    ("Tab", 9, ""),
    ("Backspace", 8, ""),
    ("Delete", 46, ""),
    ("Escape", 27, ""),
    ("Insert", 45, ""),
    ("Home", 36, ""),
    ("End", 35, ""),
    ("PageUp", 33, ""),
    ("PageDown", 34, ""),
    ("ArrowLeft", 37, ""),
    ("ArrowUp", 38, ""),
    ("ArrowRight", 39, ""),
    ("ArrowDown", 40, ""),
    ("CapsLock", 20, ""),
    ("F1", 112, ""),
    ("F2", 113, ""),
    ("F3", 114, ""),
    ("F4", 115, ""),
    ("F5", 116, ""),
    ("F9", 120, ""),
    ("F10", 121, ""),
    ("F11", 122, ""),
    ("F12", 123, ""),
];

const SIGNS: [(&str, char, char, u32); 11] = [
    ("Minus", '-', '_', 189),
    ("Equal", '=', '+', 187),
    ("BracketLeft", '[', '{', 219),
    ("BracketRight", ']', '}', 221),
    ("Backslash", '\\', '|', 220),
    ("Semicolon", ';', ':', 186),
    ("Quote", '\'', '"', 222),
    ("Comma", ',', '<', 188),
    ("Period", '.', '>', 190),
    ("Slash", '/', '?', 191),
    ("Backquote", '`', '~', 192),
];

fn plain(code: &str, key: &str, vk: u32, text: &str, location: u32) -> Key {
    Key { code: code.into(), key: key.into(), vk, text: text.into(), location }
}

pub fn parse(name: &str, shift: bool) -> Result<Key, String> {
    let one = |c: char| c.to_string();
    if name == "Space" || name == " " {
        return Ok(plain("Space", " ", 32, " ", 0));
    }
    for (base, vk) in [("Shift", 16), ("Control", 17), ("Alt", 18), ("Meta", 91)] {
        if name == base || name == format!("{base}Left") {
            return Ok(plain(&format!("{base}Left"), base, vk, "", 1));
        }
        if name == format!("{base}Right") {
            return Ok(plain(name, base, vk, "", 2));
        }
    }
    if let Some((n, vk, text)) = NAMED.iter().find(|x| x.0 == name) {
        return Ok(plain(n, n, *vk, text, 0));
    }
    let letter = name.strip_prefix("Key").filter(|x| x.len() == 1).or(if name.len() == 1 { Some(name) } else { None }).and_then(|x| x.chars().next()).filter(char::is_ascii_alphabetic);
    if let Some(c) = letter {
        let up = shift || (name.len() == 1 && c.is_ascii_uppercase());
        let k = one(if up { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() });
        return Ok(plain(&format!("Key{}", c.to_ascii_uppercase()), &k, c.to_ascii_uppercase() as u32, &k, 0));
    }
    let digit = name.strip_prefix("Digit").unwrap_or(name);
    if let Some(c) = digit.chars().next().filter(|c| digit.len() == 1 && c.is_ascii_digit()) {
        let k = if shift { one(")!@#$%^&*(".as_bytes()[(c as u8 - b'0') as usize] as char) } else { one(c) };
        return Ok(plain(&format!("Digit{c}"), &k, c as u32, &k, 0));
    }
    if let Some(&(code, low, high, vk)) = SIGNS.iter().find(|x| x.0 == name || name == x.1.to_string() || name == x.2.to_string()) {
        let k = one(if shift || name == high.to_string() { high } else { low });
        return Ok(plain(code, &k, vk, &k, 0));
    }
    Err(format!("unknown key {name:?}: use names such as KeyW, ArrowUp, Space, Enter, ShiftLeft, Digit1, or Control+A"))
}

/// "Control+Shift+A" -> modifiers and the key itself.
pub fn chord(text: &str) -> Result<Vec<Key>, String> {
    let parts: Vec<&str> = if text == "+" {
        vec!["+"]
    } else if let Some(x) = text.strip_suffix("++") {
        x.split('+').chain(["+"]).collect()
    } else {
        text.split('+').collect()
    };
    let shift = parts.len() > 1 && parts.iter().any(|p| p.starts_with("Shift"));
    parts.into_iter().map(|p| parse(p, shift)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys() {
        let k = parse("KeyW", false).unwrap();
        assert_eq!(k.event(true, 0), json!({"type": "keyDown", "code": "KeyW", "key": "w", "windowsVirtualKeyCode": 87, "modifiers": 0, "location": 0, "text": "w"}));
        assert_eq!(k.event(true, CONTROL)["type"], "rawKeyDown");
        let c = chord("Control+Shift+A").unwrap();
        assert_eq!((c.len(), c[2].key.as_str(), c[0].modifier()), (3, "A", CONTROL));
        assert_eq!(chord("Control++").unwrap()[1].code, "Equal");
        assert_eq!(parse("!", false).is_err(), true);
        assert!(parse("Nope", false).is_err());
    }
}
