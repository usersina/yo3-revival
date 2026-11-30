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
//!
//! When the figure's parts carry actions (`yo3_data::rigs::layer`: a designer's layers on the game's motion), Blender plays
//! those layers itself, so the donor's joints get the motion under every layer ([`figure::compose_with`]), and every other
//! joint (a cape, a wing) its motion with the layers on the body only, relative to the nearest donor joint above it: the cape
//! swings from the changed motion, as in the game, and hangs from the arm Blender layers.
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
    // Blender plays the parts' layers itself: the donor's joints get the motion under every layer, the others (a cape, a wing)
    // the motion with the layers on the body only (their follow-through swings from it), relative to the nearest donor joint above
    let (under, _) = figure::compose_with(&d, &read, &fig, figure::Layers::None).unwrap_or_else(|e| panic!("{e}"));
    let (body, _) = figure::compose_with(&d, &read, &fig, figure::Layers::Body).unwrap_or_else(|e| panic!("{e}"));
    let base = (under != built).then(|| Model::parse(&under).unwrap());
    let model = if body != built { Model::parse(&body).unwrap() } else { model };
    // each joint's anchor: itself if a layer may sit on it (the donor's own, not swinging), else the nearest such joint above it
    let mut donor_joints = std::collections::HashSet::new();
    let mut parents: std::collections::HashMap<Vec<u8>, Vec<u8>> = Default::default();
    fn walk(f: &yo3_data::mdl::Frame, parent: Option<&[u8]>, names: &mut std::collections::HashSet<Vec<u8>>, parents: &mut std::collections::HashMap<Vec<u8>, Vec<u8>>) {
        names.insert(f.name.clone());
        if let Some(p) = parent { parents.insert(f.name.clone(), p.to_vec()); }
        for i in &f.items { if let yo3_data::mdl::FrameItem::Child(c) = i { walk(c, Some(&f.name), names, parents) } }
    }
    let mut ignore = std::collections::HashSet::new();
    for i in &Model::parse(&d).unwrap().items { if let Top::Frame(f) = i && f.is_skeleton() { walk(f, None, &mut donor_joints, &mut Default::default()) } }
    for i in &model.items { if let Top::Frame(f) = i && f.is_skeleton() { walk(f, None, &mut ignore, &mut parents) } }
    let anchor = |j: &[u8]| -> Option<Vec<u8>> {
        let mut at = j.to_vec();
        loop {
            if donor_joints.contains(&at) && !yo3_data::bake::is_swinging(&at) { return Some(at) }
            at = parents.get(&at)?.clone();
        }
    };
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
            let under = base.as_ref().map(|b| render::skin_matrices_with(b, Some(i), at, &inverse));
            for j in &joints {
                let mut s = m.get(j).copied().unwrap_or([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]);
                if let (Some(u), Some(a)) = (&under, anchor(j)) && let (Some(ua), Some(ma)) = (u.get(&a), m.get(&a)) {
                    s = if a == *j { *ua } else { render::mul(&render::mul(&s, &render::invert(ma)), ua) };
                }
                for x in s { bin.write_all(&x.to_le_bytes()).unwrap() }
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
