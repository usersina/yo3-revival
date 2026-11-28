//! Which face-detail joints (eyes, pupils, lips, brows, eyelids, jaw) a donor's 53 animation sets key, and how many sets
//! key each by track kind (0 rotation, 1 scale, 2 position, 9 visibility): `cargo run -p yo3-data --example face_keys -- data/model/np005.mdl`.
use yo3_data::{Ypk, default_game_dir, mdl::{AnimationItem, Model, Top}};

fn main() {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    let ypks: Vec<Ypk> = ["data000", "data001", "data002"].iter().filter_map(|n| Ypk::open(dir.join(format!("package/{n}.ypk"))).ok()).collect();
    for path in std::env::args().skip(1) {
        let data = ypks.iter().find_map(|y| y.read(&path).ok().flatten()).expect("a game file");
        let model = Model::parse(&data).unwrap();
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        println!("== {path}: {} sets", sets.len());
        let mut rows: std::collections::BTreeMap<String, std::collections::BTreeMap<u8, usize>> = Default::default();
        for s in &sets {
            for i in &s.items {
                let AnimationItem::Joint(n, tracks) = i else { continue };
                let name = String::from_utf8_lossy(n).to_string();
                if !["eye", "pupil", "lip", "mayu", "mabuta", "ago", "matuge", "mejiri", "mouth"].iter().any(|p| name.contains(p)) { continue }
                for (kind, keys) in tracks { if !keys.is_empty() { *rows.entry(name.clone()).or_default().entry(*kind).or_default() += 1 } }
            }
        }
        for (name, kinds) in rows { println!("{name:20} sets keyed by track kind {kinds:?}") }
        // How far each joint's position and rotation keys vary within a set (the largest spread over any component), and in how many sets that is above 0.05.
        let mut moving: std::collections::BTreeMap<String, (usize, f32)> = Default::default();
        for s in &sets {
            for i in &s.items {
                let AnimationItem::Joint(n, tracks) = i else { continue };
                let name = String::from_utf8_lossy(n).to_string();
                if !["eye", "pupil", "lip", "mayu", "mabuta", "ago", "matuge", "mejiri"].iter().any(|p| name.contains(p)) { continue }
                for (kind, keys) in tracks {
                    if (*kind != 0 && *kind != 2) || keys.len() < 2 { continue }
                    let width = if *kind == 0 { 4 } else { 3 };
                    let mut spread = 0f32;
                    for c in 0..width {
                        let v: Vec<f32> = keys.iter().filter_map(|k| k.get(2 + 4 * c..6 + 4 * c)).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
                        let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
                        spread = spread.max(hi - lo);
                    }
                    let e = moving.entry(format!("{name} kind {kind}")).or_default();
                    if spread > 0.05 { e.0 += 1 }
                    e.1 = e.1.max(spread);
                }
            }
        }
        for (name, (n, max)) in moving { println!("{name:28} moves in {n:2} sets, largest spread {max:.2}") }
    }
}
