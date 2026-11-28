//! A custom NPC's body made of the game's own player avatar parts (hair, face, body: `data/avatar/mh001.mdl`...) on an
//! NPC body's skeleton and its 53 animations. The parts are skinned meshes weighted to joints with the names the NPC
//! bodies share (the same 172-unit bind pose), so the donor keeps its skeleton, animations, duel disk and cards, loses its
//! own head and body, and wears the parts' meshes. Built on the player's machine from their own game files.
//!
//! A figure is written `avatar:PART[+TEXTURE],PART[+TEXTURE]...` (`avatar:mh001+mh0100,mf001,mb001+mb0010`): a part is a
//! file in `data/avatar/` without its extension and its texture another PNG there that replaces the one the part's
//! material names (the client picks the colour variants itself; an NPC's model names its textures). `scale=0.9` makes
//! the figure that much of the donor's height (about 172 units, feet at y 0) and `width=1.15` stretches it across and
//! through its width (x and z) on top of that: a build ([`MAX_SCALE`]; above 1 the model's cameras are taken out as far, [`scale_cameras`]).

use crate::mdl::{Animation, AnimationItem, Frame, FrameItem, Material, MaterialRef, MeshPart, Model, Name, Top};
use std::collections::{HashMap, HashSet};

/// The prefix of a figure that is made of avatar parts.
pub const PREFIX: &str = "avatar:";
/// The prefix of a part that is ours rather than the game's (`avatar:own:dartz_hair,...`): a model made in Blender and
/// converted by `tools/models/gltf-to-mdl.py`, shipped in `assets/parts/` ([`own_part`]).
pub const OWN: &str = "own:";

/// Our own parts: (name, the part's `.mdl`, its textures by file name).
type OwnPart = (&'static str, &'static [u8], &'static [(&'static str, &'static [u8])]);
const OWN_PARTS: &[OwnPart] = &[
    ("dartz_hair", include_bytes!("../assets/parts/dartz_hair.mdl"), &[("dartz_hair.png", include_bytes!("../assets/parts/dartz_hair.png"))]),
];

/// A file of an own part by the path [`compose`] asks for: `data/avatar/own:NAME.mdl` or its texture.
fn own_part(path: &str) -> Option<Vec<u8>> {
    let file = path.strip_prefix("data/avatar/own:")?;
    for (name, mdl, textures) in OWN_PARTS {
        if file == format!("{name}.mdl") { return Some(mdl.to_vec()) }
        if let Some((_, png)) = textures.iter().find(|(t, _)| file == format!("{name}/{t}")) { return Some(png.to_vec()) }
    }
    None
}
/// The donor's meshes that are its head and body: the parts bring theirs.
const DROP: [&[u8]; 8] =
    [b"bodyShape", b"faceShape", b"hairShape", b"eyesShape", b"millenniumeyeShape", b"ha_upperShape", b"ha_lowerShape", b"kuchiShape"];
/// A part's frames that are the janken hands: the donor keeps its own (the animations show and hide them by name).
const KEEP_DONOR: [&[u8]; 1] = [b"hands"];
/// The head joint is `neck_face` in np000-np008 and `face` in the GX bodies and the twins; the parts use both (the faces
/// weight `neck_face`, the hair `face`) and their inverse bind matrices differ by under 0.1 units. A weight takes the
/// name the donor has.
const RENAME: [(&[u8], &[u8]); 2] = [(b"face", b"neck_face"), (b"neck_face", b"face")];

/// One part of a figure: `data/avatar/{model}.mdl`, the texture that replaces its material's, and a colour its main
/// texture is turned towards (hair, clothes: [`tint`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub model: String,
    pub texture: Option<String>,
    pub tint: Option<[u8; 3]>,
}

/// A figure: its parts and which of the avatar master's animation files (`mmaster_a`, `_b`, `_e`: the same 53 sets as an
/// NPC body's, in the same order, with every joint animated) lends the joints it adds (a cape, a skirt, a collar) their
/// motion. `avatar:mh001,mf001,mb007,motion=a`; `motion=none` leaves them at rest; absent: `a`.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub parts: Vec<Part>,
    /// The skin tone (0-2: the digit that ends the face and body skin textures `mf0010`...), the parts' own when absent.
    pub skin: Option<u8>,
    /// The eyes' texture (`me0100`, `fe0200`) in place of the face's own.
    pub eyes: Option<String>,
    pub motion: Option<char>,
    /// The height as a multiple of the donor's, 1 when absent.
    pub scale: f32,
    /// The width (x and z) as a multiple of the height's, 1 when absent.
    pub width: f32,
}

/// The tallest a figure can stand. The picker, the talk and the cut-ins take their camera from keys of the model's animation
/// sets, placed for the donor's height, so a taller figure's keys are scaled with it ([`scale_cameras`]): live
/// (2026-11-28) its head stays in frame at 1.12 (Dartz), 1.1 and 1.06 with spiky or long hair; past 1.3 the figure's
/// reach (the card held to the disk) is the next limit.
pub const MAX_SCALE: f32 = 1.3;
/// The smallest height and the width limits `scale` and `width` accept: past them the animations' reach (a card held
/// to the disk, the arm to the face) no longer meets.
pub const MIN_SCALE: f32 = 0.6;
pub const WIDTH: std::ops::RangeInclusive<f32> = 0.7..=1.4;

