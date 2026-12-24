//! Stands in for the browser. It does what the file `script` beside it says, and prints every line of the launcher
//! with the milliseconds since the start.

use ignis_launcher::shop::link::Link;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

fn link() -> Link {
    #[cfg(unix)]
    {
        use std::os::fd::{FromRawFd, OwnedFd};
        // SAFETY: standard input is ours, and nothing else here uses it.
        unsafe { OwnedFd::from_raw_fd(0) }.into()
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
        // SAFETY: as above.
        unsafe { OwnedHandle::from_raw_handle(std::io::stdin().as_raw_handle()) }.into()
    }
}

fn main() {
    let t0 = Instant::now();
    let script = std::fs::read_to_string("script").unwrap();
    println!("args {:?}", std::env::args().skip(1).collect::<Vec<_>>());
    let (link, (to, from)) = (link(), channel());
    let reader = link.clone();
    std::thread::spawn(move || {
        let (mut line, mut b) = (vec![], [0]);
        while let Ok(1) = reader.read(&mut b) {
            if b[0] == b'\n' {
                let text = String::from_utf8(std::mem::take(&mut line)).unwrap();
                println!("{} {text}", t0.elapsed().as_millis());
                let _ = to.send(text);
            } else {
                line.push(b[0]);
            }
        }
        println!("{} closed", t0.elapsed().as_millis());
        let _ = to.send("closed".into());
    });
    for step in script.lines() {
        let (what, rest) = step.split_once(' ').unwrap_or((step, ""));
        match what {
            "say" => drop(link.write_all(format!("{rest}\n").as_bytes())),
            "junk" => drop(link.write_all(&vec![b'x'; rest.parse().unwrap()])),
            // As the real one: a second browser for the same saves wakes up the first one and ends.
            "only" => {
                if std::fs::File::create_new("../running").is_err() {
                    std::thread::sleep(Duration::from_millis(800));
                    std::process::exit(0);
                }
            }
            "until" => loop {
                match from.recv_timeout(Duration::from_secs(14)) {
                    Ok(line) if line.starts_with(rest) => break,
                    Ok(line) if line == "closed" => break,
                    Ok(_) => {}
                    Err(_) => {
                        println!("{} nothing", t0.elapsed().as_millis());
                        break;
                    }
                }
            },
            "sleep" => std::thread::sleep(Duration::from_millis(rest.parse().unwrap())),
            // As the system would end it: nothing is closed in good order.
            "die" => ignis_launcher::system::end(9),
            "end" => {
                println!("{} end", t0.elapsed().as_millis());
                std::process::exit(rest.parse().unwrap());
            }
            other => panic!("{other}?"),
        }
    }
}
