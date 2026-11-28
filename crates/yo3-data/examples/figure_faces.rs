//! The five duel faces of figures large, one row each: `cargo run -p yo3-data --example figure_faces -- OUT.png [--px 256]
//! [--donor 3] SPEC...`. Needs the game's files (YO3_GAME_DIR). A tool for looking, not shipped.
use yo3_data::{Ypk, default_game_dir, figure, render};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("OUT.png");
    let (mut px, mut donor, mut specs) = (256usize, 3u32, vec![]);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--px" => px = args.next().unwrap().parse().unwrap(),
            "--donor" => donor = args.next().unwrap().parse().unwrap(),
            s => specs.push((s.to_string(), donor)),
        }
    }
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let read = |name: &str| ypks.iter().find_map(|y| y.read(name).ok().flatten());
    let (w, h) = (5 * px, specs.len() * px);
    let mut sheet = vec![0u8; w * h * 4];
    for (row, (spec, body)) in specs.iter().enumerate() {
        let d = read(&format!("data/model/np{body:03}.mdl")).expect("donor");
        let fig = figure::parse_figure(spec).unwrap();
        for k in 0..5 {
            let png = figure::face_picture(&d, &read, &fig, k, px).unwrap();
            let mut r = png::Decoder::new(&png[..]).read_info().unwrap();
            let mut buf = vec![0; r.output_buffer_size()];
            let i = r.next_frame(&mut buf).unwrap();
            assert_eq!(i.width as usize, px);
            for y in 0..px { sheet[((row * px + y) * w + k * px) * 4..][..px * 4].copy_from_slice(&buf[y * px * 4..][..px * 4]) }
        }
    }
    std::fs::write(out, render::png(w, h, &sheet)).unwrap();
}
