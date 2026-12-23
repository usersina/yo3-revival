//! A small software renderer for a composed figure ([`crate::figure`], [`crate::doll`]): the model skinned into the pose
//! of one animation set's first frame (the picker and talk scene play set 46, `posture_00`), seen from the front through
//! an orthographic window, textured, with the figure's body parts only (no duel disk, cards or janken hands). It makes
//! the launcher's portrait and duel faces of a composed figure, and the contact sheets the tools look at.
//!
//! Row vectors, translation in the last row (the game's matrices); the figure looks towards -z, +x is its left, y up;
//! the camera looks along +z, so the nearest surface has the smallest z and +x is the picture's right.

use crate::mdl::{AnimationItem, Frame, FrameItem, MaterialRef, MeshPart, Model, Top};
use std::collections::{HashMap, HashSet};

type M = [f32; 16];
type Tracks = Vec<(u8, Vec<Vec<u8>>)>;

const IDENT: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

fn floats(b: &[u8]) -> M {
    let mut m = [0.0; 16];
    for (i, c) in b.chunks(4).take(16).enumerate() { m[i] = f32::from_le_bytes(c.try_into().unwrap()) }
    m
}

/// The product of two row-vector matrices (`a` applied first).
pub fn mul(a: &M, b: &M) -> M {
    let mut o = [0.0; 16];
    for r in 0..4 { for c in 0..4 { o[r * 4 + c] = (0..4).map(|k| a[r * 4 + k] * b[k * 4 + c]).sum() } }
    o
}

fn point(p: [f32; 3], m: &M) -> [f32; 3] {
    [0, 1, 2].map(|c| p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c] + m[12 + c])
}

fn f32_at(b: &[u8], at: usize) -> f32 { f32::from_le_bytes(b[at..at + 4].try_into().unwrap()) }

/// The local matrix a joint's tracks give at their first key: scale, then rotation, then position.
fn local(tracks: &[(u8, Vec<Vec<u8>>)], rest: &M) -> M {
    let key = |kind: u8| tracks.iter().find(|t| t.0 == kind).and_then(|t| t.1.first());
    let scale = key(1).map_or([1.0; 3], |k| [f32_at(k, 2), f32_at(k, 6), f32_at(k, 10)]);
    let mut m = IDENT;
    if let Some(k) = key(0) {
        // frame u16, then w x y z
        let (w, x, y, z) = (f32_at(k, 2), f32_at(k, 6), f32_at(k, 10), f32_at(k, 14));
        // The stored quaternion is the inverse of the rotation (the .X convention), so its conjugate is applied.
        let (x, y, z) = (-x, -y, -z);
        m = [1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w), 0.,
            2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w), 0.,
            2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y), 0.,
            0., 0., 0., 1.];
    } else if key(2).is_none() {
        return *rest;
    }
    for r in 0..3 { for c in 0..3 { m[r * 4 + c] *= scale[r] } }
    match key(2) {
        Some(k) => { m[12] = f32_at(k, 2); m[13] = f32_at(k, 6); m[14] = f32_at(k, 10) }
        None => { m[12..15].copy_from_slice(&rest[12..15]) }
    }
    m
}

/// A joint's local matrix from its `tracks` at `frame`, read as the renderer reads it (`rest` when it has no keys).
pub(crate) fn local_at(tracks: &[(u8, Vec<Vec<u8>>)], rest: &M, frame: f32) -> M { local(&sampled(&tracks.to_vec(), Some(frame)), rest) }

/// Every skeleton joint's inverse bind matrix as [`skin_matrices_with`] takes it: `inverse`'s, else the inverse of the joint's
/// rest place.
pub fn complete_inverse_binds(model: &Model, inverse: &HashMap<Vec<u8>, M>) -> HashMap<Vec<u8>, M> {
    joints(model, None, None).into_iter().map(|(name, w)| { let m = inverse.get(&name).copied().unwrap_or_else(|| invert(&w)); (name, m) }).collect()
}

/// The key of `keys` (stored as the file has them: a u16 frame, then 3 floats, 4 for a rotation, 1 for a field of view) at
/// `frame`: the neighbours blended (a `rotation` by normalised linear blend, the shorter way round), the first or last key
/// outside the range.
fn key_at(rotation: bool, keys: &[Vec<u8>], frame: f32) -> Option<Vec<u8>> {
    let at = |k: &Vec<u8>| u16::from_le_bytes([k[0], k[1]]) as f32;
    let next = keys.iter().position(|k| at(k) >= frame)?;
    if next == 0 || at(&keys[next]) == frame { return Some(keys[next].clone()) }
    let (a, b) = (&keys[next - 1], &keys[next]);
    let t = (frame - at(a)) / (at(b) - at(a));
    let n = (a.len() - 2) / 4;
    let mut v: Vec<f32> = (0..n).map(|i| f32_at(a, 2 + 4 * i)).collect();
    let w: Vec<f32> = (0..n).map(|i| f32_at(b, 2 + 4 * i)).collect();
    let flip = rotation && v.iter().zip(&w).map(|(x, y)| x * y).sum::<f32>() < 0.0;
    for i in 0..n { v[i] += ((if flip { -w[i] } else { w[i] }) - v[i]) * t }
    if rotation {
        let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
        v.iter_mut().for_each(|x| *x /= len);
    }
    let mut out = a[..2].to_vec();
    for x in v { out.extend(x.to_le_bytes()) }
    Some(out)
}

/// The tracks `set` has for one joint reduced to the single key at `frame` (`None`: the first key, the picker's pose).
fn sampled(tracks: &Tracks, frame: Option<f32>) -> Tracks {
    let Some(frame) = frame else { return tracks.clone() };
    tracks.iter().map(|(kind, keys)| (*kind, key_at(*kind == 0, keys, frame).or_else(|| keys.last().cloned()).into_iter().collect())).collect()
}

