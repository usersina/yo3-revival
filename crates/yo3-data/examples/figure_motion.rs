//! The game's motion of a composed figure, every animation set frame by frame, for Blender (`tools/models/motion.blender.py`
//! keys the designer's rig from it, so a model is seen moving in Blender as the game moves it).
//!
//! ```text
//! cargo run -p yo3-data --example figure_motion -- OUT_DIR --spec avatar:... [--donor 5]
//! ```
//!
//! Writes `OUT_DIR/motion.json` and `OUT_DIR/motion.bin`. The JSON: the donor, the spec, `fps`, `joints` (the skeleton's
//! names) and per set its `name`, `frames` (its last key: frames 0 to it), `offset` (in floats into the .bin), `camera` (per
//! frame eye xyz, target xyz and field of view in radians as the client uses it; `null` when the set has none) and `hidden`
//! (per frame name the set ever hides, the frames it is hidden in: the janken hands, the cards). The .bin: little-endian f32,
//! per set, per frame, per joint in `joints`' order, its 16-float skinning matrix ([`render::skin_matrices`]: row vectors, the
//! game's axes): exactly what the preview's skinning applies. Needs the game's files (YO3_GAME_DIR). A tool, not shipped.
use std::io::Write;
use std::path::PathBuf;
use yo3_data::mdl::{Model, Top};
use yo3_data::{Ypk, default_game_dir, figure, render};

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("OUT_DIR"));
    let (mut spec, mut donor) = (String::new(), 5u32);
    while let Some(a) = args.next() {
        let mut next = || args.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "--spec" => spec = next(),
            "--donor" => donor = next().parse().unwrap(),
            other => panic!("unknown option {other}"),
        }
    }
    std::fs::create_dir_all(&out).unwrap();
    let dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let read = |name: &str| ypks.iter().find_map(|y| y.read(name).ok().flatten());
    let fig = figure::parse_figure(&spec).unwrap_or_else(|e| panic!("{spec}: {e}"));
    let d = read(&format!("data/model/np{donor:03}.mdl")).expect("the donor body (is the game installed? YO3_GAME_DIR)");
    let (built, _) = figure::compose(&d, &read, &fig).unwrap_or_else(|e| panic!("{e}"));
    let model = Model::parse(&built).unwrap();
    // the inverse bind matrices of the designer's rig: the figure's, the donor's own for the joints only its body is weighted to
    // (L_hand_exp...), and the rig's place for a joint neither weights (np005's L_eye)
    let faces: Vec<Model> = ["data/avatar/mf001.mdl", "data/avatar/ff000.mdl"].iter().filter_map(|n| read(n)).filter_map(|b| Model::parse(&b).ok()).collect();
    let inverse = render::rig_inverse_binds(&model, &Model::parse(&d).unwrap(), &faces);

    let mut joints: Vec<Vec<u8>> = render::skin_matrices_with(&model, None, None, &inverse).into_keys().collect();
    joints.sort();
    let fps = model.items.iter().find_map(|i| if let Top::Fps(f) = i { Some(*f) } else { None }).unwrap_or(30);
    let names: Vec<String> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(String::from_utf8_lossy(&a.name).to_string()) } else { None }).collect();
    let mut bin = std::io::BufWriter::new(std::fs::File::create(out.join("motion.bin")).unwrap());
    let mut offset = 0usize;
    let mut sets = vec![];
    for (i, name) in names.iter().enumerate() {
        let frames = render::set_frames(&model, i);
        let mut cameras = vec![];
        let mut hidden: std::collections::BTreeMap<String, Vec<u16>> = Default::default();
        let first = offset;
        for f in 0..=frames {
            let at = Some(f as f32);
            let m = render::skin_matrices_with(&model, Some(i), at, &inverse);
            for j in &joints {
                for x in m.get(j).copied().unwrap_or([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]) { bin.write_all(&x.to_le_bytes()).unwrap() }
                offset += 16;
            }
            if let Some(c) = render::set_camera(&model, i, at) { cameras.push([c.eye[0], c.eye[1], c.eye[2], c.target[0], c.target[1], c.target[2], c.fov]) }
            for h in render::hidden(&model, Some(i), at) { hidden.entry(String::from_utf8_lossy(&h).to_string()).or_default().push(f) }
        }
        sets.push(serde_json::json!({
            "index": i, "name": name, "frames": frames, "offset": first,
            "camera": if cameras.len() == frames as usize + 1 { serde_json::json!(cameras) } else { serde_json::Value::Null },
            "hidden": hidden,
        }));
    }
    bin.flush().unwrap();
    let doc = serde_json::json!({
        "donor": donor, "spec": spec, "fps": fps,
        "joints": joints.iter().map(|j| String::from_utf8_lossy(j).to_string()).collect::<Vec<_>>(),
        "sets": sets,
    });
    std::fs::write(out.join("motion.json"), serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    println!("{} sets, {} joints, {} frames: {}", names.len(), joints.len(), offset / 16 / joints.len().max(1), out.join("motion.json").display());
}
