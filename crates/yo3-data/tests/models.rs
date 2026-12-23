//! The game's 3D models (`mdl.rs`): every NPC body and avatar part reads and writes back byte-identical, and the
//! mannequin (`doll.rs`) builds on a donor body and reads back. Needs the game's files.
use yo3_data::{Ypk, default_game_dir, doll, mdl::{FrameItem, MeshPart, Model, Top}};

fn game() -> Option<Ypk> {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    Ypk::open(dir.join("package/data002.ypk")).ok()
}

/// Whether Dartz's models are here: `assets/konami-based/` may be deleted, and his own tests with it.
fn dartz_is_here() -> bool {
    yo3_data::figure::own_part_names().iter().any(|n| n == "dz_face")
}

/// Dartz's files are built from the shipped data whether his models are here or `assets/konami-based/` was deleted: his own, or the mannequin's.
#[test]
fn dartz_is_built_with_his_models_and_without_them() {
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let mut added = yo3_data::added::Added::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine")).unwrap();
    added.npcs.retain(|n| n.name == "Dartz");
    let files = yo3_data::added::npc_files(&read, &added).unwrap();
    let has = |name: &str| files.iter().any(|(n, bytes)| n == name && !bytes.is_empty());
    assert!(has("data/model/np025/np025.mdl") && has("data/npc/npcsel025.png") && (0..5).all(|k| has(&format!("data/face/np025f{k}.png"))));
    assert_eq!(has("data/model/np025/dz_face.png"), dartz_is_here());
    assert_eq!(has("data/model/np025/doll.png"), !dartz_is_here());
}

/// Every NPC's figure names parts we have, or none of ours is here and it falls back to the mannequin: a character whose folder was
/// deleted, never one mistyped part.
#[test]
fn every_npcs_own_parts_are_here_or_it_stands_on_the_mannequin() {
    let have = yo3_data::figure::own_part_names();
    let added = yo3_data::added::Added::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine")).unwrap();
    for npc in &added.npcs {
        let Some(figure) = npc.figure.as_deref().filter(|f| f.starts_with("avatar:")) else { continue };
        let worn = yo3_data::figure::or_mannequin(figure);
        for name in worn.split(',').filter_map(|i| i.split_once("own:")).map(|(_, n)| n.split(['+', '~']).next().unwrap()) {
            assert!(have.iter().any(|h| h == name), "{}: no part {name} in crates/yo3-data/assets", npc.name);
        }
    }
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
    let view = render::View { outline: 0.0, set: Some(46), centre: [0.0, 88.0], height: 190.0, turn: 0.0, width_px: 90, height_px: 180 };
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

/// `portrait=close` frames a character as the game frames its own (read off `np###f0.png` and `npcsel###.png` 2026-12-23): the head fills a
/// duel face, on the game's wine red to orange, the hair cut off at the top; the portrait is empty above row 47 and from row 432 down.
#[test]
fn a_close_portrait_is_framed_as_the_games_own() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let decode = |png: &[u8]| {
        let mut d = png::Decoder::new(png);
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info().unwrap();
        let mut px = vec![0; r.output_buffer_size()];
        r.next_frame(&mut px).unwrap();
        px
    };
    assert!(figure::parse_figure("avatar:mh081,portrait=far").is_err());
    // How many pixels of a face are the figure: the ones that are not the background of an empty column's row.
    let filled = |face: &[u8]| {
        let near = |a: &[u8], b: [f32; 3]| (0..3).all(|c| (a[c] as f32 - b[c]).abs() < 6.0);
        (0..128 * 128).filter(|i| { let y = (i / 128) as f32 / 128.0; !near(&face[i * 4..], [135.0 + 59.0 * y, 42.0 + 33.0 * y, 64.0 - 42.0 * y]) }).count() as f32 / 16384.0
    };
    if !dartz_is_here() { return }
    let game_fill = filled(&decode(&read("data/face/np005f0.png").unwrap()));
    let f = figure::parse_figure("avatar:own:dz_outfit,own:dz_face,own:dz_hair,own:dz_acc,disk=own:dz_disk,hands=own:dz_hands,portrait=close").unwrap();
    let (portrait, faces) = figure::portraits(&donor, &read, &f).unwrap();
    let ours = filled(&decode(&faces[0]));
    assert!((ours - game_fill).abs() < 0.15, "Dartz fills {ours:.2} of his face's picture, Pegasus {game_fill:.2}");
    let px = decode(&portrait);
    let row = |y: usize| px[y * 512 * 4..(y + 1) * 512 * 4].chunks(4).filter(|p| p[3] > 0).count();
    assert!((0..47).chain(432..512).all(|y| row(y) == 0), "nothing outside the game's rows");
    assert!(row(48) > 0 && row(431) > 200, "cut at the hair and at the chest: {} {}", row(48), row(431));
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

#[test]
fn a_figure_wears_a_character_set_in_the_new_items_own_files() {
    use yo3_data::{added, figure};
    let Some(ypk) = game() else { return };
    let game_read = |name: &str| ypk.read(name).ok().flatten();
    let all = added::Added::parse(include_str!("../../../engine/added-cards.json")).unwrap();
    let dartz = all.character_sets.iter().find(|s| s.name == "dartz").expect("the Dartz set");
    let only = added::Added { avatar_items: all.avatar_items.clone(), character_sets: all.character_sets.clone(), ..Default::default() };
    // The items' files as the launcher makes them, served beside the game's, as `npc_files` does.
    let files: std::collections::HashMap<String, Vec<u8>> = added::avatar_files(&game_read, &only).unwrap().into_iter().collect();
    let read = |name: &str| files.get(name).cloned().or_else(|| game_read(name));
    let spec = added::expand_sets("avatar:set=dartz,scale=0.95", &only).unwrap();
    let hair = only.avatar_items.iter().find(|i| i.id == dartz.items[0]).unwrap();
    assert!(spec.contains(&format!("{}+{}", hair.model, hair.texture)), "{spec}");
    let parts = figure::parse_figure(&spec).unwrap();
    let (built, textures) = figure::compose(&game_read_donor(&ypk), &read, &parts).unwrap();
    let model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built);
    let names: Vec<&str> = textures.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&format!("{}.png", hair.texture).as_str()), "the hair's recoloured texture is the figure's: {names:?}");
    assert!(textures.iter().all(|(_, png)| png.starts_with(b"\x89PNG")));
}