/// Every joint's world matrix in the pose of animation `set` at `frame` (`None`: the first key; `set` `None`: the bind pose).
fn joints(model: &Model, set: Option<usize>, frame: Option<f32>) -> HashMap<Vec<u8>, M> {
    let anim = set.and_then(|s| model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).nth(s));
    let mut tracks: HashMap<&[u8], Tracks> = HashMap::new();
    if let Some(a) = anim {
        for item in &a.items { if let AnimationItem::Joint(name, t) = item { tracks.insert(name, sampled(t, frame)); } }
    }
    fn walk(f: &Frame, parent: &M, tracks: &HashMap<&[u8], Tracks>, out: &mut HashMap<Vec<u8>, M>) {
        let rest = f.items.iter().find_map(|i| if let FrameItem::Matrix(m) = i { Some(floats(m)) } else { None }).unwrap_or(IDENT);
        let at = tracks.get(f.name.as_slice()).map_or(rest, |t| local(t, &rest));
        let world = mul(&at, parent);
        for item in &f.items { if let FrameItem::Child(c) = item { walk(c, &world, tracks, out) } }
        out.insert(f.name.clone(), world);
    }
    let mut out = HashMap::new();
    for item in &model.items {
        if let Top::Frame(f) = item && f.is_skeleton() { walk(f, &IDENT, &tracks, &mut out) }
    }
    out
}

/// The frames animation `set` hides at `frame` (`None`: its first keys; `set` `None`: nothing hidden): its visibility tracks
/// (kind 9, a key's byte after its frame, 0 hidden), each holding from its key to the next, the first key before it. The
/// game shows and hides the janken hands (`opt11_goo_L`...), the cards in hand and the disk's pieces this way, one hand
/// shape at a time.
pub fn hidden(model: &Model, set: Option<usize>, frame: Option<f32>) -> HashSet<Vec<u8>> {
    let Some(anim) = set.and_then(|s| model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).nth(s)) else {
        return HashSet::new();
    };
    let at = |k: &Vec<u8>| u16::from_le_bytes([k[0], k[1]]) as f32;
    let mut out = HashSet::new();
    for item in &anim.items {
        let AnimationItem::Joint(name, tracks) = item else { continue };
        let Some((_, keys)) = tracks.iter().find(|t| t.0 == 9) else { continue };
        let key = match frame {
            None => keys.first(),
            Some(f) => keys.iter().rev().find(|k| at(k) <= f).or_else(|| keys.first()),
        };
        if key.is_some_and(|k| k.get(2) == Some(&0)) { out.insert(name.clone()); }
    }
    out
}

/// Each joint's skinning matrix in the pose of `set` at `frame` (`None`: the first key; `set` `None`: the bind pose): its
/// inverse bind matrix (the first mesh weighted to it has it; otherwise the bind pose's inverse) times its world matrix, as
/// the skinning here applies it to a bind-pose point (row vectors, the game's axes). What a joint does to what it carries.
pub fn skin_matrices(model: &Model, set: Option<usize>, frame: Option<f32>) -> HashMap<Vec<u8>, [f32; 16]> {
    skin_matrices_with(model, set, frame, &inverse_binds(model))
}

/// [`skin_matrices`] with the inverse bind matrices given (`inverse`: by joint), for a joint no mesh of `model` is weighted to:
/// its stored frames are not its bind pose, so their inverse (the fallback) drags a mesh another model weights to it (the
/// donor's own body on `L_hand_exp`, which a composed figure drops).
pub fn skin_matrices_with(model: &Model, set: Option<usize>, frame: Option<f32>, inverse: &HashMap<Vec<u8>, [f32; 16]>) -> HashMap<Vec<u8>, [f32; 16]> {
    let world = joints(model, set, frame);
    let bind = joints(model, None, None);
    world.iter().map(|(name, w)| {
        let inv = inverse.get(name).copied().or_else(|| bind.get(name).map(invert)).unwrap_or(IDENT);
        (name.clone(), mul(&inv, w))
    }).collect()
}

/// Each joint's inverse bind matrix, from the first mesh of `model` weighted to it.
pub fn inverse_binds(model: &Model) -> HashMap<Vec<u8>, [f32; 16]> {
    let mut inverse: HashMap<Vec<u8>, M> = HashMap::new();
    fn walk(f: &Frame, out: &mut HashMap<Vec<u8>, M>) {
        for item in &f.items {
            match item {
                FrameItem::Mesh(m) => for p in &m.parts {
                    if let MeshPart::Weights(w) = p { out.entry(w.joint.clone()).or_insert_with(|| floats(&w.matrix)); }
                },
                FrameItem::Child(c) => walk(c, out),
                _ => {}
            }
        }
    }
    for item in &model.items { if let Top::Frame(f) = item { walk(f, &mut inverse) } }
    inverse
}

/// The inverse bind matrices a designer's rig gives a composed figure (`tools/models/export-rig.py` `skeleton`, which a part
/// exported from Blender binds to): the figure's own, then the donor's, then for a joint neither weights its place on the rig
/// as a translation (the binds of an exported part): an `L_` joint at the mirror of the donor's `R_` twin (np005 weights
/// `R_eye` and not `L_eye`), a face joint where the avatar faces (`faces`: mf001, ff000) bind it. Without them such a joint's
/// skinning matrix falls back to its stored frames, which are not its bind pose: the motion handed to Blender threw a face
/// weighted to np005's `L_eye` 17 units off its head, while the game, binding it from the face itself, drew it right.
pub fn rig_inverse_binds(model: &Model, donor: &Model, faces: &[Model]) -> HashMap<Vec<u8>, [f32; 16]> {
    let mut inverse = inverse_binds(model);
    let donor = inverse_binds(donor);
    for (joint, m) in &donor { inverse.entry(joint.clone()).or_insert(*m); }
    let faces: Vec<_> = faces.iter().map(inverse_binds).collect();
    for joint in joints(model, None, None).into_keys() {
        if inverse.contains_key(&joint) { continue }
        let twin = joint.strip_prefix(&b"L_"[..]).map(|rest| [&b"R_"[..], rest].concat());
        let place = match twin.and_then(|t| donor.get(&t)) {
            Some(m) => { let [x, y, z] = bind_position(m); Some([-x, y, z]) }
            None => faces.iter().find_map(|f| f.get(&joint)).map(bind_position),
        };
        if let Some([x, y, z]) = place { inverse.insert(joint, [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -x, -y, -z, 1.]); }
    }
    inverse
}