/// The parts of `avatar:mh001+mh0100,mf001,mb001+mb0010`.
pub fn parse(figure: &str) -> Result<Vec<Part>, String> {
    parse_figure(figure).map(|f| f.parts)
}

/// The figure `avatar:mh001+mh0100,mf001,mb001+mb0010,motion=b`.
pub fn parse_figure(figure: &str) -> Result<Figure, String> {
    let list = figure.strip_prefix(PREFIX).ok_or_else(|| format!("{figure:?} is not an avatar figure"))?;
    let name_ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let (mut parts, mut motion, mut scale, mut width, mut skin, mut eyes) = (vec![], Some('a'), 1.0f32, 1.0f32, None, None);
    for item in list.split(',') {
        if let Some(v) = item.strip_prefix("skin=") {
            skin = Some(v.parse::<u8>().ok().filter(|s| *s <= 2).ok_or_else(|| format!("skin={v:?} (0 to 2)"))?);
            continue;
        }
        if let Some(v) = item.strip_prefix("eyes=") {
            if !name_ok(v) || !(v.starts_with("me") || v.starts_with("fe")) { return Err(format!("eyes={v:?} (a texture me0000, fe0100...)")) }
            eyes = Some(v.to_string());
            continue;
        }
        if let Some(v) = item.strip_prefix("scale=") {
            scale = v.parse().ok().filter(|s| (MIN_SCALE..=MAX_SCALE).contains(s)).ok_or_else(|| format!("scale={v:?} ({MIN_SCALE} to {MAX_SCALE})"))?;
            continue;
        }
        if let Some(v) = item.strip_prefix("width=") {
            width = v.parse().ok().filter(|s| WIDTH.contains(s)).ok_or_else(|| format!("width={v:?} ({} to {})", WIDTH.start(), WIDTH.end()))?;
            continue;
        }
        if let Some(m) = item.strip_prefix("motion=") {
            motion = match m { "none" => None, "a" | "b" => m.chars().next(), _ => return Err(format!("motion={m:?} (a, b or none)")) };
            continue;
        }
        let (item, tint) = match item.split_once('~') {
            Some((i, t)) => (i, Some(parse_colour(t).ok_or_else(|| format!("the tint {t:?} is not six hex digits"))?)),
            None => (item, None),
        };
        let (model, texture) = match item.split_once('+') { Some((m, t)) => (m, Some(t)), None => (item, None) };
        if !name_ok(model.strip_prefix(OWN).unwrap_or(model)) || texture.is_some_and(|t| !name_ok(t)) {
            return Err(format!("the part {item:?} is not a file name of data/avatar"));
        }
        parts.push(Part { model: model.into(), texture: texture.map(Into::into), tint });
    }
    if parts.is_empty() { return Err("a figure with no parts".into()) }
    Ok(Figure { parts, skin, eyes, motion, scale, width })
}

fn frame_names(frame: &Frame, out: &mut HashSet<Name>) {
    out.insert(frame.name.clone());
    for item in &frame.items {
        if let FrameItem::Child(c) = item { frame_names(c, out) }
    }
}

fn find_mut<'a>(frame: &'a mut Frame, name: &[u8]) -> Option<&'a mut Frame> {
    if frame.name == name { return Some(frame) }
    for item in &mut frame.items {
        if let FrameItem::Child(c) = item && let Some(found) = find_mut(c, name) { return Some(found) }
    }
    None
}

fn has_mesh(frame: &Frame) -> bool {
    frame.items.iter().any(|i| match i { FrameItem::Mesh(_) => true, FrameItem::Child(c) => has_mesh(c), _ => false })
}

/// A joint only the duel's props are weighted to: the disk (`disc_root`, `disk_arc_piv`), a card in hand, the janken hands.
fn is_prop_joint(joint: &[u8]) -> bool {
    [&b"disc_"[..], b"disk_", b"card_", b"R_hand", b"L_hand"].iter().any(|p| joint.starts_with(p))
}

/// Whether a donor's mesh is its head or body: one of `DROP`, or any other (the GX bodies' `kao`, `karada5`, `udewa`...)
/// that is weighted to a joint other than a prop's. The `opt` meshes (hands, cards, disk) stay.
fn is_body_mesh(mesh: &crate::mdl::Mesh) -> bool {
    if DROP.contains(&mesh.name.as_slice()) { return true }
    let weighted = |f: &dyn Fn(&[u8]) -> bool| mesh.parts.iter().any(|p| matches!(p, MeshPart::Weights(w) if f(&w.joint)));
    // An `opt` mesh is a prop (hands, cards, disk), unless it is weighted to the hips or head (np016's side hair `opt30_kami_L`).
    if mesh.name.starts_with(b"opt") { return weighted(&|j| [&b"under"[..], b"face", b"neck", b"neck_face", b"hair_root", b"hair_01"].contains(&j)) }
    weighted(&|j| !is_prop_joint(j))
}