#[test]
fn a_figures_motion_binds_a_face_joint_the_donor_lacks_where_the_designers_rig_has_it() {
    use yo3_data::{figure, render};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    // np005 (Pegasus) weights R_eye and not L_eye, and the doll weights neither: the figure's motion handed to Blender
    // (examples/figure_motion.rs) had no bind for L_eye and threw a face weighted to it 17 units off its head (2026-11-30)
    let (built, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:own:doll,hands=own:doll").unwrap()).unwrap();
    let model = Model::parse(&built).unwrap();
    let faces: Vec<Model> = ["data/avatar/mf001.mdl", "data/avatar/ff000.mdl"].iter().map(|n| Model::parse(&read(n).unwrap()).unwrap()).collect();
    let rig = render::rig_inverse_binds(&model, &Model::parse(&donor).unwrap(), &faces);
    let place = |joint: &[u8]| render::bind_position(&rig[joint]);
    let ([lx, ly, lz], [rx, ry, rz]) = (place(b"L_eye"), place(b"R_eye"));
    assert!((lx + rx).abs() < 1e-3 && (ly - ry).abs() < 1e-3 && (lz - rz).abs() < 1e-3, "L_eye at the mirror of R_eye: {:?} {:?}", place(b"L_eye"), place(b"R_eye"));
    assert!(rig.contains_key(b"mabuta_upper".as_slice()), "the upper lid where the avatar faces bind it");
    // in the picker's stance the eye moves with the head, give or take its own small turn
    let at = |m: &[f32; 16], p: [f32; 3]| [0, 1, 2].map(|j| p[0] * m[j] + p[1] * m[4 + j] + p[2] * m[8 + j] + m[12 + j]);
    let pose = render::skin_matrices_with(&model, Some(46), Some(0.0), &rig);
    let (eye, head) = (at(&pose[b"L_eye".as_slice()], place(b"L_eye")), at(&pose[b"neck_face".as_slice()], place(b"L_eye")));
    let off = ((eye[0] - head[0]).powi(2) + (eye[1] - head[1]).powi(2) + (eye[2] - head[2]).powi(2)).sqrt();
    assert!(off < 1.5, "the left eye {off:.2} units off the head in the picker");
}

fn game_read_donor(ypk: &Ypk) -> Vec<u8> {
    ypk.read("data/model/np005.mdl").unwrap().unwrap()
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
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let files = |dir: std::path::PathBuf| std::fs::read_dir(dir).into_iter().flatten().filter_map(|e| Some(e.ok()?.path()));
    let mut on_disk: Vec<String> = files(assets.join("parts")).chain(files(assets.join("konami-based")).flat_map(files))
        .filter_map(|p| p.file_name()?.to_str()?.strip_suffix(".mdl").map(String::from)).collect();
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

/// The frame names, the joints weighted and the mesh names of a model.
type Inventory = (std::collections::HashSet<Vec<u8>>, std::collections::HashSet<Vec<u8>>, Vec<Vec<u8>>);

fn frames_and_weights(model: &mut Model) -> Inventory {
    let (mut frames, mut weighted, mut meshes) = (std::collections::HashSet::new(), std::collections::HashSet::new(), vec![]);
    model.each_frame(&mut |f| {
        frames.insert(f.name.clone());
        for item in &f.items {
            if let FrameItem::Mesh(m) = item {
                meshes.push(m.name.clone());
                for p in &m.parts { if let MeshPart::Weights(w) = p { weighted.insert(w.joint.clone()); } }
            }
        }
    });
    (frames, weighted, meshes)
}

#[test]
fn a_figure_is_built_on_every_game_body_including_the_gx_ones_and_the_twins() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    for (spec, bodies) in [("avatar:mh031,mf002,mb014", 0..25u32), ("avatar:fh001,ff010,fb102", 0..25u32)] {
        for body in bodies {
            let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
            let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap_or_else(|e| panic!("{spec} on np{body:03}: {e}"));
            let mut model = Model::parse(&built).unwrap();
            assert_eq!(model.encode(), built);
            assert_eq!(model.items.iter().filter(|i| matches!(i, Top::Animation(_))).count(), 53, "np{body:03} keeps its 53 animations");
            let (frames, weighted, meshes) = frames_and_weights(&mut model);
            // The donor's head is gone and the part's is worn; every joint a part weights is a frame, but the donor's own
            // props may weight one it has no frame for (np016's `disc_rim02`).
            assert!(meshes.iter().filter(|m| m.as_slice() == b"faceShape").count() == 1 && meshes.iter().filter(|m| m.as_slice() == b"hairShape").count() == 1, "np{body:03}");
            for joint in [&b"under"[..], b"neck", b"upper_02"] { assert!(frames.contains(joint) && weighted.contains(joint), "np{body:03}: {}", String::from_utf8_lossy(joint)) }
            // The head joint is the donor's name for it, whichever the parts call it (a weight on a name the donor lacks
            // tore the neck up the picture live).
            let head: &[u8] = if frames.contains(&b"neck_face"[..]) { b"face" } else { b"neck_face" };
            assert!(!weighted.contains(head), "np{body:03} has one head joint: {}", String::from_utf8_lossy(head));
            assert!(meshes.iter().any(|m| m.starts_with(b"opt01_tefuda")), "np{body:03}'s hand of cards stays");
        }
    }
}

#[test]
fn a_gx_bodys_mirrored_right_side_is_worn_without_flipping_the_figures_right_leg() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    // np013 binds its right-side joints turned half a circle: the part's inverse bind matrix there would flip the leg.
    let donor = read("data/model/np013.mdl").unwrap();
    let (built, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh031,mf002,mb014").unwrap()).unwrap();
    let mut model = Model::parse(&built).unwrap();
    let mut right: Vec<[u8; 64]> = vec![];
    model.each_frame(&mut |f| for item in &f.items {
        if let FrameItem::Mesh(m) = item && m.name == b"bottomShape" {
            for p in &m.parts { if let MeshPart::Weights(w) = p && w.joint == b"R_leg_01" { right.push(w.matrix) } }
        }
    });
    let donor_model = Model::parse(&donor).unwrap();
    let mut donors: Vec<[u8; 64]> = vec![];
    let mut dm = donor_model;
    dm.each_frame(&mut |f| for item in &f.items {
        if let FrameItem::Mesh(m) = item { for p in &m.parts { if let MeshPart::Weights(w) = p && w.joint == b"R_leg_01" { donors.push(w.matrix) } } }
    });
    assert!(!right.is_empty() && right.iter().all(|m| *m == donors[0]), "the part wears the donor's inverse bind matrix for R_leg_01");
}

#[test]
fn a_taller_figure_takes_the_pickers_and_the_cut_ins_cameras_out_as_far() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let camera = |spec: &str| -> Vec<f32> {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let model = Model::parse(&built).unwrap();
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        let AnimationItem::Camera(tracks) = sets[46].items.iter().find(|i| matches!(i, AnimationItem::Camera(_))).unwrap() else { unreachable!() };
        let mut out = vec![];
        for (kind, keys) in tracks {
            let at = |i: usize| f32::from_le_bytes(keys[0][2 + 4 * i..6 + 4 * i].try_into().unwrap());
            if *kind <= 1 { out.extend([at(0), at(1), at(2)]) } else { out.push(at(0)) }
        }
        out
    };
    let (standard, tall, short) = (camera("avatar:mh001,mf001,mb001"), camera("avatar:mh001,mf001,mb001,scale=1.12"), camera("avatar:mh001,mf001,mb001,scale=0.8"));
    for i in 0..6 { assert!((tall[i] - standard[i] * 1.12).abs() < 1e-3, "position and target scale with the height: {i}") }
    assert_eq!(tall[6], standard[6], "the field of view stays");
    assert_eq!(short, standard, "a smaller figure stands lower in the same camera");
}