/// Where a joint sits at bind, from its inverse bind matrix (row vectors: a rotation, then a translation `t`): `-t * R^T`.
pub fn bind_position(m: &[f32; 16]) -> [f32; 3] {
    let t = [m[12], m[13], m[14]];
    [0, 1, 2].map(|i| -(t[0] * m[i * 4] + t[1] * m[i * 4 + 1] + t[2] * m[i * 4 + 2]))
}

/// Each mesh of `model` (by its name, in the order met) with every corner's position skinned into the bind pose (`joints(model,
/// None, None)`, each weight's own inverse bind matrix, as the renderer draws a T-pose): where the game shows the mesh at rest.
/// A mesh's stored positions are its bind pose only when its inverse bind matrices are its joints' rest; the game's own models
/// do not all keep to that, so a tool that rebuilds them on the rest skeleton (Blender) takes these.
pub fn bind_positions(model: &Model) -> Vec<(Vec<u8>, Vec<[f32; 3]>)> { positions(model, None) }

/// The same in the first frame of animation set `set` (None: the bind pose).
pub fn positions(model: &Model, set: Option<usize>) -> Vec<(Vec<u8>, Vec<[f32; 3]>)> {
    let world = joints(model, set, None);
    let mut out = vec![];
    fn walk(f: &Frame, world: &HashMap<Vec<u8>, M>, out: &mut Vec<(Vec<u8>, Vec<[f32; 3]>)>) {
        for item in &f.items {
            match item {
                FrameItem::Mesh(mesh) => {
                    let n = mesh.positions.len() / 12;
                    let raw: Vec<[f32; 3]> = (0..n).map(|i| [f32_at(&mesh.positions, i * 12), f32_at(&mesh.positions, i * 12 + 4), f32_at(&mesh.positions, i * 12 + 8)]).collect();
                    let (mut sum, mut total) = (vec![[0.0f32; 3]; n], vec![0.0f32; n]);
                    for part in &mesh.parts {
                        let MeshPart::Weights(wt) = part else { continue };
                        let Some(joint) = world.get(&wt.joint) else { continue };
                        let m = mul(&floats(&wt.matrix), joint);
                        let mut k = 0;
                        for &(start, len) in &wt.ids {
                            for c in start..start + len as u16 {
                                let weight = f32::from_le_bytes(wt.values[k]);
                                k += 1;
                                let c = c as usize;
                                if c >= n { continue }
                                let p = point(raw[c], &m);
                                for a in 0..3 { sum[c][a] += p[a] * weight }
                                total[c] += weight;
                            }
                        }
                    }
                    out.push((mesh.name.clone(), (0..n).map(|c| if total[c] > 0.0 { [sum[c][0] / total[c], sum[c][1] / total[c], sum[c][2] / total[c]] } else { raw[c] }).collect()));
                }
                FrameItem::Child(c) => walk(c, world, out),
                _ => {}
            }
        }
    }
    for item in &model.items { if let Top::Frame(f) = item && !f.is_skeleton() { walk(f, &world, &mut out) } }
    out
}

