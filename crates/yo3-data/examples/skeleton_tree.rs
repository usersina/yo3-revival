//! The joint tree of a model's skeleton below one joint, with each frame's rest translation: `cargo run -p yo3-data --example
//! skeleton_tree -- data/model/np016.mdl face`. A tool for looking.
use yo3_data::{Ypk, default_game_dir, mdl::{Frame, FrameItem, Model, Top}};

fn walk(f: &Frame, depth: usize) {
    let t = f.items.iter().find_map(|i| if let FrameItem::Matrix(m) = i { Some([0, 1, 2].map(|k| f32::from_le_bytes(m[48 + 4 * k..52 + 4 * k].try_into().unwrap()))) } else { None });
    println!("{}{} {:.2?}", "  ".repeat(depth), String::from_utf8_lossy(&f.name), t.unwrap_or([0.0; 3]));
    for i in &f.items { if let FrameItem::Child(c) = i { walk(c, depth + 1) } }
}
fn find<'a>(f: &'a Frame, name: &[u8]) -> Option<&'a Frame> {
    if f.name == name { return Some(f) }
    f.items.iter().find_map(|i| if let FrameItem::Child(c) = i { find(c, name) } else { None })
}
fn main() {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = ypks.iter().find_map(|y| y.read(&args[0]).ok().flatten()).unwrap();
    let model = Model::parse(&data).unwrap();
    for item in &model.items { if let Top::Frame(f) = item && let Some(j) = find(f, args[1].as_bytes()) { walk(j, 0); break } }
}
