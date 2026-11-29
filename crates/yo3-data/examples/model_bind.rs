//! A game model's meshes at rest, as the game draws them, for Blender (`tools/models/gamemodel.blender.py`): every corner of every
//! mesh skinned into the bind pose by its own inverse bind matrices ([`render::bind_positions`]), and how far that is from the
//! stored positions.
//!
//! ```text
//! cargo run -p yo3-data --example model_bind -- data/model/np005.mdl OUT.json
//! ```
//!
//! OUT.json: `{"meshes": [{"name", "positions": [x, y, z, ...] in the game's axes, "moved": the largest distance}]}`, in the
//! order the meshes are met. Needs the game's files (YO3_GAME_DIR). A tool, not shipped.
use std::path::PathBuf;
use yo3_data::{Ypk, default_game_dir, mdl::Model, render};

fn main() {
    let mut args = std::env::args().skip(1);
    let (path, out) = (args.next().expect("data/model/npNNN.mdl"), args.next().expect("OUT.json"));
    let dir = std::env::var_os("YO3_GAME_DIR").map(PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002", "data003"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let data = ypks.iter().find_map(|y| y.read(&path).ok().flatten()).unwrap_or_else(|| panic!("the game has no {path}"));
    let model = Model::parse(&data).unwrap();
    let mut meshes = vec![];
    fn raw(model: &Model) -> Vec<Vec<[f32; 3]>> {
        let mut out = vec![];
        fn walk(f: &yo3_data::mdl::Frame, out: &mut Vec<Vec<[f32; 3]>>) {
            for item in &f.items {
                match item {
                    yo3_data::mdl::FrameItem::Mesh(m) => out.push(m.positions.chunks(12).map(|c| [0, 4, 8].map(|o| f32::from_le_bytes(c[o..o + 4].try_into().unwrap()))).collect()),
                    yo3_data::mdl::FrameItem::Child(c) => walk(c, out),
                    _ => {}
                }
            }
        }
        for item in &model.items { if let yo3_data::mdl::Top::Frame(f) = item && !f.is_skeleton() { walk(f, &mut out) } }
        out
    }
    for ((name, pos), stored) in render::bind_positions(&model).into_iter().zip(raw(&model)) {
        let moved = pos.iter().zip(&stored).map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()).fold(0.0f32, f32::max);
        println!("{:24} {:6} corners, moved at rest {:7.2}", String::from_utf8_lossy(&name), pos.len(), moved);
        meshes.push(serde_json::json!({"name": String::from_utf8_lossy(&name), "positions": pos.iter().flatten().collect::<Vec<_>>(), "moved": moved}));
    }
    std::fs::write(out, serde_json::to_vec(&serde_json::json!({"meshes": meshes})).unwrap()).unwrap();
}
