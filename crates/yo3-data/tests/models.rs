//! The game's 3D models (`mdl.rs`): every NPC body and avatar part reads and writes back byte-identical, and the
//! mannequin (`doll.rs`) builds on a donor body and reads back. Needs the game's files.
use yo3_data::{Ypk, default_game_dir, doll, mdl::{FrameItem, MeshPart, Model, Top}};

fn game() -> Option<Ypk> {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    Ypk::open(dir.join("package/data002.ypk")).ok()
}

#[test]
fn every_npc_body_and_avatar_part_reads_and_writes_back_the_same() {
    let Some(ypk) = game() else { return };
    let names: Vec<String> = ypk.entries().iter().map(|e| e.name.clone()).filter(|n| n.ends_with(".mdl")).collect();
    assert!(names.iter().filter(|n| n.starts_with("data/model/np")).count() >= 25, "{} models", names.len());
    for name in &names {
        let data = ypk.read(name).unwrap().unwrap();
        let model = Model::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(model.encode() == data, "{name}: written back differently");
    }
}

#[test]
fn the_mannequin_keeps_the_donors_skeleton_and_animations_and_wears_its_own_body() {
    let Some(ypk) = game() else { return };
    let donor = ypk.read("data/model/np005.mdl").unwrap().unwrap();
    let built = doll::mannequin(&donor).unwrap();
    let (before, mut after) = (Model::parse(&donor).unwrap(), Model::parse(&built).unwrap());
    assert_eq!(after.encode(), built);
    let animations = |m: &Model| m.items.iter().filter(|i| matches!(i, Top::Animation(_))).count();
    assert_eq!((animations(&before), animations(&after)), (53, 53), "the cut-ins' 53 animations");
    let mut meshes = vec![];
    after.each_frame(&mut |f| for item in &f.items { if let FrameItem::Mesh(m) = item { meshes.push(m.clone()) } });
    assert!(!meshes.iter().any(|m| m.name == b"faceShape" || m.name == b"hairShape"), "no face or hair");
    let body = meshes.iter().find(|m| m.name == b"bodyShape").expect("its body");
    let weighted: usize = body.parts.iter().filter_map(|p| if let MeshPart::Weights(w) = p { Some(w.values.len()) } else { None }).sum();
    assert_eq!(weighted, body.positions.len() / 12, "every corner on one joint");
    let texture = after.items.iter().find_map(|i| if let Top::Material(n, m) = i && n == b"body_Material" { Some(m.textures.clone()) } else { None });
    assert_eq!(texture, Some(vec![b".\\\\mannequin.png".to_vec()]));
}

#[test]
fn an_avatar_figure_wears_catalogue_parts_on_the_donors_skeleton_and_keeps_its_53_animations() {
    use std::collections::HashSet;
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let parts = figure::parse_figure("avatar:mh001+mh0100,mf001,mb001+mb0010").unwrap();
    let (built, textures) = figure::compose(&donor, &read, &parts).unwrap();
    let mut model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built, "writes back the same");
    assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53);
    // Every weighted joint is a frame of the model (a weight naming none would make a loose root joint).
    let (mut frames, mut weighted, mut meshes) = (HashSet::new(), HashSet::new(), vec![]);
    model.each_frame(&mut |f| {
        frames.insert(f.name.clone());
        for item in &f.items {
            if let FrameItem::Mesh(m) = item {
                meshes.push(m.name.clone());
                for p in &m.parts { if let MeshPart::Weights(w) = p { weighted.insert(w.joint.clone()); } }
            }
        }
    });
    let loose: Vec<String> = weighted.difference(&frames).map(|n| String::from_utf8_lossy(n).into()).collect();
    assert!(loose.is_empty(), "weights on no frame: {loose:?}");
    for name in [&b"hairShape"[..], b"faceShape", b"bodyShape1", b"bodyShape2", b"kuchiShape", b"opt11_goo_LShape"] {
        assert_eq!(meshes.iter().filter(|m| m.as_slice() == name).count(), 1, "{}", String::from_utf8_lossy(name));
    }
    assert!(meshes.iter().any(|m| m.starts_with(b"opt00_disk")) && meshes.iter().any(|m| m.starts_with(b"opt01_tefuda")), "the donor's duel disk and cards stay");
    assert!(!meshes.iter().any(|m| m == b"bodyShape" || m == b"eyesShape"), "the donor's own head and body are gone");
    let names: Vec<&str> = textures.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"mh0100.png") && names.contains(&"mb0010.png") && names.contains(&"mf0000.png"), "{names:?}");
    assert!(textures.iter().all(|(_, png)| png.starts_with(b"\x89PNG")));
}

#[test]
fn an_avatar_figure_is_written_as_a_list_of_parts() {
    use yo3_data::figure::{Part, parse};
    assert_eq!(parse("avatar:mh001+mh0100,mf001").unwrap(), vec![
        Part { model: "mh001".into(), texture: Some("mh0100".into()) }, Part { model: "mf001".into(), texture: None }]);
    assert!(parse("mannequin").is_err() && parse("avatar:").is_err() && parse("avatar:../x").is_err());
}

#[test]
fn a_figures_cape_moves_as_the_avatar_masters_does_in_every_one_of_the_donors_sets() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    for (spec, joint) in [("avatar:mh001,mf001,mb007,motion=a", &b"mant_root"[..]), ("avatar:mh001,mf001,mb007,motion=none", b"mant_root")] {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let model = Model::parse(&built).unwrap();
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        assert_eq!(sets.len(), 53);
        let with = sets.iter().filter(|a| a.items.iter().any(|i| matches!(i, AnimationItem::Joint(j, _) if j == joint))).count();
        assert_eq!(with, if spec.ends_with("none") { 0 } else { 53 }, "{spec}");
    }
}
