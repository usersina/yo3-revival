//! Lists, for each NPC body, the frames that hold meshes under its mesh frame with their parents (where a duel disk sits),
//! and the joints with `disc`/`disk` in their names. A tool for looking: `cargo run -p yo3-data --example donor_disks [N...]`.
use yo3_data::{Ypk, default_game_dir, mdl::{Frame, FrameItem, Model, Top}};

fn walk(f: &Frame, depth: usize, out: &mut Vec<String>) {
    let meshes: Vec<String> = f.items.iter().filter_map(|i| if let FrameItem::Mesh(m) = i {
        let joints: Vec<String> = m.parts.iter().filter_map(|p| if let yo3_data::mdl::MeshPart::Weights(w) = p { Some(String::from_utf8_lossy(&w.joint).to_string()) } else { None }).collect();
        Some(format!("{} <{}>", String::from_utf8_lossy(&m.name), joints.join(","))) } else { None }).collect();
    let n = String::from_utf8_lossy(&f.name).to_string();
    let interesting = n.contains("disc") || n.contains("disk") || n.contains("tefuda") || meshes.iter().any(|m| m.contains("disk") || m.contains("disc") || m.contains("tefuda") || m.contains("polySurface"));
    if interesting { out.push(format!("{}{} {:?}", "  ".repeat(depth), n, meshes)) }
    for i in &f.items { if let FrameItem::Child(c) = i { walk(c, depth + 1, out) } }
}

fn main() {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypk = Ypk::open(dir.join("package/data002.ypk")).unwrap();
    let only: Vec<u32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    for n in 0..25u32 {
        if !only.is_empty() && !only.contains(&n) { continue }
        let m = Model::parse(&ypk.read(&format!("data/model/np{n:03}.mdl")).unwrap().unwrap()).unwrap();
        println!("== np{n:03}");
        for item in &m.items {
            if let Top::Frame(f) = item {
                let mut out = vec![];
                walk(f, 0, &mut out);
                println!("[{}{}]", String::from_utf8_lossy(&f.name), if f.is_skeleton() { " skeleton" } else { "" });
                for l in out { println!("{l}") }
            }
        }
    }
}
