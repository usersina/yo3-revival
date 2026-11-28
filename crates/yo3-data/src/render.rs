//! A small software renderer for a composed figure ([`crate::figure`], [`crate::doll`]): the model skinned into the pose
//! of one animation set's first frame (the picker and talk scene play set 46, `posture_00`), seen from the front through
//! an orthographic window, textured, with the figure's body parts only (no duel disk, cards or janken hands). It makes
//! the launcher's portrait and duel faces of a composed figure, and the contact sheets the tools look at.
//!
//! Row vectors, translation in the last row (the game's matrices); the figure looks towards -z, +x is its left, y up;
//! the camera looks along +z, so the nearest surface has the smallest z and +x is the picture's right.

use crate::mdl::{AnimationItem, Frame, FrameItem, MaterialRef, MeshPart, Model, Top};
use std::collections::HashMap;

type M = [f32; 16];
type Tracks = Vec<(u8, Vec<Vec<u8>>)>;

const IDENT: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

fn floats(b: &[u8]) -> M {
    let mut m = [0.0; 16];
    for (i, c) in b.chunks(4).take(16).enumerate() { m[i] = f32::from_le_bytes(c.try_into().unwrap()) }
    m
}

fn mul(a: &M, b: &M) -> M {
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

/// Every joint's world matrix in the pose of animation `set` (`None`: the bind pose).
fn joints(model: &Model, set: Option<usize>) -> HashMap<Vec<u8>, M> {
    let anim = set.and_then(|s| model.items.iter().filter_map(|i| if let Top::Animation(a) = i { Some(a) } else { None }).nth(s));
    let mut tracks: HashMap<&[u8], &Tracks> = HashMap::new();
    if let Some(a) = anim {
        for item in &a.items { if let AnimationItem::Joint(name, t) = item { tracks.insert(name, t); } }
    }
    fn walk(f: &Frame, parent: &M, tracks: &HashMap<&[u8], &Tracks>, out: &mut HashMap<Vec<u8>, M>) {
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

/// A decoded texture.
struct Texture { w: usize, h: usize, rgba: Vec<u8> }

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
    Some(Texture { w, h, rgba })
}

/// What to draw and how: the animation set to pose by (46 is the picker's standing pose; `None` the T-pose), the
/// window on the figure (`centre` x and y, `height` of world units shown) and the picture's size.
pub struct View {
    /// The line drawn round the figure and where its parts overlap, in pixels of the final picture (0: none).
    pub outline: f32,
    pub set: Option<usize>,
    pub centre: [f32; 2],
    pub height: f32,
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

fn layers(model: &Model, textures: &dyn Fn(&str) -> Option<Vec<u8>>, view: &View) -> Layers {
    let world = joints(model, view.set);
    let materials: HashMap<Vec<u8>, &crate::mdl::Material> = model.items.iter().filter_map(|i| if let Top::Material(n, m) = i { Some((n.to_ascii_lowercase(), m)) } else { None }).collect();
    let mut cache: HashMap<String, Option<Texture>> = HashMap::new();
    let (w, h) = (view.width_px, view.height_px);
    let scale = h as f32 / view.height;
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
                let sx = |p: [f32; 3]| ((p[0] - view.centre[0]) * scale + w as f32 / 2.0, (view.centre[1] - p[1]) * scale + h as f32 / 2.0);
                let s: Vec<(f32, f32)> = tri.iter().map(|t| sx(t.0)).collect();
                let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
                if area.abs() < 1e-6 { continue }
                let (x0, x1) = (s.iter().map(|p| p.0).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize, (s.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max).ceil().min(w as f32 - 1.0)).max(0.0) as usize);
                let (y0, y1) = (s.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize, (s.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil().min(h as f32 - 1.0)).max(0.0) as usize);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let l0 = ((s[1].0 - px) * (s[2].1 - py) - (s[2].0 - px) * (s[1].1 - py)) / area;
                        let l1 = ((s[2].0 - px) * (s[0].1 - py) - (s[0].0 - px) * (s[2].1 - py)) / area;
                        let l2 = 1.0 - l0 - l1;
                        if l0 < -1e-4 || l1 < -1e-4 || l2 < -1e-4 { continue }
                        let z = l0 * tri[0].0[2] + l1 * tri[1].0[2] + l2 * tri[2].0[2];
                        if z >= depth[y * w + x] { continue }
                        let colour = match tex {
                            Some(tx) => {
                                let u = l0 * tri[0].1[0] + l1 * tri[1].1[0] + l2 * tri[2].1[0];
                                let v = l0 * tri[0].1[1] + l1 * tri[1].1[1] + l2 * tri[2].1[1];
                                let tx_x = ((u - u.floor()) * tx.w as f32) as usize % tx.w;
                                let tx_y = ((v - v.floor()) * tx.h as f32) as usize % tx.h;
                                let p = &tx.rgba[(tx_y * tx.w + tx_x) * 4..][..4];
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
    fn each(frame: &Frame, f: &mut impl FnMut(&crate::mdl::Mesh)) {
        for item in &frame.items {
            match item {
                FrameItem::Mesh(m) if !m.name.starts_with(b"opt") && !is_prop(m) => f(m),
                FrameItem::Child(c) => each(c, f),
                _ => {}
            }
        }
    }
    for item in &model.items {
        if let Top::Frame(f) = item && !f.is_skeleton() { each(f, &mut draw) }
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
    let big = View { outline: 0.0, set: view.set, centre: view.centre, height: view.height, width_px: view.width_px * factor, height_px: view.height_px * factor };
    let mut layers = layers(model, textures, &big);
    let (bw, bh) = (big.width_px, big.height_px);
    if view.outline > 0.0 {
        let mask = outline_mask(&layers, bw, bh, ((view.outline * factor as f32 / 2.0).round() as usize).max(1));
        for (c, &on) in layers.colour.iter_mut().zip(&mask) {
            if on && let Some(c) = c { for v in c.iter_mut() { *v = (*v as f32 * 0.22) as u8 } }
        }
    }
    let (w, h) = (view.width_px, view.height_px);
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