#[test]
fn a_hair_colour_keeps_the_textures_shading_in_light_and_dark_colours() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let orange = ypk.read("data/avatar/mh0300.png").unwrap().unwrap();
    let pixels = |png: &[u8]| -> Vec<[u8; 4]> {
        let mut dec = png::Decoder::new(png);
        dec.set_transformations(png::Transformations::EXPAND);
        let mut r = dec.read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut buf).unwrap();
        let ch = if i.color_type == png::ColorType::Rgba { 4 } else { 3 };
        buf[..i.buffer_size()].chunks(ch).map(|p| [p[0], p[1], p[2], if ch == 4 { p[3] } else { 255 }]).collect()
    };
    let luma = |p: &[u8; 4]| (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) as i32;
    let orange_pixels = pixels(&orange);
    for (target, label) in [([0xe8u8, 0xd0, 0x70], "blonde"), ([0x18, 0x18, 0x20], "black"), ([0x30, 0x60, 0xd0], "blue")] {
        let out = pixels(&figure::tint(&orange, target).unwrap());
        assert_eq!(out.len(), orange_pixels.len());
        // The hair's own pixels (saturated orange) take the colour's hue: the dominant channel of the target leads.
        let hair: Vec<usize> = (0..out.len()).filter(|&i| { let p = orange_pixels[i]; p[3] > 200 && p[0] as i32 - p[2] as i32 > 60 }).collect();
        assert!(hair.len() > 1000, "{label}: {} hair pixels", hair.len());
        let mean = |c: usize| hair.iter().map(|&i| out[i][c] as f32).sum::<f32>() / hair.len() as f32;
        let want = target.iter().enumerate().max_by_key(|(_, v)| **v).unwrap().0;
        assert!((0..3).filter(|c| *c != want).all(|c| mean(want) >= mean(c) - 1.0), "{label}: mean {} {} {}", mean(0), mean(1), mean(2));
        // The picture keeps its size and its transparency (the hair's alpha is the style's own).
        assert!(hair.iter().all(|&i| out[i][3] == orange_pixels[i][3]), "{label}: alpha");
    }
    let mean_luma = |target: [u8; 3]| {
        let out = pixels(&figure::tint(&orange, target).unwrap());
        let hair: Vec<_> = out.iter().zip(&orange_pixels).filter(|(_, o)| o[3] > 200 && o[0] as i32 - o[2] as i32 > 60).map(|(p, _)| luma(p)).collect();
        hair.iter().sum::<i32>() / hair.len() as i32
    };
    let (blonde, blue, black) = (mean_luma([0xe8, 0xd0, 0x70]), mean_luma([0x30, 0x60, 0xd0]), mean_luma([0x18, 0x18, 0x20]));
    assert!(blonde > blue && blue > black, "light, mid and dark colours stay in order: {blonde} {blue} {black}");
    assert!(blonde > luma(&orange_pixels.iter().copied().find(|p| p[3] > 200 && p[0] as i32 - p[2] as i32 > 60).unwrap()) - 10, "a blonde is as light as the orange picture, which a multiply cannot reach");
}

#[test]
fn a_portrait_has_an_outline_hanging_arms_and_the_figures_own_eyes_in_every_face() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let decode = |png: &[u8]| -> (usize, usize, Vec<u8>) {
        let mut r = png::Decoder::new(png).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut buf).unwrap();
        (i.width as usize, i.height as usize, buf[..i.buffer_size()].to_vec())
    };
    let donor = read("data/model/np003.mdl").unwrap();
    let f = figure::parse_figure("avatar:fh001~181420,ff050,fb201,skin=1").unwrap();
    let (portrait, faces) = figure::portraits(&donor, &read, &f).unwrap();
    let (w, h, px) = decode(&portrait);
    assert_eq!((w, h, faces.len()), (512, 512, 5));
    // A dark line on the silhouette: an opaque pixel next to a transparent one is much darker than the figure's median.
    let alpha = |x: usize, y: usize| px[(y * w + x) * 4 + 3];
    let luma = |x: usize, y: usize| { let p = &px[(y * w + x) * 4..]; 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32 };
    let edge: Vec<f32> = (1..h - 1).flat_map(|y| (1..w - 1).map(move |x| (x, y))).filter(|&(x, y)| x >= 2 && x + 2 < w && alpha(x, y) >= 200 && (alpha(x - 2, y) < 64 || alpha(x + 2, y) < 64)).map(|(x, y)| luma(x, y)).collect();
    assert!(edge.len() > 200, "{} silhouette pixels", edge.len());
    let opaque: Vec<f32> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| alpha(x, y) == 255).map(|(x, y)| luma(x, y)).collect();
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    assert!(mean(&edge) < mean(&opaque) * 0.7, "a dark outline: edge {} against figure {}", mean(&edge), mean(&opaque));
    // Five faces of one size, differing from each other.
    let pictures: Vec<_> = faces.iter().map(|p| decode(p)).collect();
    assert!(pictures.iter().all(|(w, h, _)| (*w, *h) == (128, 128)));
    assert!((1..5).all(|k| pictures[k].2 != pictures[0].2));
}