/// Removes the meshes named in `DROP` and then every frame left with nothing in it (a head's frames: not a skeleton's).
fn strip(frame: &mut Frame) {
    frame.items.retain(|i| !matches!(i, FrameItem::Mesh(m) if is_body_mesh(m)));
    for item in &mut frame.items {
        if let FrameItem::Child(c) = item { strip(c) }
    }
    frame.items.retain(|i| !matches!(i, FrameItem::Child(c) if !c.items.iter().any(|j| !matches!(j, FrameItem::Matrix(_) | FrameItem::Identity))));
}

/// Points every mesh's named materials at the part's renamed ones.
fn rename_materials(frame: &mut Frame, model: &str) {
    for item in &mut frame.items {
        match item {
            FrameItem::Mesh(m) => for p in &mut m.parts {
                if let MeshPart::Materials { materials, .. } = p {
                    for r in materials { if let MaterialRef::Named(n) = r && !n.eq_ignore_ascii_case(b"lambert1") { n.extend(format!("_{model}").bytes()) } }
                }
            },
            FrameItem::Child(c) => rename_materials(c, model),
            _ => {}
        }
    }
}

fn weights_of(frame: &mut Frame, f: &mut impl FnMut(&mut crate::mdl::Weights)) {
    for item in &mut frame.items {
        match item {
            FrameItem::Mesh(m) => for p in &mut m.parts { if let MeshPart::Weights(w) = p { f(w) } },
            FrameItem::Child(c) => weights_of(c, f),
            _ => {}
        }
    }
}

/// Each joint's parent and its matrix frame items in a skeleton (a part carries the full one).
type Skeleton = HashMap<Name, (Option<Name>, Vec<FrameItem>)>;

fn skeleton(model: &Model) -> Skeleton {
    fn walk(frame: &Frame, parent: Option<&Name>, out: &mut Skeleton) {
        let matrices = frame.items.iter().filter(|i| matches!(i, FrameItem::Matrix(_) | FrameItem::Identity)).cloned().collect();
        out.entry(frame.name.clone()).or_insert((parent.cloned(), matrices));
        for item in &frame.items {
            if let FrameItem::Child(c) = item { walk(c, Some(&frame.name), out) }
        }
    }
    let mut out = HashMap::new();
    for item in &model.items {
        if let Top::Frame(f) = item && f.is_skeleton() { walk(f, None, &mut out) }
    }
    out
}

/// A built figure: the model and the textures it names (file name, PNG).
pub type Built = (Vec<u8>, Vec<(String, Vec<u8>)>);

