//! A custom NPC's body made of the game's own player avatar parts (hair, face, body: `data/avatar/mh001.mdl`...) on an
//! NPC body's skeleton and its 53 animations. The parts are skinned meshes weighted to joints with the names the NPC
//! bodies share (the same 172-unit bind pose), so the donor keeps its skeleton, animations, duel disk and cards, loses its
//! own head and body, and wears the parts' meshes. Built on the player's machine from their own game files.
//!
//! A figure is written `avatar:PART[+TEXTURE],PART[+TEXTURE]...` (`avatar:mh001+mh0100,mf001,mb001+mb0010`): a part is a
//! file in `data/avatar/` without its extension and its texture another PNG there that replaces the one the part's
//! material names (the client picks the colour variants itself; an NPC's model names its textures).

use crate::mdl::{Frame, FrameItem, Material, MaterialRef, MeshPart, Model, Name, Top};
use std::collections::{HashMap, HashSet};

/// The prefix of a figure that is made of avatar parts.
pub const PREFIX: &str = "avatar:";
/// The donor's meshes that are its head and body: the parts bring theirs.
const DROP: [&[u8]; 8] =
    [b"bodyShape", b"faceShape", b"hairShape", b"eyesShape", b"millenniumeyeShape", b"ha_upperShape", b"ha_lowerShape", b"kuchiShape"];
/// A part's frames that are the janken hands: the donor keeps its own (the animations show and hide them by name).
const KEEP_DONOR: [&[u8]; 1] = [b"hands"];
/// Joints the parts name differently from the NPC bodies: the head (`face` in parts, `neck_face` in bodies; their
/// inverse bind matrices differ by under 0.1 units).
const RENAME: [(&[u8], &[u8]); 1] = [(b"face", b"neck_face")];

/// One part of a figure: `data/avatar/{model}.mdl` and the texture that replaces its material's.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub model: String,
    pub texture: Option<String>,
}

