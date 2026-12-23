//! `cargo run --release --example time-runtime <runtime folder>`: how long the check of a runtime takes at a start.
use ignis_record::files::FileList;
use std::{env, path::Path, time::Instant};

fn main() {
    let folder = env::args().nth(1).expect("a folder");
    let list = FileList::scan(Path::new(&folder)).expect("a runtime folder");
    let mut ms: Vec<f64> = (0..15)
        .map(|_| {
            let t = Instant::now();
            list.verify(Path::new(&folder)).expect("unchanged");
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    ms.sort_by(f64::total_cmp);
    println!(
        "{} files, {} MB: {:.0} ms (fastest {:.0})",
        list.files.len(),
        list.total_size() >> 20,
        ms[7],
        ms[0]
    );
}
