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
        Part { model: "mh001".into(), texture: Some("mh0100".into()), tint: None }, Part { model: "mf001".into(), texture: None, tint: None }]);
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

#[test]
fn a_figures_scale_and_width_resize_the_whole_body_about_its_feet_and_keep_its_animations() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let extent = |spec: &str| {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let mut model = Model::parse(&built).unwrap();
        assert_eq!(model.encode(), built);
        assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53);
        let (mut top, mut wide, mut deep) = (0f32, 0f32, 0f32);
        model.each_frame(&mut |f| {
            for item in &f.items {
                if let FrameItem::Mesh(m) = item && m.name == b"bodyShape1" {
                    for c in m.positions.as_chunks::<12>().0 {
                        let v: Vec<f32> = c.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
                        top = top.max(v[1]); wide = wide.max(v[0].abs()); deep = deep.max(v[2].abs());
                    }
                }
            }
        });
        (top, wide, deep)
    };
    let (t0, w0, d0) = extent("avatar:mh001,mf001,mb001");
    let (t1, w1, d1) = extent("avatar:mh001,mf001,mb001,scale=0.8");
    let (t2, w2, d2) = extent("avatar:mh001,mf001,mb001,scale=0.8,width=1.25");
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3 * b.abs().max(1.0);
    assert!(near(t1, t0 * 0.8) && near(w1, w0 * 0.8) && near(d1, d0 * 0.8), "scale is uniform about the feet");
    assert!(near(t2, t0 * 0.8) && near(w2, w0 * 0.8 * 1.25) && near(d2, d0 * 0.8 * 1.25), "width is across and through only");
}

#[test]
fn a_figures_scale_and_width_are_kept_inside_what_the_pickers_camera_shows() {
    use yo3_data::figure::{MAX_SCALE, parse_figure};
    let f = parse_figure("avatar:mh001,scale=0.9,width=1.2").unwrap();
    assert_eq!((f.scale, f.width), (0.9, 1.2));
    let f = parse_figure("avatar:mh001").unwrap();
    assert_eq!((f.scale, f.width), (1.0, 1.0));
    for bad in ["scale=1.5", "scale=0.1", "scale=x", "width=2", "width=0.2"] {
        assert!(parse_figure(&format!("avatar:mh001,{bad}")).is_err(), "{bad}");
    }
    assert!(parse_figure(&format!("avatar:mh001,scale={MAX_SCALE}")).is_ok());
}

#[test]
fn a_composed_figure_renders_a_front_view_with_its_head_above_its_shoulders() {
    use yo3_data::{figure, render};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001+mh0100,mf001,mb001+mb0010").unwrap()).unwrap();
    let model = Model::parse(&built).unwrap();
    let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone());
    let view = render::View { set: Some(46), centre: [0.0, 88.0], height: 190.0, width_px: 90, height_px: 180 };
    let img = render::front(&model, &tex, &view, |_, _| [0, 0, 0, 0]);
    let covered = |row: usize| img[row * 90 * 4..][..90 * 4].chunks(4).filter(|p| p[3] != 0).count();
    assert!(covered(15) > 5, "a head near the top");
    assert!(covered(60) > covered(15), "wider at the shoulders than the head");
    assert_eq!(covered(0), 0, "headroom above it");
}

#[test]
fn a_figure_can_name_a_hair_colour_a_skin_tone_and_the_eyes() {
    use yo3_data::figure::{self, Part, parse_figure};
    let f = parse_figure("avatar:mh060~202028,mf001,mb001~a01818,skin=2,eyes=me0300").unwrap();
    assert_eq!(f.parts[0], Part { model: "mh060".into(), texture: None, tint: Some([0x20, 0x20, 0x28]) });
    assert_eq!((f.skin, f.eyes.as_deref(), f.parts[2].tint), (Some(2), Some("me0300"), Some([0xa0, 0x18, 0x18])));
    for bad in ["mh060~12345", "mh060~gggggg", "skin=3", "eyes=mh0100", "eyes=../x"] {
        assert!(parse_figure(&format!("avatar:{bad}")).is_err() && parse_figure(&format!("avatar:mh001,{bad}")).is_err(), "{bad}");
    }
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let (built, textures) = figure::compose(&donor, &read, &parse_figure("avatar:mh060~202028,mf001,mb001,skin=2,eyes=me0300").unwrap()).unwrap();
    let names: Vec<&str> = textures.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"mh0600-202028.png") && names.contains(&"mf0002.png") && names.contains(&"me0300.png"), "{names:?}");
    assert!(!names.contains(&"mh0600.png") && !names.contains(&"mf0000.png"), "{names:?}");
    assert!(Model::parse(&built).is_ok());
    // The tint turns the orange hair dark and leaves the picture's size alone.
    let (_, orange) = figure::compose(&donor, &read, &parse_figure("avatar:mh060,mf001,mb001").unwrap()).unwrap();
    let (a, b) = (&orange.iter().find(|(n, _)| n == "mh0600.png").unwrap().1, &textures.iter().find(|(n, _)| n == "mh0600-202028.png").unwrap().1);
    let dim = |p: &[u8]| (u32::from_be_bytes(p[16..20].try_into().unwrap()), u32::from_be_bytes(p[20..24].try_into().unwrap()));
    assert_eq!(dim(a), dim(b));
    assert_ne!(a, b);
}

