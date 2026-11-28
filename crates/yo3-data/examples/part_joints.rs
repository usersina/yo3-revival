//! The joints a game model's meshes weight, with each mesh's count of corners per joint, and the rest position of the joint: a look
//! at what moves a face. `cargo run -p yo3-data --example part_joints -- data/avatar/ff041.mdl`.
use yo3_data::{Ypk, default_game_dir, mdl::{FrameItem, MeshPart, Model, Top}};

fn main() {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    for path in std::env::args().skip(1) {
        let data = ypks.iter().find_map(|y| y.read(&path).ok().flatten()).unwrap();
        let mut model = Model::parse(&data).unwrap();
        println!("== {path}");
        let mut rest = std::collections::HashMap::new();
        model.each_frame(&mut |f| for i in &f.items {
            if let FrameItem::Matrix(m) = i { rest.insert(f.name.clone(), [0, 1, 2].map(|k| f32::from_le_bytes(m[48 + 4 * k..52 + 4 * k].try_into().unwrap()))); }
        });
        model.each_frame(&mut |f| for i in &f.items {
            if let FrameItem::Mesh(m) = i {
                let mut joints = vec![];
                for p in &m.parts { if let MeshPart::Weights(w) = p { joints.push(format!("{}x{}", String::from_utf8_lossy(&w.joint), w.values.len())) } }
                println!("mesh {} ({} corners): {}", String::from_utf8_lossy(&m.name), m.positions.len() / 12, joints.join(" "));
            }
        });
        let mut names: Vec<_> = rest.iter().filter(|(n, _)| n.starts_with(b"lip") || n.starts_with(b"L_eye") || n.starts_with(b"L_pupil") || n.starts_with(b"matuge") || n.starts_with(b"mejiri") || n.as_slice() == b"face" || n.as_slice() == b"neck_face" || n.starts_with(b"mayu") || n.starts_with(b"brow") || n.starts_with(b"eye") || n.starts_with(b"mabuta") || n.starts_with(b"ha_") || n.starts_with(b"cheek") || n.starts_with(b"jaw")).collect();
        names.sort_by(|a, b| a.0.cmp(b.0));
        for (n, p) in names { println!("  joint {:20} {:.2?}", String::from_utf8_lossy(n), p) }
        let _ = Top::End;
    }
}
