//! One square PNG in, the icon files of both systems out. Both formats may carry a PNG as it is.

use crate::{Error, Result};

pub struct Icons {
    pub png: Vec<u8>,
    pub ico: Vec<u8>,
    pub icns: Vec<u8>,
}

pub fn convert(data: &[u8]) -> Result<Icons> {
    let bad = |why: String| Error::Icon(why);
    let limits = png::Limits { bytes: 32 << 20 };
    let mut d = png::Decoder::new_with_limits(std::io::Cursor::new(data), limits);
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().map_err(|e| bad(format!("{e}: give a PNG of 256, 512 or 1024 pixels square")))?;
    let (w, h) = (r.info().width, r.info().height);
    let kind: &[u8; 4] = match (w, h) {
        (256, 256) => b"ic08",
        (512, 512) => b"ic09",
        (1024, 1024) => b"ic10",
        _ => return Err(bad(format!("{w} x {h}; it must be 256, 512 or 1024 pixels square"))),
    };
    let size = r.output_buffer_size().ok_or_else(|| bad("too large".into()))?;
    let mut buf = vec![0; size];
    let info = r.next_frame(&mut buf).map_err(|e| bad(e.to_string()))?;
    if info.color_type != png::ColorType::Rgba {
        return Err(bad("must be a colour PNG".into()));
    }
    let full = encode(&buf, w)?;
    let small = encode(&shrink(&buf, w as usize, 256), 256)?;

    let mut icns = b"icns".to_vec();
    icns.extend((full.len() as u32 + 16).to_be_bytes());
    icns.extend(kind);
    icns.extend((full.len() as u32 + 8).to_be_bytes());
    icns.extend(&full);

    // Header, then one entry: size 0 means 256; 1 plane, 32 bits, length and position of the PNG.
    let mut ico = vec![0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 32, 0];
    ico.extend((small.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(&small);
    Ok(Icons { png: full, ico, icns })
}

/// Written again instead of copied, so that text and other extras in the studio's file stay out.
fn encode(rgba: &[u8], size: u32) -> Result<Vec<u8>> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, size, size);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let done = e.write_header().and_then(|mut w| w.write_image_data(rgba));
    done.map_err(|e| Error::Icon(e.to_string()))?;
    Ok(out)
}

/// Average of each block, with colours weighted by how opaque they are.
fn shrink(rgba: &[u8], from: usize, to: usize) -> Vec<u8> {
    let step = from / to;
    let mut out = Vec::with_capacity(to * to * 4);
    for y in 0..to {
        for x in 0..to {
            let mut sum = [0u32; 4];
            for i in 0..step * step {
                let at = ((y * step + i / step) * from + x * step + i % step) * 4;
                let alpha = rgba[at + 3] as u32;
                (0..3).for_each(|c| sum[c] += rgba[at + c] as u32 * alpha);
                sum[3] += alpha;
            }
            (0..3).for_each(|c| out.push((sum[c] / sum[3].max(1)) as u8));
            out.push((sum[3] / (step * step) as u32) as u8);
        }
    }
    out
}