#[test]
fn a_part_weighting_a_joint_no_skeleton_has_moves_with_the_joint_its_name_extends() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    // mb031's glove weights `R_hand_rim`, which no skeleton has.
    let (built, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,mf001,mb031").unwrap()).unwrap();
    assert!(Model::parse(&built).is_ok());
}

#[test]
fn female_parts_compose_on_a_female_donor_body() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    for body in [3, 19, 23] {
        let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
        let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure("avatar:fh041,ff000,fb200,fa200,motion=a").unwrap()).unwrap();
        let model = Model::parse(&built).unwrap();
        assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53, "np{body:03}");
        assert!(textures.iter().any(|(n, _)| n == "fb2000.png"), "np{body:03}: {:?}", textures.iter().map(|t| &t.0).collect::<Vec<_>>());
    }
}

#[test]
fn a_figures_portrait_and_duel_faces_are_rendered_from_it() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let f = figure::parse_figure("avatar:mh081~b8b0cc,mf041,mb025,scale=1.04,width=0.95").unwrap();
    let (portrait, faces) = figure::portraits(&donor, &read, &f).unwrap();
    let size = |p: &[u8]| (u32::from_be_bytes(p[16..20].try_into().unwrap()), u32::from_be_bytes(p[20..24].try_into().unwrap()));
    assert_eq!(size(&portrait), (512, 512));
    assert_eq!(faces.len(), 5);
    assert!(faces.iter().all(|p| size(p) == (128, 128)));
    assert!(faces.windows(2).any(|w| w[0] != w[1]), "the expressions differ");
    assert_eq!(figure::expression_faces("mf041")[1], "mf042");
    // YO3_PORTRAIT_PREVIEW=DIR writes them there to look at.
    if let Some(dir) = std::env::var_os("YO3_PORTRAIT_PREVIEW") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("portrait.png"), &portrait).unwrap();
        for (k, p) in faces.iter().enumerate() { std::fs::write(dir.join(format!("face{k}.png")), p).unwrap() }
    }
}

#[test]
fn an_own_part_made_in_blender_is_worn_on_the_donors_joints_with_the_donors_inverse_bind_matrices() {
    use std::collections::HashMap;
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let f = figure::parse_figure("avatar:own:dartz_hair,mf041,mb012").unwrap();
    assert_eq!(f.parts[0].model, "own:dartz_hair");
    let (built, textures) = figure::compose(&donor, &read, &f).unwrap();
    assert!(textures.iter().any(|(n, png)| n == "dartz_hair.png" && png.starts_with(b"\x89PNG")), "its texture comes with it");
    let mut model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built);
    assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53);
    // The donor's own inverse bind matrices, per joint, from its head and body meshes.
    let mut donors: HashMap<Vec<u8>, [u8; 64]> = HashMap::new();
    Model::parse(&donor).unwrap().each_frame(&mut |fr| for i in &fr.items {
        if let FrameItem::Mesh(m) = i { for p in &m.parts { if let MeshPart::Weights(w) = p { donors.entry(w.joint.clone()).or_insert(w.matrix); } } }
    });
    let (mut hair, mut joints) = (0, vec![]);
    model.each_frame(&mut |fr| for i in &fr.items {
        if let FrameItem::Mesh(m) = i && m.name == b"dartz_hair" {
            hair += 1;
            for p in &m.parts {
                if let MeshPart::Weights(w) = p {
                    if let Some(own) = donors.get(&w.joint) { assert_eq!(&w.matrix, own, "{} wears the donor's matrix", String::from_utf8_lossy(&w.joint)) }
                    joints.push(String::from_utf8_lossy(&w.joint).to_string());
                }
            }
        }
    });
    assert_eq!(hair, 1, "one hair mesh");
    joints.sort();
    for j in ["neck_face", "hair02", "hair03", "hair4", "hair_L12", "hair_L1rim", "hair_R12", "hair_R1rim"] {
        assert!(joints.iter().any(|x| x == j), "the hair swings on {j}: {joints:?}");
    }
    assert!(joints.iter().all(|j| j == "neck_face" || j.starts_with("hair")), "{joints:?}");
    assert!(figure::parse_figure("avatar:own:../x").is_err());
    assert!(figure::compose(&donor, &read, &figure::parse_figure("avatar:own:nothing").unwrap()).is_err());
}