/// The inverse of an affine matrix (row vectors, translation in the last row).
pub fn invert(m: &M) -> M {
    let a = [[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det.abs() < 1e-12 { return IDENT }
    let c = |r: usize, k: usize| {
        let (r1, r2, k1, k2) = ((r + 1) % 3, (r + 2) % 3, (k + 1) % 3, (k + 2) % 3);
        (a[r1][k1] * a[r2][k2] - a[r1][k2] * a[r2][k1]) / det
    };
    let mut o = IDENT;
    for r in 0..3 { for k in 0..3 { o[r * 4 + k] = c(k, r) } }
    for k in 0..3 { o[12 + k] = -(m[12] * o[k] + m[13] * o[4 + k] + m[14] * o[8 + k]) }
    o
}

/// A decoded texture.
struct Texture { w: usize, h: usize, rgba: Vec<u8>, mips: Vec<Texture> }

impl Texture {
    /// The picture with its mipmaps: each half the size of the one before (2x2 texels averaged), down to one texel.
    fn with_mips(mut self) -> Texture {
        let mut level = Texture { w: self.w, h: self.h, rgba: self.rgba.clone(), mips: vec![] };
        while level.w > 1 || level.h > 1 {
            let (w, h) = ((level.w / 2).max(1), (level.h / 2).max(1));
            let mut rgba = vec![0u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    for k in 0..4 {
                        let at = |i: usize, j: usize| level.rgba[((j.min(level.h - 1)) * level.w + i.min(level.w - 1)) * 4 + k] as u32;
                        rgba[(y * w + x) * 4 + k] = ((at(2 * x, 2 * y) + at(2 * x + 1, 2 * y) + at(2 * x, 2 * y + 1) + at(2 * x + 1, 2 * y + 1) + 2) / 4) as u8;
                    }
                }
            }
            level = Texture { w, h, rgba, mips: vec![] };
            self.mips.push(Texture { w, h, rgba: level.rgba.clone(), mips: vec![] });
        }
        self
    }

    /// The picture at (u, v) as the client's filtering reads it for a triangle whose texels are `lod` mip levels finer than
    /// the screen's pixels (0: a texel a pixel): the two nearest levels, each filtered, blended.
    fn filtered(&self, u: f32, v: f32, lod: f32) -> [u8; 4] {
        let lod = lod.clamp(0.0, self.mips.len() as f32);
        let level = |i: usize| if i == 0 { self } else { &self.mips[i - 1] };
        let (lo, t) = (lod.floor() as usize, lod - lod.floor());
        let a = level(lo).bilinear(u, v);
        if t < 1e-3 || lo >= self.mips.len() { return a }
        let b = level(lo + 1).bilinear(u, v);
        std::array::from_fn(|k| (a[k] as f32 * (1.0 - t) + b[k] as f32 * t).round() as u8)
    }

    /// The picture at (u, v) as a filtering client reads it: the four nearest texels blended by distance, wrapping round.
    fn bilinear(&self, u: f32, v: f32) -> [u8; 4] {
        let (x, y) = ((u - u.floor()) * self.w as f32 - 0.5, (v - v.floor()) * self.h as f32 - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |i: f32, j: f32| {
            let (i, j) = (i.rem_euclid(self.w as f32) as usize, j.rem_euclid(self.h as f32) as usize);
            &self.rgba[(j * self.w + i) * 4..][..4]
        };
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        std::array::from_fn(|k| {
            let top = a[k] as f32 * (1.0 - fx) + b[k] as f32 * fx;
            let bottom = c[k] as f32 * (1.0 - fx) + d[k] as f32 * fx;
            (top * (1.0 - fy) + bottom * fy).round() as u8
        })
    }
}

fn decode(png: &[u8]) -> Option<Texture> {
    let mut decoder = png::Decoder::new(png);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..w * h * 4].to_vec(),
        png::ColorType::Rgb => buf[..w * h * 3].chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf[..w * h * 2].chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => buf[..w * h].iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(Texture { w, h, rgba, mips: vec![] }.with_mips())
}

/// What to draw and how: the animation set to pose by (46 is the picker's standing pose; `None` the T-pose), the
/// window on the figure (`centre` x and y, `height` of world units shown) and the picture's size.
pub struct View {
    /// The line drawn round the figure and where its parts overlap, in pixels of the final picture (0: none).
    pub outline: f32,
    pub set: Option<usize>,
    pub centre: [f32; 2],
    pub height: f32,
    /// How far the figure is turned about its own middle, in degrees: towards the picture's left above 0, from the front at 0.
    pub turn: f32,
    pub width_px: usize,
    pub height_px: usize,
}

/// The figure seen from the front: RGBA, row by row, `background` giving each pixel's colour from its position (0-1).
/// `textures` gives a texture's PNG by file name. Meshes of the duel's props (`opt...`, the cards and disk) are left
/// out; a pixel of a texture that is less than half opaque is skipped.
pub fn front(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, view: &View, background: impl Fn(f32, f32) -> [u8; 4]) -> Vec<u8> {
    let layers = layers(model, textures, view);
    let (w, h) = (view.width_px, view.height_px);
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            match layers.colour[y * w + x] {
                Some(c) => out.extend([c[0], c[1], c[2], 255]),
                None => out.extend(background((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)),
            }
        }
    }
    out
}

/// What [`layers`] drew: each pixel's colour (`None`: nothing there), its distance and which mesh drew it (1 on).
struct Layers {
    colour: Vec<Option<[u8; 3]>>,
    depth: Vec<f32>,
    id: Vec<u16>,
}

/// Where a skinned point lands: its picture position in pixels, its distance along the view and the reciprocal of its
/// perspective divisor (1 for an orthographic view), which [`layers_with`] interpolates textures by.
type Projection<'a> = &'a dyn Fn([f32; 3]) -> (f32, f32, f32, f32);

fn layers(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, view: &View) -> Layers {
    let (w, h) = (view.width_px, view.height_px);
    let scale = h as f32 / view.height;
    let (sin, cos) = view.turn.to_radians().sin_cos();
    let project = |p: [f32; 3]| {
        let (x, z) = (p[0] * cos + p[2] * sin, p[2] * cos - p[0] * sin);
        ((x - view.centre[0]) * scale + w as f32 / 2.0, (view.centre[1] - p[1]) * scale + h as f32 / 2.0, z, 1.0)
    };
    layers_with(model, textures, view.set, None, (w, h), (false, false, 1.0), &project)
}

