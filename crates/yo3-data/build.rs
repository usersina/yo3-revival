//! Writes `own_parts.rs`: the table of our own body parts (`assets/parts/NAME.mdl` and its textures `NAME.png`,
//! `NAME_1.png`...), so a part is added by dropping its files in the folder (`tools/models/gltf-to-mdl.py`) and no code is
//! edited. Included by `figure.rs`.
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/parts");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map(|d| d.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    names.sort();
    let mut out = String::from("&[\n");
    for name in names.iter().filter_map(|n| n.strip_suffix(".mdl")) {
        // A texture is `NAME.png`, `NAME_<number>.png` or, for a face, `NAME_smile.png` (an expression: smile, angry, shocked, closed;
        // yo3_data::figure::EXPRESSIONS): another part whose name begins with this one's is not one of its own.
        let textures: Vec<&String> = names.iter().filter(|n| {
            n.strip_suffix(".png").is_some_and(|stem| {
                stem == name || stem.strip_prefix(name).and_then(|r| r.strip_prefix('_')).is_some_and(|r| (!r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())) || (name.ends_with("_face") && ["smile", "angry", "shocked", "closed"].contains(&r)))
            })
        }).collect();
        let p = |f: &str| format!("{}/assets/parts/{f}", env!("CARGO_MANIFEST_DIR"));
        let _ = write!(out, "    ({name:?}, include_bytes!({:?}), &[", p(&format!("{name}.mdl")));
        for t in textures { let _ = write!(out, "({t:?}, include_bytes!({:?})), ", p(t)); }
        out.push_str("]),\n");
    }
    out.push(']');
    let target = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("own_parts.rs");
    std::fs::write(target, out).expect("write own_parts.rs");
}