/// The figure `parts` wear on `donor` (a game NPC body's `.mdl`): the model, and the textures it names (file name, PNG)
/// read from `data/avatar/`. `read` gives a game file by its path (`data/avatar/mh001.mdl`).
pub fn compose(donor: &[u8], read: &impl Fn(&str) -> Option<Vec<u8>>, figure: &Figure) -> Result<Built, String> {
    let parts = &figure.parts;
    let own_or_game = |path: &str| own_part(path).or_else(|| read(path));
    let read = &own_or_game;
    let mut model = Model::parse(donor)?;
    // The donor's inverse bind matrices by joint: our own parts are skinned on Blender's bones, whose orientations are not
    // the donor's, so they wear the donor's.
    let mut bind: HashMap<Name, [u8; 64]> = HashMap::new();
    model.each_frame(&mut |f| for item in &f.items {
        if let FrameItem::Mesh(m) = item { for p in &m.parts { if let MeshPart::Weights(w) = p { bind.entry(w.joint.clone()).or_insert(w.matrix); } } }
    });
    // The donor's head and body go; what is left of its mesh frames (hands, disk, cards) stays.
    let mut donor_joints = HashSet::new();
    for item in &model.items { if let Top::Frame(f) = item && f.is_skeleton() { frame_names(f, &mut donor_joints) } }
    let mesh_frame = model.items.iter().position(|i| matches!(i, Top::Frame(f) if !f.is_skeleton() && has_mesh(f)))
        .ok_or("the donor has no mesh frame")?;
    let Top::Frame(root) = &mut model.items[mesh_frame] else { unreachable!() };
    strip(root);

    // Each part's materials are renamed with its model's name (`bodyMaterial_mb001`: the game picks a material's kind by
    // its name's prefix, which stays): the parts and some donors all call theirs `bodyMaterial`, and a material is found
    // by name, so a shared name would put the donor's own skin on a part.
    let mut have: HashSet<Vec<u8>> = HashSet::new();
    let mut new_materials: Vec<Top> = vec![];
    let mut grafted: Vec<Frame> = vec![];
    let mut textures: Vec<(String, Vec<u8>)> = vec![];
    let mut part_skeletons: Vec<Skeleton> = vec![];
    for part in parts {
        let path = format!("data/avatar/{}.mdl", part.model);
        let data = read(&path).ok_or_else(|| format!("the game has no {path}"))?;
        let pm = Model::parse(&data).map_err(|e| format!("{path}: {e}"))?;
        for item in &pm.items {
            let Top::Material(name, material) = item else { continue };
            let lower = name.to_ascii_lowercase();
            if lower == b"lambert1" { continue }
            let mut renamed = name.clone();
            renamed.extend(format!("_{}", part.model.replace(':', "_")).bytes());
            let lower = renamed.to_ascii_lowercase();
            if have.contains(&lower) { continue }
            let mut material: Material = material.clone();
            // The part's own texture for its material (the one the part's name begins), the figure's skin tone and
            // eyes, or the one the material names.
            let named = material.textures.first().map(|t| String::from_utf8_lossy(t).rsplit(['\\', '/']).next().unwrap_or("").to_string());
            let mut file = named.clone();
            if let (Some(t), Some(n)) = (&part.texture, &named) && n.get(..2) == t.get(..2) { file = Some(format!("{t}.png")) }
            let own_dir = part.model.starts_with(OWN);
            if let (Some(n), Some(skin)) = (&file, figure.skin) && (n.starts_with("mf") || n.starts_with("ff")) && n.len() == 10 {
                let skinned = format!("{}{skin}.png", &n[..5]);
                if read(&format!("data/avatar/{skinned}")).is_some() { file = Some(skinned) }
            }
            if let (Some(n), Some(eyes)) = (&file, &figure.eyes) && (n.starts_with("me") || n.starts_with("fe")) { file = Some(format!("{eyes}.png")) }
            if let Some(file) = file {
                let dir = if part.model.starts_with(OWN) { format!("{}/", part.model) } else { String::new() };
                let mut bytes = read(&format!("data/avatar/{dir}{file}")).ok_or_else(|| format!("the game has no data/avatar/{dir}{file}"))?;
                let mut file = file;
                if let Some(rgb) = part.tint && (own_dir || file.get(..2) == part.model.get(..2)) {
                    bytes = tint(&bytes, rgb).map_err(|e| format!("{file}: {e}"))?;
                    file = format!("{}-{:02x}{:02x}{:02x}.png", file.trim_end_matches(".png"), rgb[0], rgb[1], rgb[2]);
                }
                material.textures = vec![format!(".\\\\{file}").into_bytes()];
                if !textures.iter().any(|(n, _)| *n == file) { textures.push((file, bytes)) }
            }
            have.insert(lower);
            new_materials.push(Top::Material(renamed, material));
        }
        // What of the part is worn: a part whose own frame holds the mesh (hair) whole, else each of its frames with
        // meshes in them (the janken hands stay the donor's).
        for item in &pm.items {
            let Top::Frame(f) = item else { continue };
            if f.is_skeleton() { continue }
            let mut worn: Vec<Frame> = vec![];
            if f.items.iter().any(|i| matches!(i, FrameItem::Mesh(_))) {
                worn.push(f.clone());
            } else {
                for c in &f.items {
                    if let FrameItem::Child(c) = c && has_mesh(c) && !KEEP_DONOR.contains(&c.name.as_slice()) { worn.push(c.clone()) }
                }
            }
            for mut frame in worn {
                rename_materials(&mut frame, &part.model.replace(':', "_"));
                if part.model.starts_with(OWN) {
                    weights_of(&mut frame, &mut |w| if let Some(m) = bind.get(&w.joint) { w.matrix = *m });
                }
                grafted.push(frame);
            }
        }
        part_skeletons.push(skeleton(&pm));
    }
    let Top::Frame(root) = &mut model.items[mesh_frame] else { unreachable!() };
    for mut frame in grafted {
        weights_of(&mut frame, &mut |w| {
            // The GX bodies bind their right-side joints mirrored (a left side copied across): a part's inverse bind matrix
            // for such a joint would flip the mesh about it, so the part wears the donor's, as our own parts do.
            if let Some(b) = bind.get(&w.joint) && !w.joint.ends_with(b"_exp") && rotation_differs(&w.matrix, b) { w.matrix = *b }
            if let Some((_, to)) = RENAME.iter().find(|(from, to)| *from == w.joint.as_slice() && !donor_joints.contains(*from) && donor_joints.contains(*to)) { w.joint = to.to_vec() }
        });
        root.items.push(FrameItem::Child(frame));
    }
    let first_frame = model.items.iter().position(|i| matches!(i, Top::Frame(_))).unwrap();
    model.items.splice(first_frame..first_frame, new_materials);

    // Every weighted joint must be a frame: the donor lacks some a part carries (collar, skirt), so those frames come
    // from the part's skeleton, at rest under their parent (a joint with no animation key keeps its own matrix, so it
    // follows the body).
    let mut names = HashSet::new();
    for item in &model.items { if let Top::Frame(f) = item { frame_names(f, &mut names) } }
    // A part may weight a joint no skeleton here has (a glove's `R_hand_rim`): it moves with the joint its name extends
    // (`R_hand`), the nearest one the model has.
    let known = |n: &[u8], skels: &[Skeleton], names: &HashSet<Name>| names.contains(n) || skels.iter().any(|s| s.contains_key(n));
    let donor_unframed: HashSet<Name> = bind.keys().filter(|j| !names.contains(*j) && !part_skeletons.iter().any(|s| s.contains_key(*j))).cloned().collect();
    let mut wanted: Vec<Name> = vec![];
    for item in &mut model.items {
        if let Top::Frame(f) = item && !f.is_skeleton() {
            weights_of(f, &mut |w| {
                let original = w.joint.clone();
                while !known(&w.joint, &part_skeletons, &names) {
                    match w.joint.iter().rposition(|&b| b == b'_') { Some(at) if at > 0 => w.joint.truncate(at), _ => { w.joint = original; break } }
                    // A glove's `L_foot_rim` on a body whose foot joints are `L_foot_01`, `L_foot_02`: the first of them.
                    let first = [w.joint.clone(), b"_01".to_vec()].concat();
                    if !known(&w.joint, &part_skeletons, &names) && names.contains(&first) { w.joint = first }
                }
                // The donor's own props may weight a joint its skeleton has no frame for (`disc_rim02`): left as they are.
                if donor_unframed.contains(&w.joint) { return }
                if !wanted.contains(&w.joint) { wanted.push(w.joint.clone()) }
            });
        }
    }
    let skel_at = model.items.iter().position(|i| matches!(i, Top::Frame(f) if f.is_skeleton())).ok_or("the donor has no skeleton")?;
    fn ensure(name: &[u8], skels: &[Skeleton], names: &mut HashSet<Name>, root: &mut Frame, added: &mut Vec<Name>) -> Result<(), String> {
        if names.contains(name) { return Ok(()) }
        let (parent, matrices) = skels.iter().find_map(|s| s.get(name)).ok_or_else(|| format!("no joint {} in the donor or the parts", String::from_utf8_lossy(name)))?;
        let parent = parent.clone().ok_or_else(|| format!("joint {} has no parent", String::from_utf8_lossy(name)))?;
        // The head by the other name the donor has it under.
        let parent = if names.contains(&parent) { parent } else {
            RENAME.iter().find(|(from, to)| *from == parent.as_slice() && names.contains(*to)).map_or(parent, |(_, to)| to.to_vec())
        };
        ensure(&parent, skels, names, root, added)?;
        let at = find_mut(root, &parent).ok_or("a parent joint vanished")?;
        at.items.push(FrameItem::Child(Frame { name: name.to_vec(), items: matrices.clone() }));
        names.insert(name.to_vec());
        added.push(name.to_vec());
        Ok(())
    }
    let Top::Frame(skel) = &mut model.items[skel_at] else { unreachable!() };
    let mut added: Vec<Name> = vec![];
    for joint in &wanted { ensure(joint, &part_skeletons, &mut names, skel, &mut added)? }
    // The added joints move as the avatar master's do: the master's file for this motion holds the same 53 sets as the
    // donor, one for one, each with a track for every joint.
    if let Some(letter) = figure.motion && !added.is_empty() {
        let path = format!("data/avatar/mmaster_{letter}.mdl");
        let master = Model::parse(&read(&path).ok_or_else(|| format!("the game has no {path}"))?).map_err(|e| format!("{path}: {e}"))?;
        let lent: Vec<&Animation> = master.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).collect();
        let mut index = 0;
        for item in &mut model.items {
            let Top::Animation(set) = item else { continue };
            let from = lent.get(index).ok_or_else(|| format!("{path} has fewer sets than the donor"))?;
            for lend in &from.items {
                if let AnimationItem::Joint(joint, tracks) = lend && added.contains(joint)
                    && !set.items.iter().any(|i| matches!(i, AnimationItem::Joint(j, _) if j == joint)) {
                    set.items.push(AnimationItem::Joint(joint.clone(), tracks.clone()));
                }
            }
            index += 1;
        }
    }
    if figure.scale != 1.0 || figure.width != 1.0 {
        let (s, w) = (figure.scale, figure.scale * figure.width);
        resize(&mut model, [w, s, w]);
    }
    // The picker's and the cut-ins' cameras are keys of the animation sets, placed for the donor's standard height: a
    // taller figure takes them out as far (about the feet), so its head stays in the frame as a standard one's does.
    if figure.scale > 1.0 { scale_cameras(&mut model, figure.scale) }
    Ok((model.encode(), textures))
}

