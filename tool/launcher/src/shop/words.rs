//! What launcher and browser say to each other: one line of plain ASCII per message, at most [`MAX_LINE`] bytes.
//!
//! ```text
//! launcher -> browser                         browser -> launcher
//!   shop steam|epic|none <language>|- <why>|-   ticket <id>
//!   ticket <id> ok <ticket>                     unlock <id> <achievement>
//!   ticket <id> none|offline|refused|busy       room <room>|-
//!   unlock <id> ok|none|offline|refused|busy
//!   join <room>
//!   overlay 1|0
//!   problem <why>|-
//! ```
//!
//! `shop` comes first, and once. `<why>` is a [`Problem`]. A line that is not in this list ends the connection.

/// With the end of the line.
pub const MAX_LINE: usize = 8 << 10;

/// The room code of a game. Another player chose it, so it is nothing but a plain word. `-` alone means no room.
pub fn is_room(s: &str) -> bool {
    s != "-" && (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Code {
    /// There is no shop in this build.
    None,
    Offline,
    Refused,
    Busy,
}

impl Code {
    fn word(self) -> &'static str {
        match self {
            Code::None => "none",
            Code::Offline => "offline",
            Code::Refused => "refused",
            Code::Busy => "busy",
        }
    }
}

/// Why there is no shop now, though the build is made for one. The game may tell its player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Problem {
    /// The folder of the shop is not as the studio signed it.
    Files,
    /// The shop's library cannot be used here. The browser says the same when the library crashed.
    Library,
    /// The shop's program does not run, or it did not start the game.
    NotRunning,
    NoAnswer,
}

/// The word for the browser.
fn why(problem: Option<Problem>) -> &'static str {
    match problem {
        None => "-",
        Some(Problem::Files) => "files",
        Some(Problem::Library) => "library",
        Some(Problem::NotRunning) => "not-running",
        Some(Problem::NoAnswer) => "no-answer",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    Ticket(u32),
    Unlock(u32, String),
    Room(Option<String>),
}

impl Ask {
    pub fn parse(line: &[u8]) -> Option<Self> {
        let line = std::str::from_utf8(line).ok()?;
        let words: Vec<&str> = line.split(' ').collect();
        let id = |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok()).flatten();
        Some(match words[..] {
            ["ticket", n] => Ask::Ticket(id(n)?),
            ["unlock", n, name] => Ask::Unlock(id(n)?, name.to_string()),
            ["room", "-"] => Ask::Room(None),
            ["room", room] if is_room(room) => Ask::Room(Some(room.into())),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Say {
    Shop(&'static str, Option<&'static str>, Option<Problem>),
    Problem(Option<Problem>),
    Ticket(u32, Result<String, Code>),
    Unlock(u32, Result<(), Code>),
    Join(String),
    Overlay(bool),
}

impl Say {
    /// The line, with its end. Whatever a library gave us has to fit into one line; if not, it is not a ticket.
    pub fn line(&self) -> String {
        match self {
            Say::Shop(name, language, p) => format!("shop {name} {} {}\n", language.unwrap_or("-"), why(*p)),
            Say::Problem(p) => format!("problem {}\n", why(*p)),
            Say::Ticket(id, Ok(t)) => {
                let line = format!("ticket {id} ok {t}\n");
                let plain = !t.is_empty() && t.bytes().all(|b| b.is_ascii_graphic());
                if plain && line.len() <= MAX_LINE { line } else { Say::Ticket(*id, Err(Code::Offline)).line() }
            }
            Say::Ticket(id, Err(c)) => format!("ticket {id} {}\n", c.word()),
            Say::Unlock(id, Ok(())) => format!("unlock {id} ok\n"),
            Say::Unlock(id, Err(c)) => format!("unlock {id} {}\n", c.word()),
            Say::Join(room) => format!("join {room}\n"),
            Say::Overlay(open) => format!("overlay {}\n", *open as u8),
        }
    }
}