#[test]
fn the_new_faces_texture_comes_in_three_skin_tones_and_the_model_names_the_first() {
    use yo3_data::added::{self, AddedAvatarItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let item = |id, category, style: u32, from_model: &str, from_texture: &str| AddedAvatarItem {
        id, name: format!("Face {id}"), text_id: 26700 + u32::from(id), category, kind: 1, style, sub: 1, model: format!("mf{id}"), texture: format!("mf{id}t"),
        from_model: from_model.into(), from_texture: from_texture.into(), hue: 90,
    };
    let eyes = item(200, 4, 17, "mf050", "mf050");
    let added = added::Added { avatar_items: vec![eyes], ..Default::default() };
    let files: std::collections::HashMap<String, Vec<u8>> = added::avatar_files(&read, &added).unwrap().into_iter().collect();
    for tone in 0..3 {
        assert!(files[&format!("data/avatar/mf200t{tone}.png")].starts_with(b"\x89PNG"), "skin tone {tone}");
    }
    let model = Model::parse(&files["data/avatar/mf200.mdl"]).unwrap();
    let names: Vec<String> = model.items.iter().filter_map(|i| if let Top::Material(_, m) = i { Some(m.textures.iter().map(|t| String::from_utf8_lossy(t).to_string()).collect::<Vec<_>>()) } else { None }).flatten().collect();
    assert!(names.iter().any(|n| n.ends_with("mf200t0.png")), "{names:?}");
    assert!(files["data/avatar/items.txt"].starts_with(b"# the new") && String::from_utf8_lossy(&files["data/avatar/items.txt"]).contains("item 200 4 17 mf200 mf200t"));
}

/// The largest angle (radians) of a stored rotation key against the first key of its track.
fn key_angle(a: &[u8], b: &[u8]) -> f32 {
    let q = |k: &[u8]| (0..4).map(|i| f32::from_le_bytes(k[2 + 4 * i..6 + 4 * i].try_into().unwrap())).collect::<Vec<f32>>();
    let dot: f32 = q(a).iter().zip(q(b)).map(|(x, y)| x * y).sum();
    2.0 * dot.abs().min(1.0).acos()
}

#[test]
fn a_capes_swing_is_baked_into_every_set_and_the_pickers_loops() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let moving = |spec: &str| {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let model = Model::parse(&built).unwrap();
        let mut report = vec![];
        for (n, item) in model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).enumerate() {
            let mut widest = 0.0f32;
            for i in &item.items {
                let AnimationItem::Joint(name, tracks) = i else { continue };
                if !name.starts_with(b"mantL_0") { continue }
                let Some((_, keys)) = tracks.iter().find(|t| t.0 == 0) else { continue };
                for k in keys { widest = widest.max(key_angle(&keys[0], k)) }
                if n == 46 {
                    // The picker's idle loops: the last key is the first.
                    assert!(key_angle(&keys[0], keys.last().unwrap()) < 0.05, "set 46 {}", String::from_utf8_lossy(name));
                }
            }
            report.push(widest);
        }
        report
    };
    let base = "avatar:own:dartz_cape,mf041,mb012";
    let none = moving(&format!("{base},motion=none"));
    let filled = moving(base);
    let all = moving(&format!("{base},motion=bake"));
    let count = |v: &[f32]| v.iter().filter(|a| **a > 0.02).count();
    eprintln!("sets whose cape moves: none {}, fill {}, bake {}; widest swing {:.2} rad", count(&none), count(&filled), count(&all), all.iter().cloned().fold(0.0, f32::max));
    assert_eq!(count(&none), 0);
    assert!(count(&filled) > 30, "the cape moves in most sets: {}", count(&filled));
    assert!(count(&all) > 30);
    assert!(all.iter().all(|a| *a <= 1.0), "no swing past the clamp: {all:?}");
}

#[test]
fn a_duel_disk_replaces_the_donors_own_on_every_game_body() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    // dd004 is an arc disk (np005's own kind), dd007 a prefixed one with a field hand of cards, dd010 prefixed with arcs.
    for part in ["dd004+dd0043", "dd007", "dd010"] {
        let f = figure::parse_figure(&format!("avatar:mh001,mf001,mb001,disk={part}")).unwrap();
        for body in 0..25 {
            let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
            let (built, textures) = figure::compose(&donor, &read, &f).unwrap_or_else(|e| panic!("np{body:03} {part}: {e}"));
            let mut model = Model::parse(&built).unwrap();
            assert_eq!(model.encode(), built);
            let (frames, weighted, meshes) = frames_and_weights(&mut model);
            let who = format!("np{body:03} {part}");
            assert!(weighted.iter().all(|w| frames.contains(w)), "{who}: a weight names no frame");
            assert!(textures.iter().any(|(n, _)| n.starts_with(&part[..5])), "{who}: the disk's texture");
            // One hand of disk-drawn cards, the disk part's: the donor's own (loose beside its disk in np010, np012, np014...) is gone.
            for card in [b"opt09_tefuda_DD".as_slice(), b"opt10_tefuda_DD"] {
                assert_eq!(meshes.iter().filter(|m| m.starts_with(card)).count(), 1, "{who}: {}", String::from_utf8_lossy(card));
            }
            assert!(!meshes.iter().any(|m| m == b"polySurfaceShape14"), "{who}: a donor disk piece is left");
            // Every frame of the disk's hands of cards is keyed (hidden or shown) in each of the 53 sets, and no key names a frame that is gone.
            let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
            assert_eq!(sets.len(), 53, "{who}");
            for name in frames.iter().filter(|n| n.windows(9).any(|w| w == b"tefuda_DD" || w == b"tefuda_FD")) {
                let keyed = sets.iter().filter(|a| a.items.iter().any(|i| matches!(i, AnimationItem::Joint(j, _) if j == name))).count();
                assert_eq!(keyed, 53, "{who}: {}", String::from_utf8_lossy(name));
            }
            for a in &sets {
                for i in &a.items {
                    if let AnimationItem::Joint(j, _) = i && (j.windows(6).any(|w| w == b"tefuda") && !frames.contains(j)) {
                        panic!("{who}: a key for the frame {} that is gone", String::from_utf8_lossy(j));
                    }
                }
            }
        }
    }
}

