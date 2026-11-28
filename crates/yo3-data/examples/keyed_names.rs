//! Which joints of a model's animation sets have disk/card names, how many sets key each and the visibility values of set 0..2:
//! `cargo run -p yo3-data --example keyed_names -- data/model/np019.mdl [data/avatar/mmaster_a.mdl]`.
use yo3_data::{Ypk, default_game_dir, mdl::{AnimationItem, Model, Top}};

fn main() {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    for path in std::env::args().skip(1) {
        let data = ypks.iter().find_map(|y| y.read(&path).ok().flatten()).unwrap();
        let model = Model::parse(&data).unwrap();
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        println!("== {path}: {} sets", sets.len());
        let mut names: Vec<Vec<u8>> = vec![];
        for s in &sets { for i in &s.items { if let AnimationItem::Joint(n, _) = i && (n.windows(4).any(|w| w == b"disk" || w == b"disc") || n.windows(6).any(|w| w == b"tefuda")) && !names.contains(n) { names.push(n.clone()) } } }
        for n in names {
            let per_set: Vec<String> = sets.iter().take(6).map(|s| s.items.iter().find_map(|i| match i {
                AnimationItem::Joint(j, t) if *j == n => t.iter().find(|t| t.0 == 9).map(|t| t.1.iter().map(|k| k[2].to_string()).collect::<Vec<_>>().join("")),
                _ => None }).unwrap_or("-".into())).collect();
            let keyed = sets.iter().filter(|s| s.items.iter().any(|i| matches!(i, AnimationItem::Joint(j, _) if *j == n))).count();
            println!("{:45} keyed in {keyed:2}  vis(first sets) {per_set:?}", String::from_utf8_lossy(&n));
        }
    }
}