/// The parts of `avatar:mh001+mh0100,mf001,mb001+mb0010`.
pub fn parse(figure: &str) -> Result<Vec<Part>, String> {
    let list = figure.strip_prefix(PREFIX).ok_or_else(|| format!("{figure:?} is not an avatar figure"))?;
    let name_ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let mut parts = vec![];
    for item in list.split(',') {
        let (model, texture) = match item.split_once('+') { Some((m, t)) => (m, Some(t)), None => (item, None) };
        if !name_ok(model) || texture.is_some_and(|t| !name_ok(t)) {
            return Err(format!("the part {item:?} is not a file name of data/avatar"));
        }
        parts.push(Part { model: model.into(), texture: texture.map(Into::into) });
    }
    if parts.is_empty() { return Err("a figure with no parts".into()) }
    Ok(parts)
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

/// Removes the meshes named in `DROP` and then every frame left with nothing in it (a head's frames: not a skeleton's).
fn strip(frame: &mut Frame) {
    frame.items.retain(|i| !matches!(i, FrameItem::Mesh(m) if DROP.contains(&m.name.as_slice())));
    for item in &mut frame.items {
        if let FrameItem::Child(c) = item { strip(c) }
    }
    frame.items.retain(|i| !matches!(i, FrameItem::Child(c) if !c.items.iter().any(|j| !matches!(j, FrameItem::Matrix(_) | FrameItem::Identity))));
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
fn skeleton(model: &Model) -> HashMap<Name, (Option<Name>, Vec<FrameItem>)> {
    fn walk(frame: &Frame, parent: Option<&Name>, out: &mut HashMap<Name, (Option<Name>, Vec<FrameItem>)>) {
        let matrices = frame.items.iter().filter(|i| matches!(i, FrameItem::Matrix(_) | FrameItem::Identity)).cloned().collect();
        out.entry(frame.name.clone()).or_insert((parent.cloned(), matrices));
        for item in &frame.items {
            if let FrameItem::Child(c) = item { walk(c, Some(&frame.name), out) }
        }
    }
    let mut out = HashMap::new();
    for item in &model.items {
        if let Top::Frame(f) = item && f.name == b"body_sk" { walk(f, None, &mut out) }
    }
    out
}

/// The figure `parts` wear on `donor` (a game NPC body's `.mdl`): the model, and the textures it names (file name, PNG)
/// read from `data/avatar/`. `read` gives a game file by its path (`data/avatar/mh001.mdl`).
pub fn compose(donor: &[u8], read: &impl Fn(&str) -> Option<Vec<u8>>, parts: &[Part]) -> Result<(Vec<u8>, Vec<(String, Vec<u8>)>), String> {
    let mut model = Model::parse(donor)?;
    // The donor's head and body go; what is left of its mesh frames (hands, disk, cards) stays.
    let mesh_frame = model.items.iter().position(|i| matches!(i, Top::Frame(f) if f.name != b"body_sk"))
        .ok_or("the donor has no mesh frame")?;
    let Top::Frame(root) = &mut model.items[mesh_frame] else { unreachable!() };
    strip(root);

    let mut have: HashSet<Vec<u8>> = model.items.iter().filter_map(|i| if let Top::Material(n, _) = i { Some(n.to_ascii_lowercase()) } else { None }).collect();
    let mut new_materials: Vec<Top> = vec![];
    let mut grafted: Vec<Frame> = vec![];
    let mut textures: Vec<(String, Vec<u8>)> = vec![];
    let mut part_skeletons: Vec<HashMap<Name, (Option<Name>, Vec<FrameItem>)>> = vec![];
    for part in parts {
        let path = format!("data/avatar/{}.mdl", part.model);
        let data = read(&path).ok_or_else(|| format!("the game has no {path}"))?;
        let pm = Model::parse(&data).map_err(|e| format!("{path}: {e}"))?;
        for item in &pm.items {
            let Top::Material(name, material) = item else { continue };
            let lower = name.to_ascii_lowercase();
            if lower == b"lambert1" || have.contains(&lower) { continue }
            let mut material: Material = material.clone();
            // The part's own texture, or the one its material names; the override is for the part's main material
            // (not its eyes).
            let named = material.textures.first().map(|t| String::from_utf8_lossy(t).rsplit(['\\', '/']).next().unwrap_or("").to_string());
            let file = match (&part.texture, lower.as_slice()) { (Some(t), l) if l != b"eyematerial" => Some(format!("{t}.png")), _ => named };
            if let Some(file) = file {
                let bytes = read(&format!("data/avatar/{file}")).ok_or_else(|| format!("the game has no data/avatar/{file}"))?;
                material.textures = vec![format!(".\\\\{file}").into_bytes()];
                if !textures.iter().any(|(n, _)| *n == file) { textures.push((file, bytes)) }
            }
            have.insert(lower);
            new_materials.push(Top::Material(name.clone(), material));
        }
        // What of the part is worn: a part whose own frame holds the mesh (hair) whole, else each of its frames with
        // meshes in them (the janken hands stay the donor's).
        for item in &pm.items {
            let Top::Frame(f) = item else { continue };
            if f.name == b"body_sk" { continue }
            if f.items.iter().any(|i| matches!(i, FrameItem::Mesh(_))) {
                grafted.push(f.clone());
            } else {
                for c in &f.items {
                    if let FrameItem::Child(c) = c && has_mesh(c) && !KEEP_DONOR.contains(&c.name.as_slice()) { grafted.push(c.clone()) }
                }
            }
        }
        part_skeletons.push(skeleton(&pm));
    }
    let Top::Frame(root) = &mut model.items[mesh_frame] else { unreachable!() };
    for mut frame in grafted {
        weights_of(&mut frame, &mut |w| {
            if let Some((_, to)) = RENAME.iter().find(|(from, _)| *from == w.joint.as_slice()) { w.joint = to.to_vec() }
        });
        root.items.push(FrameItem::Child(frame));
    }
    let first_frame = model.items.iter().position(|i| matches!(i, Top::Frame(_))).unwrap();
    model.items.splice(first_frame..first_frame, new_materials);

    // Every weighted joint must be a frame: the donor lacks some a part carries (collar, skirt), so those frames come
    // from the part's skeleton, at rest under their parent (a joint with no animation key keeps its own matrix, so it
    // follows the body).
    let mut wanted: Vec<Name> = vec![];
    for item in &mut model.items {
        if let Top::Frame(f) = item && f.name != b"body_sk" {
            weights_of(f, &mut |w| if !wanted.contains(&w.joint) { wanted.push(w.joint.clone()) });
        }
    }
    let mut names = HashSet::new();
    for item in &model.items { if let Top::Frame(f) = item { frame_names(f, &mut names) } }
    let skel_at = model.items.iter().position(|i| matches!(i, Top::Frame(f) if f.name == b"body_sk")).ok_or("the donor has no skeleton")?;
    fn ensure(name: &[u8], skels: &[HashMap<Name, (Option<Name>, Vec<FrameItem>)>], names: &mut HashSet<Name>, root: &mut Frame) -> Result<(), String> {
        if names.contains(name) { return Ok(()) }
        let (parent, matrices) = skels.iter().find_map(|s| s.get(name)).ok_or_else(|| format!("no joint {} in the donor or the parts", String::from_utf8_lossy(name)))?;
        let parent = parent.clone().ok_or_else(|| format!("joint {} has no parent", String::from_utf8_lossy(name)))?;
        ensure(&parent, skels, names, root)?;
        let at = find_mut(root, &parent).ok_or("a parent joint vanished")?;
        at.items.push(FrameItem::Child(Frame { name: name.to_vec(), items: matrices.clone() }));
        names.insert(name.to_vec());
        Ok(())
    }
    let Top::Frame(skel) = &mut model.items[skel_at] else { unreachable!() };
    for joint in &wanted { ensure(joint, &part_skeletons, &mut names, skel)? }
    Ok((model.encode(), textures))
}
