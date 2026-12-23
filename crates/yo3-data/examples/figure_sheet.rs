//! Renders composed figures to a contact sheet: `cargo run -p yo3-data --example figure_sheet -- OUT.png [--set 46]
//! [--head] [--cols N] [--donor 5] SPEC...` where a SPEC is `avatar:...`, `mannequin` or `donor` (the donor body as the game has it, with `--donor N`), or `--npcs FILE` for every
//! character of `engine/added-cards.json`. Needs the game's files (YO3_GAME_DIR). A tool for looking, not shipped.
use yo3_data::{Ypk, default_game_dir, doll, figure, mdl::Model, render};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.remove(0);
    let (mut set, mut head, mut cols, mut donor, mut specs) = (Some(46usize), false, 6usize, 5u32, vec![]);
    let mut window: Option<(f32, f32, f32)> = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--set" => { let v = it.next().unwrap(); set = if v == "tpose" { None } else { Some(v.parse().unwrap()) } }
            "--head" => head = true,
            // `--window X,Y,H`: the picture's centre and the height of world units it shows, cells 256 px square.
            "--window" => { let v: Vec<f32> = it.next().unwrap().split(',').map(|v| v.parse().unwrap()).collect(); window = Some((v[0], v[1], v[2])) }
            "--cols" => cols = it.next().unwrap().parse().unwrap(),
            "--donor" => donor = it.next().unwrap().parse().unwrap(),
            "--npcs" => {
                let v: serde_json::Value = serde_json::from_slice(&std::fs::read(it.next().unwrap()).unwrap()).unwrap();
                for n in v["npcs"].as_array().unwrap() {
                    specs.push((n["name"].as_str().unwrap().to_string(), n["figure"].as_str().unwrap().to_string(), n["body"].as_u64().unwrap() as u32));
                }
            }
            s => specs.push((s.to_string(), s.to_string(), donor)),
        }
    }
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let read = |name: &str| ypks.iter().find_map(|y| y.read(name).ok().flatten());
    let (cw, ch) = if window.is_some() { (256, 256) } else if head { if std::env::var_os("YO3_SHEET_BIG").is_some() { (360, 360) } else { (200, 200) } } else { (180, 360) };
    let rows = specs.len().div_ceil(cols);
    let (sw, sh) = (cols * cw, rows * ch);
    let mut sheet = vec![0u8; sw * sh * 4];
    for (i, (name, spec, body)) in specs.iter().enumerate() {
        let d = read(&format!("data/model/np{body:03}.mdl")).expect("donor");
        let (built, textures) = if spec == "donor" {
            (d.clone(), vec![])
        } else if spec == "mannequin" {
            (doll::mannequin(&d).unwrap(), vec![("mannequin.png".to_string(), doll::shading_png())])
        } else {
            figure::compose(&d, &read, &figure::parse_figure(spec).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let model = Model::parse(&built).unwrap();
        let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone()).or_else(|| read(&format!("data/model/{f}")));
        let view = if let Some((x, y, h)) = window {
            render::View { outline: 0.0, set, centre: [x, y], height: h, turn: 0.0, width_px: cw, height_px: ch }
        } else if head {
            render::View { outline: 0.0, set, centre: [0.0, if std::env::var_os("YO3_SHEET_BIG").is_some() { 160.0 } else { 152.0 }], height: if std::env::var_os("YO3_SHEET_BIG").is_some() { 34.0 } else { 56.0 }, turn: 0.0, width_px: cw, height_px: ch }
        } else {
            render::View { outline: 0.0, set, centre: [0.0, 88.0], height: 190.0, turn: 0.0, width_px: cw, height_px: ch }
        };
        let img = render::front(&model, &tex, &view, |_, y| { let g = (50.0 + 40.0 * y) as u8; [g, g, g + 20, 255] });
        for y in 0..ch { sheet[((i / cols * ch + y) * sw + (i % cols) * cw) * 4..][..cw * 4].copy_from_slice(&img[y * cw * 4..][..cw * 4]) }
        println!("{i}\t{name}\t{spec}");
    }
    std::fs::write(out, render::png(sw, sh, &sheet)).unwrap();
}