/// Whether two inverse bind matrices' 3x3 blocks differ by more than any turn (a mirrored joint is 2 off).
fn rotation_differs(a: &[u8; 64], b: &[u8; 64]) -> bool {
    let f = |m: &[u8; 64], i: usize| f32::from_le_bytes(m[4 * i..4 * i + 4].try_into().unwrap());
    (0..3).any(|row| (0..3).any(|col| (f(a, row * 4 + col) - f(b, row * 4 + col)).abs() > 1.0))
}

fn scale_translation(m: &mut [u8; 64], k: [f32; 3]) {
    for (i, f) in k.iter().enumerate() {
        let at = 48 + 4 * i;
        let v = f32::from_le_bytes(m[at..at + 4].try_into().unwrap()) * f;
        m[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
}

/// The model `k` times as large along x, y and z about the feet (y 0): every mesh corner, joint frame, inverse bind
/// matrix and position key. The bodies' bind poses have no rotation in their joints' frames, so scaling their
/// translations scales the skeleton; a rotation key then turns a limb the scaled way (exact for a uniform `k`, a small
/// shear in a bent limb for an uneven one). The cut-in camera's keys stay as they are.
pub fn resize(model: &mut Model, k: [f32; 3]) {
    fn walk(frame: &mut Frame, k: [f32; 3]) {
        for item in &mut frame.items {
            match item {
                FrameItem::Matrix(m) => scale_translation(m, k),
                FrameItem::Child(c) => walk(c, k),
                FrameItem::Mesh(mesh) => {
                    for c in mesh.positions.as_chunks_mut::<12>().0 {
                        for (i, f) in k.iter().enumerate() {
                            let v = f32::from_le_bytes(c[4 * i..4 * i + 4].try_into().unwrap()) * f;
                            c[4 * i..4 * i + 4].copy_from_slice(&v.to_le_bytes());
                        }
                    }
                    for part in &mut mesh.parts {
                        if let MeshPart::Weights(w) = part { scale_translation(&mut w.matrix, k) }
                    }
                }
                FrameItem::Identity => {}
            }
        }
    }
    for item in &mut model.items {
        match item {
            Top::Frame(f) => walk(f, k),
            Top::Animation(a) => {
                for item in &mut a.items {
                    let AnimationItem::Joint(_, tracks) = item else { continue };
                    for (kind, keys) in tracks.iter_mut() {
                        if *kind != 2 { continue }
                        for key in keys.iter_mut() {
                            for (i, f) in k.iter().enumerate() {
                                let at = 2 + 4 * i;
                                let v = f32::from_le_bytes(key[at..at + 4].try_into().unwrap()) * f;
                                key[at..at + 4].copy_from_slice(&v.to_le_bytes());
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Every animation set's camera position and target keys `k` times as far from the origin (the feet): the same shot of a
/// figure `k` times as large. The field of view keys stay.
pub fn scale_cameras(model: &mut Model, k: f32) {
    for item in &mut model.items {
        let Top::Animation(a) = item else { continue };
        for item in &mut a.items {
            let AnimationItem::Camera(tracks) = item else { continue };
            for (kind, keys) in tracks.iter_mut() {
                if *kind > 1 { continue }
                for key in keys.iter_mut() {
                    for i in 0..3 {
                        let at = 2 + 4 * i;
                        let v = f32::from_le_bytes(key[at..at + 4].try_into().unwrap()) * k;
                        key[at..at + 4].copy_from_slice(&v.to_le_bytes());
                    }
                }
            }
        }
    }
}

/// `RRGGBB`.
fn parse_colour(hex: &str) -> Option<[u8; 3]> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None }
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn hsv(c: [f32; 3]) -> [f32; 3] {
    let (max, min) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if max == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
    [h * 60.0, if max == 0.0 { 0.0 } else { d / max }, max]
}

/// A texture's colours turned towards `target`, the way the client colours a player's hair: the colour multiplies the
/// texture (its Avatar Settings send an RGB, `HairColorChange` `0x42B6E0`, to `AvatarViewer`'s `0x4DEB20`), and every
/// game hair texture is one orange picture whose light and dark strokes carry the shading. So each saturated pixel
/// (a hair, a coat's colours; white and grey pixels, a shirt or a highlight, stay) takes the target scaled by how light
/// it is against the texture's own mean (its shadows darker than the target, its strokes of light lifted towards
/// white), which keeps the style's cel shading in any colour, a blonde's or a black's: a plain multiply cannot make
/// the orange texture lighter than itself or blue.
pub fn tint(png: &[u8], target: [u8; 3]) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(png);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let channels = match info.color_type { png::ColorType::Rgb => 3, png::ColorType::Rgba => 4, c => return Err(format!("a {c:?} texture")) };
    let pixels = &mut buf[..info.width as usize * info.height as usize * channels];
    let luma = |p: &[u8]| 0.299 * p[0] as f32 / 255.0 + 0.587 * p[1] as f32 / 255.0 + 0.114 * p[2] as f32 / 255.0;
    // The texture's own colour: the mean lightness of its saturated pixels, each weighted by its saturation and value.
    let (mut sum, mut n) = (0.0f32, 0.0f32);
    for p in pixels.chunks(channels) {
        if channels == 4 && p[3] < 128 { continue }
        let [_, s, v] = hsv([p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]);
        if s < 0.25 || v < 0.15 { continue }
        let w = s * v;
        sum += w * luma(p);
        n += w;
    }
    let mean = if n > 0.0 { sum / n } else { 0.5 };
    let to = target.map(|c| c as f32 / 255.0);
    for p in pixels.chunks_mut(channels) {
        let [_, s, _] = hsv([p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]);
        // How far the pixel is the texture's colour rather than white or grey (a texture with none is all colour).
        let tinted = if n > 0.0 { (s * 3.0).min(1.0) } else { 1.0 };
        let l = luma(p) / mean;
        let lift = ((l - 1.0) * 1.8).clamp(0.0, 1.0) * 0.55;
        for i in 0..3 {
            let shaded = if l <= 1.0 { to[i] * l } else { to[i] + (1.0 - to[i]) * lift };
            let v = p[i] as f32 / 255.0 * (1.0 - tinted) + shaded.clamp(0.0, 1.0) * tinted;
            p[i] = (v * 255.0).round() as u8;
        }
    }
    let mut out = vec![];
    {
        let mut encoder = png::Encoder::new(&mut out, info.width, info.height);
        encoder.set_color(info.color_type);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().and_then(|mut w| w.write_image_data(pixels)).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

impl Figure {
    /// The same figure with another face part (`mf002`): the face's own texture and nothing else changes, so the
    /// skin tone, eyes and tints stay the figure's.
    pub fn with_face(&self, face: &str) -> Figure {
        let mut f = self.clone();
        if let Some(part) = f.parts.iter_mut().find(|p| p.model.starts_with("mf") || p.model.starts_with("ff")) {
            part.model = face.to_string();
            part.texture = None;
        }
        f
    }
}

/// The face part that shows each of the five duel faces (neutral, a confident smile, angry, shocked or hurt, eyes
/// closed) for a figure whose own face is `own`: a man's `mf0GN` has its eye style G and its mouth N (2 an open smile),
/// and the styles 03 (narrowed, angry), 02 (round, wide) and 05 (shut) are the other expressions; the women's `ff`
/// faces have no mouths to change, so theirs differ by eyes only (04 smiling, 06 narrowed, 02 round, 05 the nearest to shut).
pub fn expression_faces(own: &str) -> [String; 5] {
    let male = own.starts_with("mf");
    let group = own.get(2..4).unwrap_or("00");
    if male {
        [own.to_string(), format!("mf{group}2"), "mf031".into(), "mf022".into(), "mf052".into()]
    } else {
        [own.to_string(), "ff041".into(), "ff060".into(), "ff020".into(), "ff050".into()]
    }
}

/// The joints the standing pose of a portrait takes from the avatar's own idle animation: the arms hang at the sides
/// (the donors' posture 00 holds a duel disk's arm up or a fist at the hip, which the bust would show).
const IDLE_ARMS: [&[u8]; 12] = [
    b"L_shoulder", b"L_arm_01", b"L_arm_02", b"L_hand", b"L_hand_exp", b"L_shoulder_exp", b"R_shoulder", b"R_arm_01",
    b"R_arm_02", b"R_hand", b"R_hand_exp", b"R_shoulder_exp",
];

/// Sets the rotations of the arms in animation set 46 (the picker's pose, which the renderer draws) to the avatar idle
/// animation's first keys: `data/avatar/mmasterIdle.mdl`, the women's `fmasterIdle.mdl`. Without the file, nothing changes.
fn neutral_pose(model: &mut Model, read: &impl Fn(&str) -> Option<Vec<u8>>, figure: &Figure) {
    let female = figure.parts.iter().any(|p| p.model.starts_with('f'));
    let path = format!("data/avatar/{}masterIdle.mdl", if female { 'f' } else { 'm' });
    let Some(idle) = read(&path).and_then(|d| Model::parse(&d).ok()) else { return };
    let Some(Top::Animation(from)) = idle.items.iter().find(|i| matches!(i, Top::Animation(_))) else { return };
    let Some(Top::Animation(set)) = model.items.iter_mut().filter(|i| matches!(i, Top::Animation(_))).nth(46) else { return };
    for item in &from.items {
        let AnimationItem::Joint(joint, tracks) = item else { continue };
        if !IDLE_ARMS.contains(&joint.as_slice()) { continue }
        let Some((_, keys)) = tracks.iter().find(|(kind, keys)| *kind == 0 && !keys.is_empty()) else { continue };
        for target in &mut set.items {
            let AnimationItem::Joint(name, ts) = target else { continue };
            if name != joint { continue }
            for (kind, k) in ts.iter_mut() { if *kind == 0 { *k = vec![keys[0].clone()] } }
        }
    }
}

/// The mouth's joints and how far each moves, in the face's units (x, y), for the four expressions that are not the
/// neutral one (happy, angry, hurt, eyes shut): the women's faces have one mouth, so theirs is posed (the men's faces
/// come in three mouths, [`expression_faces`]). `_L` is the +x side; a pair moves mirrored.
const MOUTH: [(&[u8], [[f32; 2]; 4]); 5] = [
    (b"lip_end_L_s", [[0.6, 1.4], [-0.1, -1.0], [-0.5, -1.2], [0.3, 0.5]]),
    (b"lip_up_mid_L_s", [[0.3, 0.6], [0.0, -0.3], [-0.2, -0.6], [0.1, 0.2]]),
    (b"lip_low_mid_L_s", [[0.3, 0.3], [0.0, 0.5], [-0.2, -1.8], [0.1, 0.1]]),
    (b"lip_low_cent_s", [[0.0, 0.0], [0.0, 0.4], [0.0, -2.2], [0.0, 0.0]]),
    (b"lip_up_cent_s", [[0.0, 0.2], [0.0, -0.4], [0.0, 0.5], [0.0, 0.1]]),
];

/// Poses the mouth joints of animation set 46 for expression `look` (0 neutral, 1 happy, 2 angry, 3 hurt, 4 eyes shut): each
/// joint's resting position moved by [`MOUTH`], the `_R` joint mirrored. A model without those joints is left alone.
fn express(model: &mut Model, look: usize) {
    if look == 0 || look > 4 { return }
    let mut rest: HashMap<Name, [f32; 3]> = HashMap::new();
    model.each_frame(&mut |f| for item in &f.items {
        if let FrameItem::Matrix(m) = item {
            let at = |i: usize| f32::from_le_bytes(m[48 + 4 * i..52 + 4 * i].try_into().unwrap());
            rest.insert(f.name.clone(), [at(0), at(1), at(2)]);
        }
    });
    let Some(Top::Animation(set)) = model.items.iter_mut().filter(|i| matches!(i, Top::Animation(_))).nth(46) else { return };
    for (name, deltas) in MOUTH {
        for (joint, mirror) in [(name.to_vec(), 1.0f32), (name.iter().map(|&b| if b == b'L' { b'R' } else { b }).collect::<Vec<u8>>(), -1.0)] {
            if mirror < 0.0 && joint == name { continue }
            let Some(p) = rest.get(&joint) else { continue };
            let [dx, dy] = deltas[look - 1];
            let to = [p[0] + dx * mirror, p[1] + dy, p[2]];
            let mut key = vec![1u8, 0];
            for v in to { key.extend(v.to_le_bytes()) }
            set.items.retain(|i| !matches!(i, AnimationItem::Joint(j, _) if *j == joint));
            set.items.push(AnimationItem::Joint(joint, vec![(2, vec![key])]));
        }
    }
}

/// The eyes' texture a face part names (`fe0100` for `ff041`), by its `eye` material.
fn eye_texture(read: &impl Fn(&str) -> Option<Vec<u8>>, face: &str) -> Option<String> {
    let model = Model::parse(&read(&format!("data/avatar/{face}.mdl"))?).ok()?;
    model.items.iter().find_map(|i| match i {
        Top::Material(n, m) if n.to_ascii_lowercase().starts_with(b"eye") => {
            let t = String::from_utf8_lossy(m.textures.first()?).to_string();
            Some(t.rsplit(['\\', '/']).next()?.trim_end_matches(".png").to_string())
        }
        _ => None,
    })
}

/// A figure's Kaiba Corporation portrait (512x512, on transparency, head and chest) and its five duel faces (128x128 on
/// a dusk gradient, head and shoulders), rendered from the composed figure in the picker's standing pose. Hair, face
/// and clothes are the figure's, whatever its height: the window is its own height's.
pub fn portraits(donor: &[u8], read: &impl Fn(&str) -> Option<Vec<u8>>, figure: &Figure) -> Result<(Vec<u8>, Vec<Vec<u8>>), String> {
    let render_with = |figure: &Figure, window: (f32, f32), size: usize, factor: usize, outline: f32, look: usize, background: &dyn Fn(f32, f32) -> [u8; 4]| -> Result<Vec<u8>, String> {
        let (built, textures) = compose(donor, read, figure)?;
        let mut model = Model::parse(&built)?;
        neutral_pose(&mut model, read, figure);
        if figure.parts.iter().any(|p| p.model.starts_with('f')) { express(&mut model, look) }
        let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone()).or_else(|| read(&format!("data/model/{f}")));
        let s = figure.scale;
        let view = crate::render::View { outline, set: Some(46), centre: [0.0, window.0 * s], height: window.1 * s, width_px: size, height_px: size };
        Ok(crate::render::png(size, size, &crate::render::smooth(&model, &tex, &view, factor, background)))
    };
    // The window is the figure's, so a tall one and a short one fill the picture alike; y from the chest to above the head.
    let portrait = render_with(figure, (146.0, 76.0), 512, 2, 2.4, 0, &|_, _| [0, 0, 0, 0])?;
    let dusk = |_: f32, y: f32| [(70.0 + 60.0 * y) as u8, (60.0 + 30.0 * y) as u8, (110.0 - 30.0 * y) as u8, 255];
    let own = figure.parts.iter().find(|p| p.model.starts_with("mf") || p.model.starts_with("ff")).map(|p| p.model.clone());
    let mut faces = vec![];
    for k in 0..5 {
        // Without a face part the figure has none to change: the same picture five times.
        let f = match &own {
            Some(own) => {
                let name = &expression_faces(own)[k];
                if read(&format!("data/avatar/{name}.mdl")).is_some() {
                    // The expression's face part brings its own eye colour (the women's `ff041` has blue ones): the
                    // figure keeps its own.
                    let mut f = figure.with_face(name);
                    if f.eyes.is_none() { f.eyes = eye_texture(read, own) }
                    f
                } else {
                    figure.clone()
                }
            }
            None => figure.clone(),
        };
        faces.push(render_with(&f, (155.0, 48.0), 128, 3, 1.0, k, &dusk)?);
    }
    Ok((portrait, faces))
}