#[test]
fn a_figures_head_grows_on_its_own_and_the_body_does_not() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    for bad in ["head=0.5", "head=3", "head=x"] { assert!(figure::parse_figure(&format!("avatar:mh001,mf001,mb001,{bad}")).is_err(), "{bad}") }
    let heights = |spec: &str| {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let mut model = Model::parse(&built).unwrap();
        // The highest and lowest corner of the hair/face meshes and the body's.
        let (mut head, mut body) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN));
        model.each_frame(&mut |f| for i in &f.items {
            if let FrameItem::Mesh(m) = i {
                let which = if m.name == b"hairShape" || m.name == b"faceShape" { &mut head } else if m.name.starts_with(b"bodyShape") { &mut body } else { continue };
                for c in m.positions.chunks(12) {
                    let y = f32::from_le_bytes(c[4..8].try_into().unwrap());
                    which.0 = which.0.min(y); which.1 = which.1.max(y);
                }
            }
        });
        (head, body)
    };
    let (plain_head, plain_body) = heights("avatar:mh001,mf001,mb001");
    let (big_head, big_body) = heights("avatar:mh001,mf001,mb001,head=1.4");
    assert_eq!(plain_body, big_body, "the body stays");
    let (plain, big) = (plain_head.1 - plain_head.0, big_head.1 - big_head.0);
    assert!(big > plain * 1.2 && big < plain * 1.5, "the head's height {plain} grows to {big}");
}

#[test]
fn a_womans_five_faces_differ_in_brows_lids_and_mouth_not_in_the_eyes_alone() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np003.mdl").unwrap();
    let fig = figure::parse_figure("avatar:fh001~f0e090,ff000,fb031").unwrap();
    let pixels = |png: &[u8]| {
        let mut r = png::Decoder::new(png).read_info().unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut buf).unwrap();
        buf[..i.buffer_size()].to_vec()
    };
    let faces: Vec<Vec<u8>> = (0..5).map(|k| pixels(&figure::face_picture(&donor, &read, &fig, k, 128).unwrap())).collect();
    for a in 0..5 {
        for b in a + 1..5 {
            let differing = faces[a].chunks(4).zip(faces[b].chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count();
            assert!(differing > 120, "faces {a} and {b} differ in {differing} pixels only");
        }
    }
}

#[test]
fn an_own_skirt_and_collar_bring_their_joints_and_swing_in_the_cut_ins() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let skirt = [b"skirt_L1_01".as_slice(), b"skirt_L1_02", b"skirt_L2_01", b"skirt_L2_02", b"skirt_L3_01", b"skirt_R1_01", b"skirt_R1_02", b"skirt_R2_01", b"skirt_R2_02", b"skirt_R3"];
    let collar = [b"eri_L".as_slice(), b"eri_R"];
    let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,mf001,mb001,own:robe_skirt,own:high_collar").unwrap()).unwrap();
    assert!(textures.iter().any(|(n, _)| n == "robe_skirt.png") && textures.iter().any(|(n, _)| n == "high_collar.png"));
    let mut model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built);
    let (parents, weighted) = joints_of(&mut model);
    for j in skirt.iter().chain(&collar) {
        assert!(weighted.contains(*j) && parents.contains_key(*j), "{} is weighted and a frame", String::from_utf8_lossy(j));
    }
    assert_eq!(parents[b"skirt_L1_02".as_slice()].as_deref(), Some(b"skirt_L1_01".as_slice()));
    assert_eq!(parents[b"skirt_L1_01".as_slice()].as_deref(), Some(b"group1".as_slice()));
    assert_eq!(parents[b"eri_R".as_slice()].as_deref(), Some(b"upper_02".as_slice()));
    assert!(weighted.iter().all(|w| parents.contains_key(w)), "no weight names a missing frame");
    let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
    assert_eq!(sets.len(), 53);
    for (names, label) in [(&skirt[..], "skirt"), (&collar[..], "collar")] {
        for j in names { assert!(sets.iter().all(|s| s.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, _) if n == j))), "every set keys {}", String::from_utf8_lossy(j)) }
        let swinging = sets.iter().filter(|s| s.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, t) if names.contains(&n.as_slice()) && t.iter().any(|(k, keys)| *k == 0 && keys.len() > 2)))).count();
        assert!(swinging > 25, "the {label} swings in {swinging} of 53 sets");
    }
}

#[test]
fn a_gx_donors_face_is_the_parts_not_the_donors_own_layout() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    for body in [9, 10, 12, 16, 20] {
        let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
        let (before, _) = joints_of_named(&donor, b"face");
        assert!(before.contains(b"L_eye".as_slice()), "np{body:03} has eyes of its own");
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,mf001,mb001").unwrap()).unwrap();
        let mut model = Model::parse(&built).unwrap();
        let (parents, weighted) = joints_of_named_model(&mut model);
        assert!(!parents.contains_key(b"twist".as_slice()), "np{body:03}: the donor's mouth branch is gone");
        // The lips hang from the part's mouth joint, under the head joint the donor calls `face`.
        assert_eq!(parents[b"lip_end_L_s".as_slice()].as_deref(), Some(b"mouth".as_slice()), "np{body:03}");
        assert_eq!(parents[b"mouth".as_slice()].as_deref(), Some(b"face".as_slice()), "np{body:03}");
        assert!(weighted.iter().all(|w| parents.contains_key(w)), "np{body:03}: no weight names a missing frame");
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        for j in [b"L_pupil".as_slice(), b"lip_end_L_s", b"mabuta_upper", b"mayu_inner"] {
            assert!(sets.iter().all(|s| s.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, _) if n == j))), "np{body:03}: every set keys {}", String::from_utf8_lossy(j));
        }
    }
}