fn layers_with(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, set: Option<usize>, frame: Option<f32>, size: (usize, usize), (props, client, factor): (bool, bool, f32), project: Projection) -> Layers {
    let world = joints(model, set, frame);
    let materials: HashMap<Vec<u8>, &crate::mdl::Material> = model.items.iter().filter_map(|i| if let Top::Material(n, m) = i { Some((n.to_ascii_lowercase(), m)) } else { None }).collect();
    let mut cache: HashMap<String, Option<Texture>> = HashMap::new();
    let (w, h) = size;
    let mut depth = vec![f32::INFINITY; w * h];
    let mut pixels: Vec<Option<[u8; 3]>> = vec![None; w * h];
    let mut ids = vec![0u16; w * h];
    let mut mesh_id = 0u16;
    let mut draw = |mesh: &crate::mdl::Mesh| {
        mesh_id = mesh_id.saturating_add(1);
        let n = mesh.positions.len() / 12;
        let mut pos: Vec<[f32; 3]> = (0..n).map(|i| [f32_at(&mesh.positions, i * 12), f32_at(&mesh.positions, i * 12 + 4), f32_at(&mesh.positions, i * 12 + 8)]).collect();
        // Skin: each corner is the weighted sum of its joints' positions.
        let raw = pos.clone();
        let mut sum = vec![[0.0f32; 3]; n];
        let mut total = vec![0.0f32; n];
        for part in &mesh.parts {
            let MeshPart::Weights(wt) = part else { continue };
            let Some(joint) = world.get(&wt.joint) else { continue };
            let m = mul(&floats(&wt.matrix), joint);
            let mut k = 0;
            for &(start, len) in &wt.ids {
                for c in start..start + len as u16 {
                    let weight = f32::from_le_bytes(wt.values[k]);
                    k += 1;
                    let c = c as usize;
                    if c >= n { continue }
                    let p = point(raw[c], &m);
                    for a in 0..3 { sum[c][a] += p[a] * weight }
                    total[c] += weight;
                }
            }
        }
        for c in 0..n { if total[c] > 0.0 { pos[c] = [sum[c][0] / total[c], sum[c][1] / total[c], sum[c][2] / total[c]] } }
        let uvs: Vec<[f32; 2]> = mesh.parts.iter().find_map(|p| if let MeshPart::Uvs(u) = p { Some(u) } else { None })
            .map(|u| (0..u.len() / 8).map(|i| [f32_at(u, i * 8), f32_at(u, i * 8 + 4)]).collect()).unwrap_or_default();
        let list = mesh.parts.iter().find_map(|p| if let MeshPart::Materials { per_face, materials, .. } = p { Some((per_face, materials)) } else { None });
        let screen: Vec<(f32, f32, f32, f32)> = pos.iter().map(|&p| project(p)).collect();
        let mut corner = 0;
        for (face, &size) in mesh.face_sizes.iter().enumerate() {
            let size = size as usize;
            let pick = list.and_then(|(per_face, materials)| materials.get(per_face.as_ref().map_or(0, |p| p[face] as usize)));
            let file = pick.and_then(|m| match m {
                MaterialRef::Named(name) => materials.get(&name.to_ascii_lowercase()).and_then(|m| m.textures.first().cloned()),
                MaterialRef::Inline(_, m) => m.textures.first().cloned(),
            }).map(|t| String::from_utf8_lossy(&t).rsplit(['\\', '/']).next().unwrap_or("").to_string());
            let tex = file.and_then(|f| cache.entry(f.clone()).or_insert_with(|| textures(&f).and_then(|p| decode(&p))).as_ref());
            for t in 1..size - 1 {
                let idx = [corner, corner + t, corner + t + 1];
                let tri: Vec<([f32; 3], [f32; 2])> = idx.iter().map(|&i| (pos[i], uvs.get(i).copied().unwrap_or([0.0, 0.0]))).collect();
                let sc = [screen[idx[0]], screen[idx[1]], screen[idx[2]]];
                // A corner at or behind the camera is not finite: the triangle is dropped (no clipping).
                if sc.iter().any(|c| !c.0.is_finite() || !c.1.is_finite() || !c.2.is_finite()) { continue }
                let s: Vec<(f32, f32)> = sc.iter().map(|c| (c.0, c.1)).collect();
                let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
                if area.abs() < 1e-6 { continue }
                // A face seen from behind (its corners the other way round on the picture than from outside) is dropped.
                if client && area > 0.0 { continue }
                // the mip level: how many texels of the picture fall on one pixel of the final picture
                let lod = match tex {
                    Some(tx) if client => {
                        let (a, b, c) = (tri[0].1, tri[1].1, tri[2].1);
                        let texels = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() / 2.0 * (tx.w * tx.h) as f32;
                        let pixels = area.abs() / 2.0 / (factor * factor);
                        if texels > 0.0 && pixels > 0.0 { 0.5 * (texels / pixels).log2() } else { 0.0 }
                    }
                    _ => 0.0,
                };
                let (x0, x1) = (s.iter().map(|p| p.0).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize, (s.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max).ceil().min(w as f32 - 1.0)).max(0.0) as usize);
                let (y0, y1) = (s.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize, (s.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil().min(h as f32 - 1.0)).max(0.0) as usize);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let l0 = ((s[1].0 - px) * (s[2].1 - py) - (s[2].0 - px) * (s[1].1 - py)) / area;
                        let l1 = ((s[2].0 - px) * (s[0].1 - py) - (s[0].0 - px) * (s[2].1 - py)) / area;
                        let l2 = 1.0 - l0 - l1;
                        if l0 < -1e-4 || l1 < -1e-4 || l2 < -1e-4 { continue }
                        // Perspective-correct weights (all 1 / w equal in an orthographic view, so the same barycentrics).
                        let (a0, a1, a2) = (l0 * sc[0].3, l1 * sc[1].3, l2 * sc[2].3);
                        let norm = a0 + a1 + a2;
                        let (l0, l1, l2) = (a0 / norm, a1 / norm, a2 / norm);
                        let z = l0 * sc[0].2 + l1 * sc[1].2 + l2 * sc[2].2;
                        if z >= depth[y * w + x] { continue }
                        let colour = match tex {
                            Some(tx) => {
                                let u = l0 * tri[0].1[0] + l1 * tri[1].1[0] + l2 * tri[2].1[0];
                                let v = l0 * tri[0].1[1] + l1 * tri[1].1[1] + l2 * tri[2].1[1];
                                let p = if client { tx.filtered(u, v, lod) } else {
                                    let tx_x = ((u - u.floor()) * tx.w as f32) as usize % tx.w;
                                    let tx_y = ((v - v.floor()) * tx.h as f32) as usize % tx.h;
                                    let p = &tx.rgba[(tx_y * tx.w + tx_x) * 4..][..4];
                                    [p[0], p[1], p[2], p[3]]
                                };
                                if p[3] < 128 { continue }
                                [p[0], p[1], p[2]]
                            }
                            None => [200, 200, 200],
                        };
                        depth[y * w + x] = z;
                        pixels[y * w + x] = Some(colour);
                        ids[y * w + x] = mesh_id;
                    }
                }
            }
            corner += size;
        }
    };
    // what the set hides at this frame (the janken hands but one, the cards out of play) is not drawn
    let hide = hidden(model, set, frame);
    fn each(frame: &Frame, props: bool, hide: &HashSet<Vec<u8>>, f: &mut impl FnMut(&crate::mdl::Mesh)) {
        for item in &frame.items {
            match item {
                FrameItem::Mesh(m) if props || (!m.name.starts_with(b"opt") && !is_prop(m)) => f(m),
                FrameItem::Child(c) if !hide.contains(&c.name) => each(c, props, hide, f),
                _ => {}
            }
        }
    }
    for item in &model.items {
        if let Top::Frame(f) = item && !f.is_skeleton() && !hide.contains(&f.name) { each(f, props, &hide, &mut draw) }
    }
    Layers { colour: pixels, depth, id: ids }
}

