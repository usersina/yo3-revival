//! The pictures `tools/models/preview.py` puts on a designer's sheet: one composed figure seen the way the game shows it.
//!
//! ```text
//! cargo run -p yo3-data --example part_preview -- OUT_DIR --spec avatar:... [--donor 5] [--parts-dir DIR]
//!     [--added engine/added-cards.json] [--views picker,turn,sets,body,portrait,anim] [--yaw 150] [--sets draw_00c,summon_00c,...]
//!     [--at 0.5] [--anim summon_00c,attack_00d] [--anim-frames 12] [--tpose] [--size 320x240]
//!     [--views match --shots 46:0,3:54 --bg 56,56,69]
//! ```
//!
//! It writes PNGs into OUT_DIR and prints one `FILE<TAB>LABEL` line per picture: `picker.png` (animation set 46 through its own
//! camera, the scaled one for a tall figure, at 4:3), `turn_front|left|back.png` (orthographic, full height), `set_NAME.png`
//! (a cut-in set at a fraction of its length through its own camera, props drawn), `portrait.png` and `face0-4.png` (what
//! the launcher renders for the picker's info panel and the duel's faces), `anim_NAME_NN.png` (frames of a set), `match_N.png`
//! (`--shots SET:FRAME,...`, by set number and frame exactly, at `--size` on the flat `--bg`: what `tools/models/match.py`
//! compares with Blender's game view). `--spec` is
//! a figure as an NPC's file writes it (`set=NAME` entries need `--added`); `--parts-dir DIR` holds converted own parts
//! (`own:NAME` is read from `DIR/NAME.mdl` and its textures when `assets/parts` lacks it, so a part not yet shipped is
//! shown). Needs the game's files (YO3_GAME_DIR). A tool for looking, not shipped.
use std::collections::HashMap;
use std::path::PathBuf;
use yo3_data::added::{self, Added};
use yo3_data::mdl::{Model, Top};
use yo3_data::{Ypk, default_game_dir, figure, render};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("OUT_DIR"));
    let (mut spec, mut donor, mut parts_dir, mut added_file) = (String::new(), 5u32, None::<PathBuf>, None::<PathBuf>);
    let mut views = "picker,turn,sets,portrait".to_string();
    let mut sets = "draw_00c,summon_00c,attack_00d,damage_00b".to_string();
    let mut yaw_degrees = 150.0f32;
    let (mut at, mut anim, mut anim_frames, mut tpose, mut size) = (0.5f32, String::new(), 12usize, false, (320usize, 240usize));
    let (mut shots, mut bg) = (String::new(), [56u8, 56, 69]);
    while let Some(a) = args.next() {
        let mut next = || args.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "--spec" => spec = next(),
            "--donor" => donor = next().parse().unwrap(),
            "--parts-dir" => parts_dir = Some(next().into()),
            "--added" => added_file = Some(next().into()),
            "--views" => views = next(),
            "--sets" => sets = next(),
            "--at" => at = next().parse().unwrap(),
            "--anim" => anim = next(),
            "--anim-frames" => anim_frames = next().parse().unwrap(),
            "--tpose" => tpose = true,
            "--yaw" => yaw_degrees = next().parse().unwrap(),
            "--shots" => shots = next(),
            "--bg" => { let v: Vec<u8> = next().split(',').map(|c| c.parse().unwrap()).collect(); bg = [v[0], v[1], v[2]] }
            "--size" => { let v = next(); let (w, h) = v.split_once('x').expect("--size WxH"); size = (w.parse().unwrap(), h.parse().unwrap()) }
            other => panic!("unknown option {other}"),
        }
    }
    std::fs::create_dir_all(&out).unwrap();
    let dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let game = |name: &str| ypks.iter().find_map(|y| y.read(name).ok().flatten());

    // Files made rather than read: the character sets' items (as the launcher makes them) and the converted own parts. A name
    // `own:NAME` the shipped table has wins inside `figure::compose`, so a part being worked on should have another name.
    let mut made: HashMap<String, Vec<u8>> = HashMap::new();
    if spec.contains("set=") {
        let file = added_file.clone().expect("a figure with set= needs --added engine/added-cards.json");
        let added: Added = serde_json::from_slice(&std::fs::read(file).unwrap()).expect("added-cards.json");
        spec = added::expand_sets(&spec, &added).unwrap_or_else(|e| panic!("{e}"));
        for (name, bytes) in added::avatar_files(&game, &added).unwrap_or_else(|e| panic!("{e}")) { made.insert(name, bytes); }
    }
    if let Some(dir) = &parts_dir {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            let Some(stem) = file.strip_suffix(".mdl") else { continue };
            made.insert(format!("data/avatar/own:{file}"), std::fs::read(entry.path()).unwrap());
            for tex in std::fs::read_dir(dir).unwrap().flatten() {
                let t = tex.file_name().to_string_lossy().to_string();
                let own = t.strip_suffix(".png").is_some_and(|s| s == stem || s.strip_prefix(stem).and_then(|r| r.strip_prefix('_')).is_some_and(|r| (!r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())) || (stem.ends_with("_face") && figure::EXPRESSIONS.contains(&r))));
                if own { made.insert(format!("data/avatar/own:{stem}/{t}"), std::fs::read(tex.path()).unwrap()); }
            }
        }
    }
    let read = |name: &str| made.get(name).cloned().or_else(|| game(name));

    let fig = figure::parse_figure(&spec).unwrap_or_else(|e| panic!("{spec}: {e}"));
    let d = read(&format!("data/model/np{donor:03}.mdl")).expect("the donor body (is the game installed? YO3_GAME_DIR)");
    let (built, textures) = figure::compose(&d, &read, &fig).unwrap_or_else(|e| panic!("{e}"));
    let model = Model::parse(&built).unwrap();
    let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone()).or_else(|| read(&format!("data/model/{f}")));
    let names: Vec<String> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(String::from_utf8_lossy(&a.name).to_string()) } else { None }).collect();
    let set_of = |name: &str| -> usize { name.parse().ok().or_else(|| names.iter().position(|n| n == name)).or_else(|| names.iter().position(|n| yo3_data::rigs::stem(n.as_bytes()).eq_ignore_ascii_case(yo3_data::rigs::stem(name.as_bytes())))).unwrap_or_else(|| panic!("no animation set {name:?}; the donor has {names:?}")) };
    let list = |v: &str| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let views = list(&views);
    let wants = |v: &str| views.iter().any(|x| x == v);
    let mut manifest: Vec<(String, String)> = vec![];
    let mut save = |file: &str, label: String, rgba: Vec<u8>, w: usize, h: usize| {
        std::fs::write(out.join(file), render::png(w, h, &rgba)).unwrap();
        manifest.push((file.to_string(), label));
    };
    let grey = |_: f32, y: f32| { let g = (58.0 + 36.0 * y) as u8; [g, g, g + 22, 255] };
    let dusk = |_: f32, y: f32| [(70.0 + 60.0 * y) as u8, (60.0 + 30.0 * y) as u8, (110.0 - 30.0 * y) as u8, 255];

    if wants("picker") {
        // The picker and the talk play set 46 through its own camera (the model's keys are already scaled for a tall figure),
        // with the hand and disk it shows there.
        let cam = render::set_camera(&model, 46, None).expect("the donor's set 46 has no camera keys");
        let s = render::Shot { set: Some(46), frame: None, lens: render::Lens::Perspective(cam), width_px: 400, height_px: 300, outline: 0.0, props: true, client: false };
        let img = render::shot(&model, &tex, &s, 2, grey);
        save("picker.png", format!("picker camera (set 46) fov {:.1} deg, 4:3", cam.fov.to_degrees()), img, 400, 300);
    }
    if wants("turn") {
        let s = fig.scale;
        let set = if tpose { None } else { Some(46) };
        for (file, label, yaw) in [("turn_front.png", "front", 0.0f32), ("turn_left.png", "left side", std::f32::consts::FRAC_PI_2), ("turn_back.png", "back", std::f32::consts::PI)] {
            let shot = render::Shot { set, frame: None, lens: render::Lens::Orthographic { centre: [0.0, 88.0 * s.max(1.0)], height: 190.0 * s.max(1.0), yaw }, width_px: 180, height_px: 360, outline: 0.0, props: true, client: false };
            save(file, label.to_string(), render::shot(&model, &tex, &shot, 2, grey), 180, 360);
        }
    }
    if wants("sets") {
        for name in list(&sets) {
            let set = set_of(&name);
            let frame = (render::set_frames(&model, set) as f32 * at).max(1.0);
            let Some(cam) = render::set_camera(&model, set, Some(frame)) else { continue };
            let s = render::Shot { set: Some(set), frame: Some(frame), lens: render::Lens::Perspective(cam), width_px: size.0, height_px: size.1, outline: 0.0, props: true, client: false };
            save(&format!("set_{name}.png"), format!("{name} frame {frame:.0}"), render::shot(&model, &tex, &s, 2, dusk), size.0, size.1);
        }
    }
    if wants("body") {
        // The whole figure in each of `--sets` at `--at`, from `--yaw` degrees round (0 the front, 90 the left, 180 the back), the
        // set's own pose: where the cape and the legs meet, with no cut-in camera to crop it.
        let s = fig.scale;
        for name in list(&sets) {
            let set = set_of(&name);
            let frame = (render::set_frames(&model, set) as f32 * at).max(1.0);
            let shot = render::Shot { set: Some(set), frame: Some(frame), lens: render::Lens::Orthographic { centre: [0.0, 88.0 * s.max(1.0)], height: 190.0 * s.max(1.0), yaw: yaw_degrees.to_radians() }, width_px: 240, height_px: 360, outline: 0.0, props: true, client: false };
            save(&format!("body_{name}.png"), format!("{name} frame {frame:.0}"), render::shot(&model, &tex, &shot, 2, grey), 240, 360);
        }
    }
    if wants("anim") {
        for name in list(&anim) {
            let set = set_of(&name);
            let frames = render::set_frames(&model, set) as f32;
            for k in 0..anim_frames {
                let frame = 1.0 + (frames - 1.0) * k as f32 / (anim_frames - 1).max(1) as f32;
                let Some(cam) = render::set_camera(&model, set, Some(frame)) else { break };
                let s = render::Shot { set: Some(set), frame: Some(frame), lens: render::Lens::Perspective(cam), width_px: size.0, height_px: size.1, outline: 0.0, props: true, client: false };
                save(&format!("anim_{name}_{k:02}.png"), format!("{name} {k}"), render::shot(&model, &tex, &s, 2, dusk), size.0, size.1);
            }
        }
    }
    if wants("match") {
        // Exactly the shots Blender's game view rendered (tools/models/gameview.py): each set at its frame through its own
        // camera, the props drawn, on one flat colour.
        let flat = move |_: f32, _: f32| [bg[0], bg[1], bg[2], 255];
        for (k, shot) in shots.split(',').filter(|s| !s.is_empty()).enumerate() {
            let (set, frame) = shot.split_once(':').expect("--shots SET:FRAME,...");
            let (set, frame): (usize, f32) = (set.parse().unwrap(), frame.parse().unwrap());
            let Some(cam) = render::set_camera(&model, set, Some(frame)) else { panic!("set {set} has no camera") };
            let s = render::Shot { set: Some(set), frame: Some(frame), lens: render::Lens::Perspective(cam), width_px: size.0, height_px: size.1, outline: 0.0, props: true, client: true };
            // 4x4 samples a pixel: a fine pattern in a picture averages out as the client's mipmaps average it
            save(&format!("match_{k}.png"), format!("set {set} frame {frame}"), render::shot(&model, &tex, &s, 4, flat), size.0, size.1);
        }
    }
    if wants("portrait") {
        let (portrait, faces) = figure::portraits(&d, &read, &fig).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(out.join("portrait.png"), portrait).unwrap();
        manifest.push(("portrait.png".into(), "portrait 512x512".into()));
        for (k, f) in faces.iter().enumerate() {
            std::fs::write(out.join(format!("face{k}.png")), f).unwrap();
            manifest.push((format!("face{k}.png"), ["neutral", "smile", "angry", "shocked", "eyes closed"][k].into()));
        }
    }
    for (file, label) in manifest { println!("{file}\t{label}"); }
}