/// The names under the joint `root` of a donor's skeleton.
fn joints_of_named(donor: &[u8], root: &[u8]) -> (std::collections::HashSet<Vec<u8>>, ()) {
    let model = Model::parse(donor).unwrap();
    fn find<'a>(f: &'a yo3_data::mdl::Frame, name: &[u8]) -> Option<&'a yo3_data::mdl::Frame> {
        if f.name == name { return Some(f) }
        f.items.iter().find_map(|i| if let FrameItem::Child(c) = i { find(c, name) } else { None })
    }
    fn names(f: &yo3_data::mdl::Frame, out: &mut std::collections::HashSet<Vec<u8>>) {
        out.insert(f.name.clone());
        for i in &f.items { if let FrameItem::Child(c) = i { names(c, out) } }
    }
    let mut out = std::collections::HashSet::new();
    for item in &model.items { if let Top::Frame(f) = item && f.is_skeleton() && let Some(j) = find(f, root) { names(j, &mut out) } }
    (out, ())
}

/// Every skeleton joint's parent (whatever the skeleton's name) and the weighted joints of a built model.
fn joints_of_named_model(model: &mut Model) -> (Parents, std::collections::HashSet<Vec<u8>>) {
    let mut parents: Parents = Parents::new();
    fn walk(f: &yo3_data::mdl::Frame, parent: Option<&Vec<u8>>, out: &mut Parents) {
        out.insert(f.name.clone(), parent.cloned());
        for i in &f.items { if let FrameItem::Child(c) = i { walk(c, Some(&f.name), out) } }
    }
    for item in &model.items { if let Top::Frame(f) = item && f.is_skeleton() { walk(f, None, &mut parents) } }
    let mut weighted = std::collections::HashSet::new();
    model.each_frame(&mut |fr| for i in &fr.items {
        if let FrameItem::Mesh(m) = i { for p in &m.parts { if let MeshPart::Weights(w) = p { weighted.insert(w.joint.clone()); } } }
    });
    (parents, weighted)
}

#[test]
fn an_own_part_with_new_bones_and_actions_flaps_in_every_set_and_spreads_in_the_summon() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let wings = [b"wing_L_01".as_slice(), b"wing_L_02", b"wing_R_01", b"wing_R_02"];
    let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,mf001,mb001,own:angel_wings").unwrap()).unwrap();
    assert!(textures.iter().any(|(n, _)| n == "angel_wings.png"));
    let mut model = Model::parse(&built).unwrap();
    assert_eq!(model.encode(), built);
    let (parents, weighted) = joints_of(&mut model);
    for j in wings { assert!(weighted.contains(j) && parents.contains_key(j), "{} is weighted and a frame", String::from_utf8_lossy(j)) }
    assert_eq!(parents[b"wing_L_01".as_slice()].as_deref(), Some(b"upper_02".as_slice()), "the new bone hangs from the rig's");
    assert_eq!(parents[b"wing_R_02".as_slice()].as_deref(), Some(b"wing_R_01".as_slice()));
    assert!(weighted.iter().all(|w| parents.contains_key(w)), "no weight names a missing frame");
    let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
    assert_eq!(sets.len(), 53);
    let rot = |s: &yo3_data::mdl::Animation, j: &[u8]| s.items.iter().find_map(|i| match i {
        AnimationItem::Joint(n, t) if n == j => t.iter().find(|(k, _)| *k == 0).map(|(_, keys)| keys.clone()),
        _ => None,
    });
    let frame = |k: &[u8]| u16::from_le_bytes([k[0], k[1]]);
    let w = |k: &[u8]| f32::from_le_bytes(k[2..6].try_into().unwrap());
    for (i, s) in sets.iter().enumerate() {
        for j in wings {
            let keys = rot(s, j).unwrap_or_else(|| panic!("set {i} ({}) keys {}", String::from_utf8_lossy(&s.name), String::from_utf8_lossy(j)));
            // one key a frame, from 0 to the set's end
            assert_eq!(frame(&keys[0]), 0);
            if s.name == b"summon_00c" {
                assert_eq!(keys.len(), 109, "the summon set: the loop with its own action on top");
            } else {
                // `all`: a 30-frame loop repeated over the set's length: frame 31 is frame 1 again
                assert!(keys.len() > 31 && (w(&keys[1]) - w(&keys[31])).abs() < 1e-4, "set {i}: the flap loops every 30 frames");
            }
        }
    }
    // The picker's idle (set 46, frames 1 to 91) takes three whole flaps and loops: its last key is its first
    let idle = sets[46];
    let keys = rot(idle, b"wing_L_01").unwrap();
    assert_eq!(keys.len(), 92);
    assert!((w(&keys[1]) - w(&keys[91])).abs() < 1e-4);
    // The summon spreads the wings wider than the flap ever does
    let spread = |keys: &Vec<Vec<u8>>| keys.iter().map(|k| 1.0 - w(k)).fold(0.0f32, f32::max);
    assert!(spread(&rot(sets[3], b"wing_L_02").unwrap()) > spread(&rot(idle, b"wing_L_02").unwrap()), "the summon opens the wings further than the idle flap");
}

#[test]
fn collisions_keep_a_cape_and_a_robe_out_of_the_legs_hips_and_torso() {
    use std::collections::HashSet;
    use yo3_data::{bake, figure};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let spec = "avatar:own:dartz_hair,own:dartz_cape,mf041,mb012,own:robe_skirt,disk=dd004+dd0043,motion=bake";
    let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
    let joints: Vec<Vec<u8>> = {
        let mut names = vec![];
        Model::parse(&built).unwrap().each_frame(&mut |f| if bake::is_swinging(&f.name) { names.push(f.name.clone()) });
        names
    };
    assert!(joints.iter().any(|j| j.starts_with(b"mant")) && joints.iter().any(|j| j.starts_with(b"skirt")), "{joints:?}");
    let none = HashSet::new();
    let (mut with, mut without) = (Model::parse(&built).unwrap(), Model::parse(&built).unwrap());
    bake::swing_with(&mut with, &joints, bake::Swing::All, &none, true);
    bake::swing_with(&mut without, &joints, bake::Swing::All, &none, false);
    let (a, b) = (bake::collision_report(&with, &joints), bake::collision_report(&without, &joints));
    assert!(b.inside > 200, "the cape and the robe do pass into the body without collisions: {b:?}");
    assert!(a.inside * 10 <= b.inside && a.deepest < b.deepest * 0.7, "with them: {a:?}, without: {b:?}");
    assert_eq!(with.encode(), { let mut again = Model::parse(&built).unwrap(); bake::swing_with(&mut again, &joints, bake::Swing::All, &none, true); again.encode() }, "deterministic");
}