/// A mesh weighted only to props' joints: the duel disk (`disc_root`...), a card in hand, the janken hands.
fn is_prop(mesh: &crate::mdl::Mesh) -> bool {
    let mut any = false;
    for p in &mesh.parts {
        if let MeshPart::Weights(w) = p {
            if ![&b"disc_"[..], b"disk_", b"card_", b"R_hand", b"L_hand"].iter().any(|x| w.joint.starts_with(x)) { return false }
            any = true;
        }
    }
    any
}

/// RGBA pixels as a PNG.
pub fn png(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    {
        let mut encoder = png::Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a PNG header in memory");
        writer.write_image_data(rgba).expect("a PNG in memory");
    }
    out
}

/// Marks the pixels of `layers` an outline goes on, `radius` pixels thick: the figure's silhouette, and where one part
/// (hair, a collar, an arm) lies in front of another, or a part folds over itself, on the farther one's side. The edge
/// pixels are found by looking at their four neighbours, then grown by stamping a disc round each.
fn outline_mask(l: &Layers, w: usize, h: usize, radius: usize) -> Vec<bool> {
    let r = radius as isize;
    let mut mask = vec![false; w * h];
    let edge = |i: usize, j: usize| match l.colour[j] {
        // Nothing there: the silhouette. A nearer surface: the other part's edge (parts over the face a hair's width
        // apart count; the eyes, which sit in the face, do not).
        None => true,
        Some(_) => l.depth[j] < l.depth[i] - if l.id[j] != l.id[i] { 2.5 } else { 5.0 },
    };
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if l.colour[i].is_none() { continue }
            let near = [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)];
            if !near.iter().flatten().any(|&j| edge(i, j)) { continue }
            for dy in -(r - 1)..=r - 1 {
                for dx in -(r - 1)..=r - 1 {
                    if dx * dx + dy * dy > r * r { continue }
                    let (nx, ny) = (x as isize + dx, y as isize + dy);
                    if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize { continue }
                    mask[ny as usize * w + nx as usize] = true;
                }
            }
        }
    }
    mask
}

/// [`front`] drawn `factor` times as large each way and averaged down (smooth edges), on `background` (RGBA per pixel
/// from its position, 0-1 each way; the figure's edge pixels blend into it), with `view.outline` pixels of dark line
/// along the silhouette and where parts overlap.
pub fn smooth(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, view: &View, factor: usize, background: impl Fn(f32, f32) -> [u8; 4]) -> Vec<u8> {
    let big = View { outline: 0.0, set: view.set, centre: view.centre, height: view.height, turn: view.turn, width_px: view.width_px * factor, height_px: view.height_px * factor };
    let layers = layers(model, textures, &big);
    downsample(layers, (big.width_px, big.height_px), view.outline, (view.width_px, view.height_px), factor, background)
}

/// [`smooth`]'s second half: the outline on `layers` (drawn `factor` times as large as the `(w, h)` result), then each
/// block of `factor` x `factor` pixels averaged over the part of it the figure covers, on `background`.
fn downsample(mut layers: Layers, (bw, bh): (usize, usize), outline: f32, (w, h): (usize, usize), factor: usize, background: impl Fn(f32, f32) -> [u8; 4]) -> Vec<u8> {
    if outline > 0.0 {
        let mask = outline_mask(&layers, bw, bh, ((outline * factor as f32 / 2.0).round() as usize).max(1));
        for (c, &on) in layers.colour.iter_mut().zip(&mask) {
            if on && let Some(c) = c { for v in c.iter_mut() { *v = (*v as f32 * 0.22) as u8 } }
        }
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (mut covered, mut sum) = (0u32, [0u32; 3]);
            for dy in 0..factor {
                for dx in 0..factor {
                    if let Some(p) = layers.colour[(y * factor + dy) * bw + x * factor + dx] {
                        covered += 1;
                        for c in 0..3 { sum[c] += p[c] as u32 }
                    }
                }
            }
            let bg = background((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            let n = (factor * factor) as u32;
            if covered == 0 { out.extend(bg); continue }
            let a = covered as f32 / n as f32;
            let fg = [0, 1, 2].map(|c| sum[c] as f32 / covered as f32);
            // The figure over the background: straight alpha out.
            let out_a = a + bg[3] as f32 / 255.0 * (1.0 - a);
            for c in 0..3 { out.push(((fg[c] * a + bg[c] as f32 * bg[3] as f32 / 255.0 * (1.0 - a)) / out_a).round() as u8) }
            out.push((out_a * 255.0).round() as u8);
        }
    }
    out
}

/// A perspective camera: the eye, the point it looks at and the vertical field of view in radians. The game's cut-in
/// camera is one: [`set_camera`] reads it from an animation set's camera keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub fov: f32,
}

/// What a [`shot`] looks through: the set's own camera or one given (perspective), or an orthographic window on the figure
/// turned `yaw` radians about the vertical axis (0 the front, pi the back, pi/2 the figure's left side).
#[derive(Clone, Copy, Debug)]
pub enum Lens {
    Perspective(Camera),
    Orthographic { centre: [f32; 2], height: f32, yaw: f32 },
}