/// Every weighted joint of a built model is a frame, each frame's parent as the skeleton says, and its animation sets all key
/// the named joints: the checks a part with joints of its own must pass.
type Parents = std::collections::HashMap<Vec<u8>, Option<Vec<u8>>>;
fn joints_of(model: &mut Model) -> (Parents, std::collections::HashSet<Vec<u8>>) {
    use std::collections::{HashMap, HashSet};
    let mut parents: HashMap<Vec<u8>, Option<Vec<u8>>> = HashMap::new();
    fn walk(f: &yo3_data::mdl::Frame, parent: Option<&Vec<u8>>, out: &mut HashMap<Vec<u8>, Option<Vec<u8>>>) {
        out.insert(f.name.clone(), parent.cloned());
        for i in &f.items { if let FrameItem::Child(c) = i { walk(c, Some(&f.name), out) } }
    }
    for item in &model.items { if let Top::Frame(f) = item && f.name == b"body_sk" { walk(f, None, &mut parents) } }
    let mut weighted = HashSet::new();
    model.each_frame(&mut |fr| for i in &fr.items {
        if let FrameItem::Mesh(m) = i { for p in &m.parts { if let MeshPart::Weights(w) = p { weighted.insert(w.joint.clone()); } } }
    });
    (parents, weighted)
}

#[test]
fn an_own_cape_on_the_cape_joints_brings_them_to_the_donor_and_moves_with_the_avatar_masters_keys() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let cape = [b"mant_root".as_slice(), b"mantC_1", b"mantC_2", b"mantL_01", b"mantL_02", b"mantL_03", b"mantR_01", b"mantR_02", b"mantR_03"];
    // np005 has no cape joints of its own.
    let (_, before) = joints_of(&mut Model::parse(&donor).unwrap());
    assert!(!before.contains(b"mant_root".as_slice()));
    let spec = "avatar:own:dartz_hair,own:dartz_cape,mf041,mb012,scale=1.0,width=0.95";
    let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
    assert!(textures.iter().any(|(n, _)| n == "dartz_cape.png"));
    let mut model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built);
    let (parents, weighted) = joints_of(&mut model);
    for j in cape {
        assert!(weighted.contains(j), "the cape weights {}", String::from_utf8_lossy(j));
        assert!(parents.contains_key(j), "{} is a frame", String::from_utf8_lossy(j));
    }
    assert_eq!(parents[b"mant_root".as_slice()].as_deref(), Some(b"upper_02".as_slice()));
    assert_eq!(parents[b"mantL_02".as_slice()].as_deref(), Some(b"mantL_01".as_slice()));
    assert!(weighted.iter().all(|w| parents.contains_key(w)), "no weight names a missing frame");
    let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
    assert_eq!(sets.len(), 53);
    for set in &sets {
        for j in cape { assert!(set.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, _) if n == j)), "every set keys {}", String::from_utf8_lossy(j)); }
    }
    // The master's keys move the cape in some sets: more than the two keys of a still pose.
    let moving = sets.iter().filter(|a| a.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, t) if n.starts_with(b"mant") && t.iter().any(|(k, keys)| *k == 0 && keys.len() > 2)))).count();
    assert!(moving > 0, "the cape moves in some animations");
    // motion=none leaves the joints at rest: no keys for them.
    let (still, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:own:dartz_cape,mf041,mb012,motion=none").unwrap()).unwrap();
    let still = Model::parse(&still).unwrap();
    let keyed = still.items.iter().filter(|i| matches!(i, Top::Animation(a) if a.items.iter().any(|j| matches!(j, AnimationItem::Joint(n, _) if n == b"mant_root")))).count();
    assert_eq!(keyed, 0);
}