/// The RGBA pixels of a PNG.
fn rgba(png: &[u8]) -> Vec<u8> {
    let mut r = png::Decoder::new(png).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    let i = r.next_frame(&mut buf).unwrap();
    buf[..i.buffer_size()].to_vec()
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count()
}

#[test]
fn an_own_face_is_a_face_and_names_its_expression_textures() {
    use yo3_data::figure::{self, is_face, own_expression};
    for yes in ["mf041", "ff000", "own:dartz_face", "own:face"] { assert!(is_face(yes), "{yes}") }
    for no in ["mh001", "own:dartz_hair", "own:facelift", "own:interface_x", "gl001"] { assert!(!is_face(no), "{no}") }
    assert_eq!(own_expression("own:sample_face", 1).as_deref(), Some("sample_face_smile"));
    assert_eq!(own_expression("own:sample_face", 4).as_deref(), Some("sample_face_closed"));
    assert_eq!(own_expression("own:sample_face", 0), None, "the neutral face is the part's own texture");
    assert_eq!(own_expression("own:sample_face", 5), None);
    assert_eq!(own_expression("own:dartz_hair", 1), None, "a part with no expression textures");
    assert_eq!(own_expression("mf041", 1), None, "a game face is swapped, not retextured");
    assert!(figure::parse_figure("avatar:own:sample_face,faces=pose").unwrap().pose_faces);
    assert!(!figure::parse_figure("avatar:own:sample_face").unwrap().pose_faces);
    assert!(figure::parse_figure("avatar:own:sample_face,faces=swap").is_err());
}

#[test]
fn an_own_face_keeps_itself_in_the_five_duel_faces_with_its_own_textures() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    // With its texture for each expression the face wears it (the same mesh), and no game face replaces it.
    let fig = figure::parse_figure("avatar:mh001,own:sample_face,mb001").unwrap();
    let faces: Vec<Vec<u8>> = (0..5).map(|k| rgba(&figure::face_picture(&donor, &read, &fig, k, 128).unwrap())).collect();
    for a in 0..5 {
        for b in a + 1..5 { assert!(differing(&faces[a], &faces[b]) > 20, "faces {a} and {b} differ in {} pixels only", differing(&faces[a], &faces[b])) }
    }
    // The texture the smile uses is the part's `sample_face_smile.png`, composed in place of the neutral one.
    let smile = fig.with_face_texture("sample_face_smile");
    let (_, textures) = figure::compose(&donor, &read, &smile).unwrap();
    let names: Vec<&str> = textures.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"sample_face_smile.png") && !names.contains(&"sample_face.png"), "{names:?}");
    // `faces=pose` poses the face joints instead: the faces differ from the textured ones and among themselves (the mouth and lids move).
    let posed = figure::parse_figure("avatar:mh001,own:sample_face,mb001,faces=pose").unwrap();
    let moved: Vec<Vec<u8>> = (0..5).map(|k| rgba(&figure::face_picture(&donor, &read, &posed, k, 128).unwrap())).collect();
    assert_eq!(moved[0], faces[0], "the neutral face is the same either way");
    for k in 1..5 {
        assert!(differing(&moved[k], &moved[0]) > 10, "posed face {k} differs from the neutral one in {} pixels only", differing(&moved[k], &moved[0]));
        assert!(differing(&moved[k], &faces[k]) > 10, "posed face {k} differs from its textured one");
    }
}

/// A man's own face is not torn by its expressions: the women's moves (`MOUTH`) folded Dartz's smile into a V and split his open mouth
/// into a crack far taller than wide.
#[test]
fn an_own_faces_expressions_keep_the_mouth_a_mouth() {
    use yo3_data::figure;
    if !dartz_is_here() { return }
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let fig = figure::parse_figure("avatar:own:dz_outfit,own:dz_face,own:dz_hair,own:dz_acc,disk=own:dz_disk,hands=own:dz_hands,scale=1.0,width=1.0").unwrap();
    const PX: usize = 512;
    // The mouth's ink (its line, teeth and inside: neither skin nor the skin's shadow) round where it is drawn, in the head's units.
    let (col, row) = (|x: f32| ((x / 48.0 + 0.5) * PX as f32) as usize, |y: f32| ((179.0 - y) / 48.0 * PX as f32) as usize);
    for k in 0..5 {
        let face = rgba(&figure::face_picture(&donor, &read, &fig, k, PX).unwrap());
        let (mut x, mut y) = ((usize::MAX, 0), (usize::MAX, 0));
        for r in row(150.7)..row(148.7) {
            for c in col(-4.6)..col(-0.4) {
                let p = &face[(r * PX + c) * 4..][..3];
                if p.iter().map(|&v| v as u32).sum::<u32>() < 400 || p.iter().all(|&v| v > 195) {
                    x = (x.0.min(c), x.1.max(c)); y = (y.0.min(r), y.1.max(r));
                }
            }
        }
        assert!(x.0 < x.1, "face {k}: no mouth");
        let (w, h) = ((x.1 - x.0 + 1) as f32 * 48.0 / PX as f32, (y.1 - y.0 + 1) as f32 * 48.0 / PX as f32);
        assert!(w > 2.0 && w > h * 1.2, "face {k}: the mouth is {w:.2} wide and {h:.2} high");
    }
}