/// One picture: the pose (`set` at `frame`, `None` the first key; `set` `None` the bind pose), the lens, the size, the outline
/// width in pixels, whether the duel's props (disk, cards, janken hands) are drawn and whether it is drawn as the client draws:
/// back faces dropped (its default culling: a face is drawn from outside only, docs/client-internals.md) and the pictures
/// filtered (bilinear) rather than read texel by texel.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub set: Option<usize>,
    pub frame: Option<f32>,
    pub lens: Lens,
    pub width_px: usize,
    pub height_px: usize,
    pub outline: f32,
    pub props: bool,
    pub client: bool,
}

/// The camera animation set `set` has at `frame` (`None`: its first keys): position and target keys as stored, the field of
/// view times 0.6 as the client's `animateCamera` (`0x591D00`) does. `None` when the set has no camera keys.
pub fn set_camera(model: &Model, set: usize, frame: Option<f32>) -> Option<Camera> {
    let Top::Animation(a) = model.items.iter().filter(|i| matches!(i, Top::Animation(_))).nth(set)? else { return None };
    let tracks = a.items.iter().find_map(|i| if let AnimationItem::Camera(t) = i { Some(t) } else { None })?;
    let key = |kind: u8| -> Option<Vec<u8>> {
        let keys = &tracks.iter().find(|t| t.0 == kind)?.1;
        match frame { Some(f) => key_at(false, keys, f).or_else(|| keys.last().cloned()), None => keys.first().cloned() }
    };
    let v3 = |k: &[u8]| [f32_at(k, 2), f32_at(k, 6), f32_at(k, 10)];
    Some(Camera { eye: v3(&key(0)?), target: v3(&key(1)?), fov: f32_at(&key(2)?, 2) * 0.6 })
}

/// The last key frame of animation set `set` (its length: 1 when it has none).
pub fn set_frames(model: &Model, set: usize) -> u16 {
    let Some(Top::Animation(a)) = model.items.iter().filter(|i| matches!(i, Top::Animation(_))).nth(set) else { return 1 };
    let last = |t: &Tracks| t.iter().filter(|(kind, _)| *kind != 9).flat_map(|(_, keys)| keys.iter().map(|k| u16::from_le_bytes([k[0], k[1]]))).max().unwrap_or(1);
    a.items.iter().map(|i| match i { AnimationItem::Joint(_, t) | AnimationItem::Camera(t) => last(t) }).max().unwrap_or(1)
}

fn look_at(c: &Camera) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let norm = |v: [f32; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9); [v[0] / l, v[1] / l, v[2] / l] };
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let f = norm([c.target[0] - c.eye[0], c.target[1] - c.eye[1], c.target[2] - c.eye[2]]);
    let r = norm(cross([0.0, 1.0, 0.0], f));
    (f, r, cross(f, r))
}