#[test]
fn the_generated_table_of_own_parts_lists_every_file_in_the_assets_folder() {
    let mut on_disk: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/parts")).unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".mdl").map(String::from)).collect();
    on_disk.sort();
    assert!(on_disk.len() >= 2, "{on_disk:?}");
    assert_eq!(yo3_data::figure::own_part_names(), on_disk);
}

#[test]
fn a_figures_own_duel_disk_takes_the_donors_place_and_its_cards_visibility_keys() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let f = figure::parse_figure("avatar:mh001,mf001,mb001,disk=dd004+dd0043").unwrap();
    assert_eq!(f.disk.as_ref().map(|d| (d.model.as_str(), d.texture.as_deref())), Some(("dd004", Some("dd0043"))));
    for bad in ["disk=mh001", "disk=../x", "disk=dd004+../x", "disk="] { assert!(figure::parse_figure(&format!("avatar:mh001,{bad}")).is_err(), "{bad}") }
    let names = |model: &mut Model| {
        let mut out = vec![];
        model.each_frame(&mut |fr| for i in &fr.items { if let FrameItem::Mesh(m) = i { out.push(String::from_utf8_lossy(&m.name).to_string()) } });
        out
    };
    // Donors whose disk is the common `duel_disc_DA_obj` frame (np005), its numbered twin (np002's `1`), or `duel_disc1` (np000).
    for body in [5, 2, 0, 3] {
        let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
        let mut before = Model::parse(&donor).unwrap();
        let (built, textures) = figure::compose(&donor, &read, &f).unwrap_or_else(|e| panic!("np{body:03}: {e}"));
        let mut model = Model::parse(&built).unwrap();
        assert_eq!(model.encode(), built);
        let (was, now) = (names(&mut before), names(&mut model));
        assert!(was.iter().any(|n| n == "opt00_disk_bandShape" || n == "polySurfaceShape7" || n.starts_with("opt00_disk")), "np{body:03} had a disk {was:?}");
        assert!(now.iter().any(|n| n == "polySurfaceShape6"), "np{body:03}: the arc disk's field is worn: {now:?}");
        assert!(!now.iter().any(|n| n == "opt00_disk_root_dish" || n == "opt00_disk_deck_card"), "np{body:03}: the donor's own disk is gone: {now:?}");
        assert!(textures.iter().any(|(n, _)| n == "dd0043.png"), "np{body:03}: {:?}", textures.iter().map(|t| &t.0).collect::<Vec<_>>());
        assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53);
        // The donor's hands and cards stay.
        assert!(now.iter().any(|n| n.starts_with("opt11_goo_L")) && now.iter().any(|n| n.starts_with("opt01_tefuda")));
        // Every weighted joint is a frame.
        let (parents, weighted) = joints_of(&mut model);
        assert!(weighted.iter().all(|w| parents.contains_key(w)), "np{body:03}");
        for j in [b"disc_arc_01".as_slice(), b"disc_arc_02", b"disc_arc_03"] { assert!(parents.contains_key(j), "np{body:03} {}", String::from_utf8_lossy(j)) }
    }
    // The disk's new frames take the avatar master's keys where the donor has none, and the donor's where it does.
    let donor = read("data/model/np005.mdl").unwrap();
    let (built, _) = figure::compose(&donor, &read, &f).unwrap();
    let model = Model::parse(&built).unwrap();
    let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
    for name in [b"opt00_disk_arc_arm".as_slice(), b"opt00_disk_arc_field", b"opt09_tefuda_DD".as_slice()] {
        let n = sets.iter().filter(|a| a.items.iter().any(|i| matches!(i, AnimationItem::Joint(j, _) if j == name || j.ends_with(&[b"_".as_slice(), name].concat())))).count();
        assert_eq!(n, 53, "{} is keyed in every set", String::from_utf8_lossy(name));
    }
    // A figure with no disk keeps the donor's.
    let (plain, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,mf001,mb001").unwrap()).unwrap();
    assert!(names(&mut Model::parse(&plain).unwrap()).iter().any(|n| n == "polySurfaceShape7"));
}