#[test]
fn an_own_face_weighted_to_the_face_detail_joints_composes_on_the_donor_and_the_joints_are_keyed_in_every_set() {
    use yo3_data::{figure, mdl::AnimationItem};
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    for body in [5, 9, 16] {
        let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure("avatar:mh001,own:sample_face,mb001").unwrap()).unwrap();
        let mut model = Model::parse(&built).unwrap();
        assert_eq!(model.encode(), built);
        let (parents, weighted) = joints_of_named_model(&mut model);
        for j in ["L_eye", "R_eye", "mabuta_upper", "mabuta_lower", "mayu_inner", "mayu_outer", "ago", "lip_up_cent_s", "lip_end_L_s", "lip_end_R_s", "lip_low_cent_s"] {
            assert!(weighted.contains(j.as_bytes()) && parents.contains_key(j.as_bytes()), "np{body:03}: {j} is weighted and a frame");
        }
        assert!(weighted.iter().all(|w| parents.contains_key(w)), "np{body:03}: no weight names a missing frame");
        let sets: Vec<_> = model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        assert_eq!(sets.len(), 53);
        for j in ["mabuta_upper", "lip_end_L_s", "ago", "L_eye"] {
            assert!(sets.iter().all(|s| s.items.iter().any(|i| matches!(i, AnimationItem::Joint(n, _) if n == j.as_bytes()))), "np{body:03}: every set keys {j}");
        }
    }
}

#[test]
fn a_figure_wears_accessory_and_glasses_parts_of_the_game_and_of_its_own_on_every_kind_of_donor() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let worn = |body: u32, spec: &str| {
        let donor = read(&format!("data/model/np{body:03}.mdl")).unwrap();
        let (built, textures) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
        let mut model = Model::parse(&built).unwrap();
        assert_eq!(model.encode(), built, "np{body:03} {spec}");
        let mut meshes = vec![];
        model.each_frame(&mut |f| for i in &f.items { if let FrameItem::Mesh(m) = i { meshes.push(String::from_utf8_lossy(&m.name).to_string()) } });
        let (parents, weighted) = joints_of_named_model(&mut model);
        assert!(weighted.iter().all(|w| parents.contains_key(w)), "np{body:03} {spec}: no weight names a missing frame");
        (meshes, textures.into_iter().map(|(n, _)| n).collect::<Vec<_>>())
    };
    for body in [5, 9, 16, 19] {
        // The game's glasses and its facial accessory together: both meshes and both textures.
        let (meshes, textures) = worn(body, "avatar:mh001,mf001,mb001,gl002,ma205");
        assert!(meshes.iter().any(|m| m == "glassesShape") && meshes.iter().any(|m| m == "higeShape"), "np{body:03}: {meshes:?}");
        assert!(textures.iter().any(|t| t == "gl0020.png") && textures.iter().any(|t| t == "ma2050.png"), "np{body:03}: {textures:?}");
        // One of ours, weighted to the head joint, with its own texture.
        let (meshes, textures) = worn(body, "avatar:mh001,mf001,mb001,own:sample_glasses");
        assert!(meshes.iter().any(|m| m == "sample_glasses"), "np{body:03}: {meshes:?}");
        assert!(textures.iter().any(|t| t == "sample_glasses.png"), "np{body:03}: {textures:?}");
    }
    // A woman's mask on a woman's body (fa200's material is a `glassMaterial`).
    let (meshes, _) = worn(3, "avatar:fh041,ff000,fb200,fa200,gl002");
    assert!(meshes.iter().any(|m| m == "maskShape") && meshes.iter().any(|m| m == "glassesShape"), "{meshes:?}");
}

#[test]
fn glasses_show_in_the_picker_render_and_the_portrait() {
    use yo3_data::figure;
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let bare = figure::parse_figure("avatar:mh001,mf001,mb001").unwrap();
    let (plain, _) = figure::portraits(&donor, &read, &bare).unwrap();
    for with in ["avatar:mh001,mf001,mb001,gl002", "avatar:mh001,mf001,mb001,own:sample_glasses"] {
        let (glassed, faces) = figure::portraits(&donor, &read, &figure::parse_figure(with).unwrap()).unwrap();
        let (a, b) = (rgba(&plain), rgba(&glassed));
        assert!(differing(&a, &b) > 150, "{with}: the portrait differs in {} pixels only", differing(&a, &b));
        assert_eq!(faces.len(), 5);
    }
}

#[test]
fn a_figures_own_janken_hands_replace_the_donors_six_under_their_names() {
    use yo3_data::figure;
    assert!(figure::parse_figure("avatar:own:doll,hands=own:doll").unwrap().hands.is_some());
    assert!(figure::parse_figure("avatar:own:doll,hands=own").unwrap().own_hands);
    assert!(figure::parse_figure("avatar:own:doll,hands=../x").is_err());
    let Some(ypk) = game() else { return };
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let janken = ["opt11_goo_LShape", "opt12_goo_RShape", "opt13_choki_LShape", "opt14_choki_RShape", "opt15_par_LShape", "opt16_par_RShape"];
    // Per hand mesh: its corners' count and the joints it is weighted to.
    let hands = |figure_line: &str| {
        let (built, _) = figure::compose(&donor, &read, &figure::parse_figure(figure_line).unwrap()).unwrap();
        let mut out: Vec<(String, usize, std::collections::BTreeSet<String>)> = vec![];
        Model::parse(&built).unwrap().each_frame(&mut |f| for item in &f.items {
            if let FrameItem::Mesh(m) = item && janken.iter().any(|j| j.as_bytes() == m.name.as_slice()) {
                let joints = m.parts.iter().filter_map(|p| if let MeshPart::Weights(w) = p { Some(String::from_utf8_lossy(&w.joint).into_owned()) } else { None }).collect();
                out.push((String::from_utf8_lossy(&m.name).into_owned(), m.positions.len() / 12, joints));
            }
        });
        out.sort();
        out
    };
    let game_hands = hands("avatar:own:doll");
    let doll_hands = hands("avatar:own:doll,hands=own:doll");
    // Each of the six once (the animations show and hide them by name), the doll's in place of the donor's.
    assert_eq!(doll_hands.iter().map(|h| h.0.as_str()).collect::<Vec<_>>(), { let mut j = janken.map(|s| s.to_string()).to_vec(); j.sort(); j });
    assert_eq!(game_hands.len(), 6);
    for (doll, game) in doll_hands.iter().zip(&game_hands) {
        assert_ne!(doll.1, game.1, "{} is the doll's own mesh", doll.0);
        let side = if doll.0.contains("_L") { "L_hand" } else { "R_hand" };
        assert!(doll.2.iter().all(|j| j.starts_with(side)), "{} moves with {side}: {:?}", doll.0, doll.2);
    }
    assert!(hands("avatar:own:doll,hands=own").is_empty(), "hands=own keeps none of the donor's");
}
