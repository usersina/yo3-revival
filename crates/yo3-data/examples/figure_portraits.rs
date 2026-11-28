//! Renders the portrait (512x512) and five duel faces (128x128) of figures: `cargo run -p yo3-data --example
//! figure_portraits -- OUT.png [--donor 5] SPEC... | --npcs FILE [--only NAME,NAME]` writes one sheet, a row per figure (the
//! portrait at 256 px, then the faces). Needs the game's files (YO3_GAME_DIR). A tool for looking, not shipped.
use yo3_data::{Ypk, default_game_dir, figure};

/// A figure to draw: its name, spec and donor body.
type Spec = (String, String, u32);

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("OUT.png");
    let (mut donor, mut specs, mut only): (u32, Vec<Spec>, Option<Vec<String>>) = (5, vec![], None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--donor" => donor = args.next().unwrap().parse().unwrap(),
            "--only" => only = Some(args.next().unwrap().split(',').map(str::to_string).collect()),
            "--npcs" => {
                let v: serde_json::Value = serde_json::from_slice(&std::fs::read(args.next().unwrap()).unwrap()).unwrap();
                for n in v["npcs"].as_array().unwrap() {
                    specs.push((n["name"].as_str().unwrap().to_string(), n["figure"].as_str().unwrap().to_string(), n["body"].as_u64().unwrap() as u32));
                }
            }
            s => specs.push((s.to_string(), s.to_string(), donor)),
        }
    }
    if let Some(only) = only { specs.retain(|(n, _, _)| only.iter().any(|o| n.contains(o.as_str()))) }
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let read = |name: &str| ypks.iter().find_map(|y| y.read(name).ok().flatten());
    let (cell, face) = (256usize, 128usize);
    let (w, h) = (cell + 5 * face, cell);
    let mut sheet = vec![0u8; w * h * specs.len() * 4];
    let decode = |png: &[u8]| -> (usize, usize, Vec<u8>) {
        let mut r = png::Decoder::new(png).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut buf).unwrap();
        (i.width as usize, i.height as usize, buf[..i.buffer_size()].to_vec())
    };
    for (row, (name, spec, body)) in specs.iter().enumerate() {
        let d = read(&format!("data/model/np{body:03}.mdl")).expect("donor");
        let f = figure::parse_figure(spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (portrait, faces) = figure::portraits(&d, &read, &f).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!("{row}\t{name}\t{spec}");
        let mut put = |png: &[u8], x0: usize, size: usize| {
            let (pw, ph, px) = decode(png);
            for y in 0..size {
                for x in 0..size {
                    // The portrait on a checkerboard-free mid grey where transparent; box-averaged down to `size`.
                    let (sx, sy, n) = (x * pw / size, y * ph / size, pw / size);
                    let mut acc = [0f32; 4];
                    for dy in 0..n { for dx in 0..n {
                        let p = &px[((sy + dy) * pw + sx + dx) * 4..][..4];
                        let a = p[3] as f32 / 255.0;
                        for c in 0..3 { acc[c] += p[c] as f32 * a }
                        acc[3] += a;
                    } }
                    let t = (n * n) as f32;
                    let a = acc[3] / t;
                    let bg = 90.0;
                    for c in 0..3 { sheet[((row * h + y) * w + x0 + x) * 4 + c] = ((acc[c] / t) + bg * (1.0 - a)) as u8 }
                    sheet[((row * h + y) * w + x0 + x) * 4 + 3] = 255;
                }
            }
        };
        put(&portrait, 0, cell);
        for (k, p) in faces.iter().enumerate() { put(p, cell + k * face, face) }
    }
    std::fs::write(out, yo3_data::render::png(w, h * specs.len(), &sheet)).unwrap();
}