/// A picture of the figure ([`Shot`]), drawn `factor` times as large each way and averaged down onto `background` (RGBA
/// from the position, 0-1), with the shot's outline. The perspective view is the left-handed y-up one of the game's
/// camera: the eye looks along its forward axis, +x is the picture's right.
pub fn shot(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, shot: &Shot, factor: usize, background: impl Fn(f32, f32) -> [u8; 4]) -> Vec<u8> {
    let (bw, bh) = (shot.width_px * factor, shot.height_px * factor);
    let layers = match shot.lens {
        Lens::Orthographic { centre, height, yaw } => {
            let scale = bh as f32 / height;
            let (s, c) = yaw.sin_cos();
            let project = move |p: [f32; 3]| {
                let (x, z) = (p[0] * c + p[2] * s, -p[0] * s + p[2] * c);
                ((x - centre[0]) * scale + bw as f32 / 2.0, (centre[1] - p[1]) * scale + bh as f32 / 2.0, z, 1.0)
            };
            layers_with(model, textures, shot.set, shot.frame, (bw, bh), (shot.props, shot.client, factor as f32), &project)
        }
        Lens::Perspective(cam) => {
            let (f, r, u) = look_at(&cam);
            let focal = bh as f32 / 2.0 / (cam.fov / 2.0).tan();
            let project = move |p: [f32; 3]| {
                let d = [p[0] - cam.eye[0], p[1] - cam.eye[1], p[2] - cam.eye[2]];
                let dot = |a: [f32; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
                let z = dot(f);
                if z < 1.0 { return (f32::NAN, f32::NAN, f32::NAN, 0.0) }
                (bw as f32 / 2.0 + dot(r) / z * focal, bh as f32 / 2.0 - dot(u) / z * focal, z, 1.0 / z)
            };
            layers_with(model, textures, shot.set, shot.frame, (bw, bh), (shot.props, shot.client, factor as f32), &project)
        }
    };
    downsample(layers, (bw, bh), shot.outline, (shot.width_px, shot.height_px), factor, background)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filtered_picture_blends_the_texels_between_their_centres() {
        let t = Texture { w: 2, h: 1, rgba: vec![0, 0, 0, 255, 200, 100, 50, 255], mips: vec![] };
        assert_eq!(t.bilinear(0.25, 0.5), [0, 0, 0, 255], "a texel's centre is the texel");
        assert_eq!(t.bilinear(0.5, 0.5), [100, 50, 25, 255], "halfway between the two centres is half of each");
        assert_eq!(t.bilinear(0.0, 0.5), [100, 50, 25, 255], "the edge wraps round to the other side, as the client's sampler does");
    }
    #[test]
    fn a_picture_seen_small_reads_its_averaged_mip_level() {
        // one-texel stripes, black and white: seen a texel a pixel they stay stripes, seen four to a pixel they are grey,
        // as the client's mipmaps make them (a stripe pattern came out flat grey in the game)
        let rgba = (0..16).flat_map(|i| if i % 2 == 0 { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
        let t = Texture { w: 4, h: 4, rgba, mips: vec![] }.with_mips();
        assert_eq!(t.mips.len(), 2);
        assert_eq!(t.filtered(0.125, 0.125, 0.0)[0], 0);
        assert!((t.filtered(0.125, 0.125, 1.0)[0] as i32 - 128).abs() <= 1);
    }


    fn key(frame: u16, v: &[f32]) -> Vec<u8> {
        let mut k = frame.to_le_bytes().to_vec();
        for x in v { k.extend(x.to_le_bytes()) }
        k
    }

    #[test]
    fn a_frame_is_hidden_from_a_key_of_zero_until_its_next_key() {
        let vis = |frame: u16, on: u8| { let mut k = frame.to_le_bytes().to_vec(); k.push(on); k };
        let set = crate::mdl::Animation { name: b"summon_00c".to_vec(), items: vec![
            AnimationItem::Joint(b"opt11_goo_L".to_vec(), vec![(9, vec![vis(0, 1), vis(10, 0), vis(20, 1)])]),
            AnimationItem::Joint(b"opt15_par_L".to_vec(), vec![(9, vec![vis(5, 0)])]),
        ] };
        let model = Model { items: vec![Top::Animation(set)] };
        let at = |f: Option<f32>| { let mut v: Vec<String> = hidden(&model, Some(0), f).into_iter().map(|n| String::from_utf8(n).unwrap()).collect(); v.sort(); v };
        assert_eq!(at(None), vec!["opt15_par_L"]);                            // the first keys: goo shown, par hidden
        assert_eq!(at(Some(0.0)), vec!["opt15_par_L"]);                       // before a track's first key, that key holds
        assert_eq!(at(Some(12.0)), vec!["opt11_goo_L", "opt15_par_L"]);
        assert_eq!(at(Some(20.0)), vec!["opt15_par_L"]);
        assert!(hidden(&model, None, Some(12.0)).is_empty());                 // the bind pose hides nothing
    }

    #[test]
    fn a_joint_no_mesh_is_weighted_to_takes_the_inverse_bind_it_is_given_not_its_frames() {
        // one joint, `L_hand_exp`, whose stored frame (a translation of 5) is not its bind pose (a translation of 2)
        let mut frame = [0u8; 64];
        let m: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 5., 0., 0., 1.];
        for (i, v) in m.iter().enumerate() { frame[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes()) }
        let skel = Frame { name: b"under".to_vec(), items: vec![FrameItem::Child(Frame { name: b"L_hand_exp".to_vec(), items: vec![FrameItem::Matrix(frame)] })] };
        let model = Model { items: vec![Top::Frame(skel)] };
        assert!(inverse_binds(&model).is_empty());
        let fallback = skin_matrices(&model, None, None)[b"L_hand_exp".as_slice()];
        assert!((fallback[12]).abs() < 1e-6, "the frame's own inverse: no move at rest");
        let bind: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -2., 0., 0., 1.];
        let given = skin_matrices_with(&model, None, None, &HashMap::from([(b"L_hand_exp".to_vec(), bind)]))[b"L_hand_exp".as_slice()];
        assert!((given[12] - 3.0).abs() < 1e-6, "bound at 2, the frame at 5: a mesh there moves by 3");
    }

    #[test]
    fn an_affine_matrix_times_its_inverse_is_the_identity() {
        let (c, s) = (0.6f32, 0.8f32);
        let m: M = [c * 2.0, s * 2.0, 0., 0., -s, c, 0., 0., 0., 0., 1.5, 0., 3., -7., 11., 1.];
        let p = mul(&m, &invert(&m));
        for (i, v) in p.iter().enumerate() { assert!((v - IDENT[i]).abs() < 1e-5, "{i}: {v}") }
    }

    #[test]
    fn a_position_between_two_keys_is_their_blend_and_outside_the_keys_it_is_the_nearest() {
        let keys = vec![key(1, &[0.0, 10.0, 20.0]), key(11, &[100.0, 10.0, -20.0])];
        let at = |f: f32| key_at(false, &keys, f).map(|k| [f32_at(&k, 2), f32_at(&k, 6), f32_at(&k, 10)]);
        assert_eq!(at(6.0), Some([50.0, 10.0, 0.0]));
        assert_eq!(at(0.0), Some([0.0, 10.0, 20.0]), "before the first key");
        assert_eq!(at(11.0), Some([100.0, 10.0, -20.0]), "on a key");
        assert_eq!(at(12.0), None, "after the last: the caller holds the last key");
    }

    #[test]
    fn a_rotation_between_two_keys_stays_a_unit_quaternion_and_takes_the_short_way_round() {
        // w x y z: the identity, then the same rotation written with the opposite sign (q and -q are one rotation).
        let keys = vec![key(1, &[1.0, 0.0, 0.0, 0.0]), key(3, &[-1.0, 0.0, 0.0, 0.0])];
        let k = key_at(true, &keys, 2.0).unwrap();
        let q: Vec<f32> = (0..4).map(|i| f32_at(&k, 2 + 4 * i)).collect();
        assert!((q.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 1e-5 && q[0].abs() > 0.99, "{q:?}: no collapse through zero");
        let turn = vec![key(1, &[1.0, 0.0, 0.0, 0.0]), key(3, &[0.0, 1.0, 0.0, 0.0])];
        let k = key_at(true, &turn, 2.0).unwrap();
        let s = std::f32::consts::FRAC_1_SQRT_2;
        assert!((f32_at(&k, 2) - s).abs() < 1e-4 && (f32_at(&k, 6) - s).abs() < 1e-4, "halfway is 45 degrees about x");
    }

    #[test]
    fn a_perspective_camera_looks_down_its_axis_with_plus_x_to_the_right() {
        let cam = Camera { eye: [0.0, 0.0, -100.0], target: [0.0, 0.0, 0.0], fov: 1.0 };
        let (f, r, u) = look_at(&cam);
        assert_eq!((f, r, u), ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    }
}
