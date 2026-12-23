//! Writes `own_parts.rs`: the table of our own body parts (`assets/parts/NAME.mdl` and its textures `NAME.png`,
//! `NAME_1.png`...; `assets/konami-based/CHARACTER/` the same, a folder that may be deleted), so a part is added by dropping its files in the folder (`tools/models/gltf-to-mdl.py`) and no code is
//! edited. Included by `figure.rs`.
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    println!("cargo:rerun-if-changed={}", assets.display());
    let list = |dir: &Path| -> Vec<String> {
        std::fs::read_dir(dir).map(|d| d.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default()
    };
    // Every file's folder, by its name: a part's name is its own across all the folders.
    let mut dirs = std::collections::BTreeMap::new();
    let based = assets.join("konami-based");
    for dir in std::iter::once(assets.join("parts")).chain(list(&based).iter().map(|c| based.join(c))) {
        for name in list(&dir) {
            if let Some(other) = dirs.insert(name.clone(), dir.clone()) { panic!("{name} is in {} and in {}", other.display(), dir.display()) }
        }
    }
    let names: Vec<String> = dirs.keys().cloned().collect();
    let mut out = String::from("&[\n");
    for name in names.iter().filter_map(|n| n.strip_suffix(".mdl")) {
        // A texture is `NAME.png`, `NAME_<number>.png` or, for a face, `NAME_smile.png` (an expression: smile, angry, shocked, closed;
        // yo3_data::figure::EXPRESSIONS): another part whose name begins with this one's is not one of its own.
        let textures: Vec<&String> = names.iter().filter(|n| {
            n.strip_suffix(".png").is_some_and(|stem| {
                stem == name || stem.strip_prefix(name).and_then(|r| r.strip_prefix('_')).is_some_and(|r| (!r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())) || (name.ends_with("_face") && ["smile", "angry", "shocked", "closed"].contains(&r)))
            })
        }).collect();
        let p = |f: &str| dirs[f].join(f).display().to_string();
        let _ = write!(out, "    ({name:?}, include_bytes!({:?}), &[", p(&format!("{name}.mdl")));
        for t in textures { let _ = write!(out, "({t:?}, include_bytes!({:?})), ", p(t)); }
        out.push_str("]),\n");
    }
    out.push(']');
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("own_parts.rs");
    std::fs::write(target, out).expect("write own_parts.rs");
}
