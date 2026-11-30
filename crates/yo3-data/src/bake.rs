//! Secondary motion baked into a model's animation keys: the follow-through of a cape, a skirt, a collar or long hair.
//!
//! The game moves nothing by physics: every joint of every animation set is keyed. A figure's own cape joints take the avatar
//! master's keys, which move them in a few of the 53 sets only (the rest hold the cape at rest). [`swing`] computes what a
//! cape would do from the body's own motion in each set and writes it as rotation keys, one per frame at the set's rate:
//! for each swinging joint (parents first) the pivot's world motion gives the inertial force (the body's acceleration, in units of gravity) pushes the
//! hanging part off its rest direction (gravity itself is the rest pose: a body at rest or moving steadily moves nothing); a damped angular spring follows that push (semi-implicit Euler with fixed
//! substeps, so the same model gives the same keys). A set whose body motion starts and ends in the same pose is a loop
//! and is run to its steady cycle, so it loops without a jump. Angles are clamped.
//!
//! Collision: capsules on the body (the legs, the hips, the torso, the arms: [`CAPSULES`], from the donor's joints in every
//! frame) push a link's hanging part out. A link has two sample points on it (halfway and at its end); one that has come
//! closer to a capsule's axis than the capsule's radius plus the cloth's thickness (never more than the sample was from it in
//! the bind pose, so the rest pose is untouched) is moved out along the way from the axis, and the link is turned to
//! point at the result, by the shortest turn and never past [`COLLIDE_MAX`]. It is a function of the frame alone, so the keys are
//! the same every time and a loop still closes. `YO3_NO_COLLISION=1` leaves it out (for pictures that show the difference).

use crate::mdl::{Animation, AnimationItem, Frame, FrameItem, Model, Name, Top, Track};
use std::collections::{HashMap, HashSet};

type V = [f32; 3];
type M = [f32; 16];

const IDENT: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
/// Gravity in the game's units (a body is about 172 of them tall: centimetres) per second squared.
const GRAVITY: f32 = 981.0;
/// The largest angle a swinging joint is pushed off its rest, in radians, and how much of it the spring may reach.
const MAX_PUSH: f32 = 0.75;
const SUBSTEPS: usize = 6;
/// The most a link may be turned off its rest direction once collisions move it (the spring's own limit is 0.83).
pub const COLLIDE_MAX: f32 = MAX_PUSH * 1.5;
/// The cloth's thickness: how far outside a capsule's radius a link's samples are kept.
const CLOTH: f32 = 1.5;
/// The body's capsules for a 172-unit figure: (joint, joint, radius). A capsule is skipped for a donor that lacks a joint.
pub const CAPSULES: [(&[u8], &[u8], f32); 11] = [
    (b"L_leg_01", b"L_leg_02", 8.0), (b"L_leg_02", b"L_foot_01", 6.0), (b"R_leg_01", b"R_leg_02", 8.0), (b"R_leg_02", b"R_foot_01", 6.0),
    (b"L_leg_01", b"R_leg_01", 9.5), (b"under", b"upper_02", 11.5), (b"upper_02", b"neck", 12.5),
    (b"L_arm_01", b"L_arm_02", 5.5), (b"L_arm_02", b"L_hand", 4.5), (b"R_arm_01", b"R_arm_02", 5.5), (b"R_arm_02", b"R_hand", 4.5),
];

/// Which joints swing: a cape (`mant_`), skirt (`skirt_`), collar (`eri_`) or hair (`hair`) joint that is not a chain's root
/// (the root stays rigid on the body).
pub fn is_swinging(name: &[u8]) -> bool {
    !name.ends_with(b"root") && [&b"mant"[..], b"skirt", b"eri_", b"hair"].iter().any(|p| name.starts_with(p))
}

/// How a chain moves: its natural frequency in Hz, its damping ratio and how far a unit of push turns it.
fn spring(name: &[u8]) -> (f32, f32, f32) {
    if name.starts_with(b"mant") { (1.7, 0.30, 0.9) }
    else if name.starts_with(b"skirt") { (2.6, 0.40, 0.8) }
    else if name.starts_with(b"eri_") { (4.0, 0.55, 0.5) }
    else { (2.4, 0.30, 0.8) }
}

/// Which sets take the baked keys: where the keys of the master (or of the model) do not already move the joint, or all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing { Off, Fill, All }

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
fn point(p: V, m: &M) -> V { [0, 1, 2].map(|c| p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c] + m[12 + c]) }
fn vec_by(p: V, m: &M) -> V { [0, 1, 2].map(|c| p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c]) }
fn f32_at(b: &[u8], at: usize) -> f32 { f32::from_le_bytes(b[at..at + 4].try_into().unwrap()) }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn len(a: V) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: V, k: f32) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn unit(a: V) -> V { let l = len(a); if l < 1e-6 { [0.0, -1.0, 0.0] } else { [a[0] / l, a[1] / l, a[2] / l] } }

/// The row-vector rotation matrix of a stored key (the stored quaternion is the inverse of the rotation: its conjugate is applied).
pub(crate) fn key_matrix(q: [f32; 4]) -> M {
    let (w, x, y, z) = (q[0], -q[1], -q[2], -q[3]);
    [1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w), 0.,
        2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w), 0.,
        2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y), 0.,
        0., 0., 0., 1.]
}

/// The stored key (w x y z) of a rotation matrix's upper 3x3 (rows normalised first), the inverse of [`key_matrix`].
pub(crate) fn matrix_key(m: &M) -> [f32; 4] {
    // The column-vector matrix is the row one transposed.
    let r = |i: usize, j: usize| m[j * 4 + i];
    let (r00, r11, r22) = (r(0, 0), r(1, 1), r(2, 2));
    let tr = r00 + r11 + r22;
    let (w, x, y, z);
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        w = 0.25 * s; x = (r(2, 1) - r(1, 2)) / s; y = (r(0, 2) - r(2, 0)) / s; z = (r(1, 0) - r(0, 1)) / s;
    } else if r00 > r11 && r00 > r22 {
        let s = (1.0 + r00 - r11 - r22).sqrt() * 2.0;
        w = (r(2, 1) - r(1, 2)) / s; x = 0.25 * s; y = (r(0, 1) + r(1, 0)) / s; z = (r(0, 2) + r(2, 0)) / s;
    } else if r11 > r22 {
        let s = (1.0 + r11 - r00 - r22).sqrt() * 2.0;
        w = (r(0, 2) - r(2, 0)) / s; x = (r(0, 1) + r(1, 0)) / s; y = 0.25 * s; z = (r(1, 2) + r(2, 1)) / s;
    } else {
        let s = (1.0 + r22 - r00 - r11).sqrt() * 2.0;
        w = (r(1, 0) - r(0, 1)) / s; x = (r(0, 2) + r(2, 0)) / s; y = (r(1, 2) + r(2, 1)) / s; z = 0.25 * s;
    }
    let n = (w * w + x * x + y * y + z * z).sqrt();
    [w / n, -x / n, -y / n, -z / n]
}

/// The rotation of a matrix with its rows normalised (a body's world matrix may carry a scale).
fn rotation_of(m: &M) -> M {
    let mut o = IDENT;
    for r in 0..3 {
        let l = len([m[r * 4], m[r * 4 + 1], m[r * 4 + 2]]).max(1e-6);
        for c in 0..3 { o[r * 4 + c] = m[r * 4 + c] / l }
    }
    o
}

fn transpose3(m: &M) -> M {
    let mut o = IDENT;
    for r in 0..3 { for c in 0..3 { o[r * 4 + c] = m[c * 4 + r] } }
    o
}

/// The row-vector matrix turning a vector by `|v|` radians about the axis `v` (Rodrigues).
fn turn(v: V) -> M {
    let a = len(v);
    if a < 1e-7 { return IDENT }
    let n = [v[0] / a, v[1] / a, v[2] / a];
    let (s, c) = a.sin_cos();
    let t = 1.0 - c;
    // The column-vector matrix, transposed into the row one.
    let col = [c + t * n[0] * n[0], t * n[0] * n[1] - s * n[2], t * n[0] * n[2] + s * n[1],
        t * n[0] * n[1] + s * n[2], c + t * n[1] * n[1], t * n[1] * n[2] - s * n[0],
        t * n[0] * n[2] - s * n[1], t * n[1] * n[2] + s * n[0], c + t * n[2] * n[2]];
    let mut o = IDENT;
    for r in 0..3 { for k in 0..3 { o[r * 4 + k] = col[k * 3 + r] } }
    o
}

/// A track's value at frame `f`: the keys hold (u16 frame, floats); `n` floats, a quaternion when `quat`.
pub(crate) fn sample(keys: &[Vec<u8>], f: f32, n: usize, quat: bool) -> Option<Vec<f32>> {
    let frame = |k: &Vec<u8>| u16::from_le_bytes([k[0], k[1]]) as f32;
    let value = |k: &Vec<u8>| (0..n).map(|i| f32_at(k, 2 + 4 * i)).collect::<Vec<f32>>();
    let (first, last) = (keys.first()?, keys.last()?);
    if f <= frame(first) { return Some(value(first)) }
    if f >= frame(last) { return Some(value(last)) }
    let at = keys.iter().position(|k| frame(k) > f)?;
    let (a, b) = (&keys[at - 1], &keys[at]);
    let t = (f - frame(a)) / (frame(b) - frame(a)).max(1e-6);
    let (va, mut vb) = (value(a), value(b));
    if quat && va.iter().zip(&vb).map(|(x, y)| x * y).sum::<f32>() < 0.0 { for x in vb.iter_mut() { *x = -*x } }
    let mut out: Vec<f32> = va.iter().zip(&vb).map(|(x, y)| x + (y - x) * t).collect();
    if quat { let l = out.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6); for x in out.iter_mut() { *x /= l } }
    Some(out)
}

/// A joint's local matrix at frame `f` from its tracks (scale, then rotation, then position; the rest matrix when it has none),
/// as the renderer reads a joint's first key.
fn local(tracks: &[Track], rest: &M, f: f32) -> M {
    let track = |kind: u8| tracks.iter().find(|t| t.0 == kind).map(|t| t.1.as_slice());
    let (rot, pos, scale) = (track(0), track(2), track(1));
    if rot.is_none() && pos.is_none() { return *rest }
    let mut m = match rot.and_then(|k| sample(k, f, 4, true)) { Some(q) => key_matrix([q[0], q[1], q[2], q[3]]), None => IDENT };
    if let Some(s) = scale.and_then(|k| sample(k, f, 3, false)) { for r in 0..3 { for c in 0..3 { m[r * 4 + c] *= s[r] } } }
    match pos.and_then(|k| sample(k, f, 3, false)) {
        Some(p) => m[12..15].copy_from_slice(&p),
        None => m[12..15].copy_from_slice(&rest[12..15]),
    }
    m
}

struct Node { name: Name, parent: Option<usize>, rest: M, children: Vec<usize> }

fn nodes_of(model: &Model) -> Vec<Node> {
    fn walk(f: &Frame, parent: Option<usize>, out: &mut Vec<Node>) {
        let rest = f.items.iter().find_map(|i| if let FrameItem::Matrix(m) = i { Some(floats(m)) } else { None }).unwrap_or(IDENT);
        let me = out.len();
        out.push(Node { name: f.name.clone(), parent, rest, children: vec![] });
        if let Some(p) = parent { out[p].children.push(me) }
        for i in &f.items { if let FrameItem::Child(c) = i { walk(c, Some(me), out) } }
    }
    let mut out = vec![];
    for item in &model.items { if let Top::Frame(f) = item && f.is_skeleton() { walk(f, None, &mut out) } }
    out
}

/// A joint's world matrix at frame `f` (0-based) under the set's tracks, cached by (joint, frame).
fn world(i: usize, f: usize, nodes: &[Node], tracks: &HashMap<usize, Vec<Track>>, cache: &mut HashMap<(usize, usize), M>) -> M {
    if let Some(m) = cache.get(&(i, f)) { return *m }
    let none = vec![];
    let l = local(tracks.get(&i).unwrap_or(&none), &nodes[i].rest, f as f32 + 1.0);
    let m = match nodes[i].parent { Some(p) => mul(&l, &world(p, f, nodes, tracks, cache)), None => l };
    cache.insert((i, f), m);
    m
}

/// The body's capsules in this model: (node a, node b, radius scaled to the body's height) for each of [`CAPSULES`] whose joints it has,
/// and the nodes' rest (bind) world matrices.
fn body_capsules(nodes: &[Node], index: &HashMap<&[u8], usize>) -> (Vec<(usize, usize, f32)>, Vec<M>) {
    let mut rest: Vec<M> = Vec::with_capacity(nodes.len());
    for n in nodes { rest.push(match n.parent { Some(p) => mul(&n.rest, &rest[p]), None => n.rest }) }
    // The hips' height against the standard 113.8 scales the radii (the twins' joints are lower).
    let k = index.get(b"under".as_slice()).map_or(1.0, |&u| (rest[u][13] / 113.8).clamp(0.5, 1.5));
    let caps = CAPSULES.iter().filter_map(|(a, b, r)| Some((*index.get(*a)?, *index.get(*b)?, r * k))).collect();
    (caps, rest)
}

/// The point of the segment `a`-`b` nearest to `p`.
fn closest(p: V, a: V, b: V) -> V {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 < 1e-9 { 0.0 } else { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) };
    add(a, scale(ab, t))
}

/// Whether a rotation track holds the joint still: no keys, or all of them the same.
fn is_still(tracks: &[Track]) -> bool {
    match tracks.iter().find(|t| t.0 == 0) {
        None => true,
        Some((_, keys)) => keys.iter().all(|k| (0..4).all(|i| (f32_at(k, 2 + 4 * i) - f32_at(&keys[0], 2 + 4 * i)).abs() < 1e-4)),
    }
}

/// The last frame any joint of the set is keyed at (1 for a set without keys).
pub(crate) fn last_frame(set: &Animation) -> usize {
    let mut n = 1u16;
    for item in &set.items {
        if let AnimationItem::Joint(_, tracks) = item {
            for (kind, keys) in tracks { if *kind != 9 && let Some(k) = keys.last() { n = n.max(u16::from_le_bytes([k[0], k[1]])) } }
        }
    }
    n as usize
}

/// Gives the swinging joints among `joints` their follow-through keys in every animation set, `mode` saying which sets.
/// Returns how many (set, joint) tracks it wrote.
pub fn swing(model: &mut Model, joints: &[Name], mode: Swing) -> usize {
    swing_skipping(model, joints, mode, &HashSet::new())
}

/// [`swing`], leaving the (set number, joint) pairs in `keyed` alone: a part's own keys for them ([`crate::rigs`]).
pub fn swing_skipping(model: &mut Model, joints: &[Name], mode: Swing, keyed: &HashSet<(usize, Name)>) -> usize {
    swing_with(model, joints, mode, keyed, std::env::var_os("YO3_NO_COLLISION").is_none())
}

/// [`swing_skipping`] with collisions on or off, whatever the environment says (the tests and pictures that compare them).
pub fn swing_with(model: &mut Model, joints: &[Name], mode: Swing, keyed: &HashSet<(usize, Name)>, collide: bool) -> usize {
    if mode == Swing::Off { return 0 }
    let nodes = nodes_of(model);
    let index: HashMap<&[u8], usize> = nodes.iter().enumerate().map(|(i, n)| (n.name.as_slice(), i)).collect();
    let wanted: HashSet<&[u8]> = joints.iter().map(|j| j.as_slice()).filter(|j| is_swinging(j)).collect();
    let targets: Vec<usize> = (0..nodes.len()).filter(|&i| wanted.contains(nodes[i].name.as_slice())).collect();
    if targets.is_empty() { return 0 }
    let fps = model.items.iter().find_map(|i| if let Top::Fps(f) = i { Some(*f as f32) } else { None }).unwrap_or(30.0);
    let (caps, rest_world) = body_capsules(&nodes, &index);
    let mut written = 0;
    let mut set_index = 0;
    for item in &mut model.items {
        let Top::Animation(set) = item else { continue };
        set_index += 1;
        let set_index = set_index - 1;
        let n = last_frame(set);
        if n < 3 { continue }
        let mut tracks: HashMap<usize, Vec<Track>> = HashMap::new();
        for it in &set.items {
            if let AnimationItem::Joint(name, t) = it && let Some(&i) = index.get(name.as_slice()) { tracks.insert(i, t.clone()); }
        }
        let mut cache: HashMap<(usize, usize), M> = HashMap::new();
        let mut baked: Vec<(usize, Vec<Track>)> = vec![];
        // The capsules' end points in every frame, from the body's own keys (the swinging joints are not their ancestors).
        let capw: Vec<Vec<(V, V)>> = if collide {
            let mut cc = HashMap::new();
            let at = |m: M| [m[12], m[13], m[14]];
            caps.iter().map(|&(a, b, _)| (0..n).map(|f| (at(world(a, f, &nodes, &tracks, &mut cc)), at(world(b, f, &nodes, &tracks, &mut cc)))).collect()).collect()
        } else { vec![] };
        for &j in &targets {
            let Some(p) = nodes[j].parent else { continue };
            if keyed.contains(&(set_index, nodes[j].name.clone())) { continue }
            let empty = vec![];
            let own = tracks.get(&j).unwrap_or(&empty);
            if mode == Swing::Fill && !is_still(own) { continue }
            cache.clear();
            let parent_world: Vec<M> = (0..n).map(|f| world(p, f, &nodes, &tracks, &mut cache)).collect();
            let base = local(own, &nodes[j].rest, 1.0);
            let base_rot = rotation_of(&base);
            let pivot: Vec<V> = (0..n).map(|f| point([base[12], base[13], base[14]], &parent_world[f])).collect();
            let looped = len(sub(pivot[0], pivot[n - 1])) < 0.5
                && (0..3).all(|r| (0..3).all(|c| (parent_world[0][r * 4 + c] - parent_world[n - 1][r * 4 + c]).abs() < 0.02));
            // The hanging part's direction: towards the joint's children (else the way the joint itself hangs from its parent).
            let mut d: V = [0.0; 3];
            for &c in &nodes[j].children { for (k, v) in d.iter_mut().enumerate() { *v += nodes[c].rest[12 + k] } }
            // A leaf hangs the way it hangs from its parent when that is a link of a chain too; a chain's own end, whose parent
            // is a body joint at some other place, hangs down.
            if len(d) < 1e-4 && is_swinging(&nodes[p].name) { d = [base[12], base[13], base[14]] }
            let d_sum = d;
            let d = unit(d);
            let at = |f: i64| -> usize { if looped { f.rem_euclid(n as i64 - 1) as usize } else { f.clamp(0, n as i64 - 1) as usize } };
            let dt2 = (1.0 / fps) * (1.0 / fps);
            let accel: Vec<V> = (0..n as i64).map(|f| {
                let (a, b, c) = (pivot[at(f - 1)], pivot[at(f)], pivot[at(f + 1)]);
                [0, 1, 2].map(|k| (a[k] - 2.0 * b[k] + c[k]) / dt2)
            }).collect();
            // Smoothed over three frames: the keys are sparse and linear between.
            let accel: Vec<V> = (0..n as i64).map(|f| {
                let (a, b, c) = (accel[at(f - 1)], accel[at(f)], accel[at(f + 1)]);
                [0, 1, 2].map(|k| (a[k] + 2.0 * b[k] + c[k]) / 4.0)
            }).collect();
            let (freq, zeta, gain) = spring(&nodes[j].name);
            let push = |f: usize| -> V {
                let dw = unit(vec_by(vec_by(d, &base_rot), &rotation_of(&parent_world[f])));
                let force = [-accel[f][0], -accel[f][1], -accel[f][2]];
                cross(dw, [force[0] / GRAVITY, force[1] / GRAVITY, force[2] / GRAVITY])
            };
            let target: Vec<V> = (0..n).map(|f| {
                let s = push(f);
                let mut v = [0, 1, 2].map(|k| gain * s[k]);
                let l = len(v);
                // A soft limit: strong pushes bend a cape further without ever passing the clamp.
                if l > 1e-6 { let k = MAX_PUSH * (l / MAX_PUSH).tanh() / l; for x in v.iter_mut() { *x *= k } }
                v
            }).collect();
            let w0 = 2.0 * std::f32::consts::PI * freq;
            let h = 1.0 / fps / SUBSTEPS as f32;
            let (mut x, mut v) = ([0.0f32; 3], [0.0f32; 3]);
            let passes = if looped { 4 } else { 1 };
            let mut out: Vec<V> = vec![[0.0; 3]; n];
            for pass in 0..passes {
                let _ = pass;
                let frames = if looped { n - 1 } else { n };
                for f in 0..frames {
                    out[f] = x;
                    let next = if looped { (f + 1) % frames } else { (f + 1).min(n - 1) };
                    for s in 0..SUBSTEPS {
                        let t = (s as f32 + 0.5) / SUBSTEPS as f32;
                        for k in 0..3 {
                            let goal = target[f][k] + (target[next][k] - target[f][k]) * t;
                            let acc = w0 * w0 * (goal - x[k]) - 2.0 * zeta * w0 * v[k];
                            v[k] += acc * h;
                            x[k] += v[k] * h;
                        }
                    }
                    let l = len(x);
                    if l > MAX_PUSH * 1.1 { for e in x.iter_mut() { *e *= MAX_PUSH * 1.1 / l } }
                }
            }
            if collide && !caps.is_empty() {
                // How long the hanging part is: the length of the mean of its children's offsets, so the end sample is where they sit on average (a leaf: its own offset from a link above, else 8).
                let ell = if nodes[j].children.is_empty() {
                    if is_swinging(&nodes[p].name) { len([base[12], base[13], base[14]]) } else { 8.0 }
                } else { len(d_sum) / nodes[j].children.len() as f32 };
                // Each capsule's reach for each sample: its radius and the cloth, but no further in than the bind pose has it.
                let p_rest = [rest_world[j][12], rest_world[j][13], rest_world[j][14]];
                let dw_rest = if nodes[j].children.is_empty() { unit(vec_by(vec_by(d, &rotation_of(&nodes[j].rest)), &rotation_of(&rest_world[p]))) } else {
                    let sum = nodes[j].children.iter().fold([0.0; 3], |s, &c| add(s, [rest_world[c][12], rest_world[c][13], rest_world[c][14]]));
                    unit(sub(scale(sum, 1.0 / nodes[j].children.len() as f32), p_rest))
                };
                let reach: Vec<[f32; 2]> = caps.iter().map(|&(a, b, r)| {
                    let (ra, rb) = ([rest_world[a][12], rest_world[a][13], rest_world[a][14]], [rest_world[b][12], rest_world[b][13], rest_world[b][14]]);
                    [0.5f32, 1.0].map(|s| { let pt = add(p_rest, scale(dw_rest, ell * s)); (r + CLOTH).min(len(sub(pt, closest(pt, ra, rb)))) })
                }).collect();
                for f in 0..if looped { n - 1 } else { n } {
                    let dwf = unit(vec_by(vec_by(d, &base_rot), &rotation_of(&parent_world[f])));
                    let mut dir = vec_by(dwf, &turn(out[f]));
                    let before = dir;
                    for _ in 0..3 {
                        let mut moved = false;
                        for (ci, _) in caps.iter().enumerate() {
                            let (a, b) = capw[ci][f];
                            for (si, s) in [0.5f32, 1.0].iter().enumerate() {
                                let pt = add(pivot[f], scale(dir, ell * s));
                                let q = closest(pt, a, b);
                                let v = sub(pt, q);
                                let dist = len(v);
                                if dist >= reach[ci][si] - 0.01 { continue }
                                // Out along the way from the axis (a sample on the axis itself goes out the way the link hangs from it).
                                let way = if dist > 1e-4 { scale(v, 1.0 / dist) } else { dir };
                                dir = unit(sub(add(q, scale(way, reach[ci][si])), pivot[f]));
                                moved = true;
                            }
                        }
                        if !moved { break }
                    }
                    if dir != before {
                        let axis = cross(dwf, dir);
                        let (sin, cos) = (len(axis), dot(dwf, dir));
                        let angle = sin.atan2(cos).min(COLLIDE_MAX);
                        out[f] = if sin < 1e-6 { [0.0; 3] } else { scale(axis, angle / sin) };
                    }
                }
            }
            if looped { out[n - 1] = out[0] }
            // The rotation each frame: the joint's own, then the push turned about the world axis, in the parent's frame.
            let rot_keys: Vec<Vec<u8>> = (0..n).map(|f| {
                let pw = rotation_of(&parent_world[f]);
                let m = mul(&mul(&pw, &turn(out[f])), &transpose3(&pw));
                let q = matrix_key(&mul(&base_rot, &m));
                let mut key = ((f + 1) as u16).to_le_bytes().to_vec();
                for c in q { key.extend(c.to_le_bytes()) }
                key
            }).collect();
            let mut t: Vec<Track> = own.iter().filter(|t| t.0 != 0).cloned().collect();
            t.insert(0, (0, rot_keys));
            tracks.insert(j, t.clone());
            baked.push((j, t));
        }
        for (j, t) in baked {
            written += 1;
            let name = nodes[j].name.clone();
            match set.items.iter_mut().find(|i| matches!(i, AnimationItem::Joint(n, _) if *n == name)) {
                Some(AnimationItem::Joint(_, old)) => *old = t,
                _ => set.items.push(AnimationItem::Joint(name, t)),
            }
        }
    }
    written
}

/// What [`collision_report`] counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Collisions {
    /// The samples looked at: two a link a frame (halfway to its first child, and the child).
    pub samples: usize,
    /// How many are further into a capsule than a quarter unit past the reach they have in the bind pose.
    pub inside: usize,
    /// The deepest of them, in units.
    pub deepest: f32,
    /// Where the deepest is: (animation set number, frame, counted from 1).
    pub worst: (usize, usize),
}

/// How far the swinging joints among `joints` pass into the body's capsules in the model's own keys (the baked ones included): forward
/// kinematics of every set, each link's samples against [`CAPSULES`] with the same reach the bake keeps them to. A link with no child
/// joint is not looked at.
pub fn collision_report(model: &Model, joints: &[Name]) -> Collisions {
    let nodes = nodes_of(model);
    let index: HashMap<&[u8], usize> = nodes.iter().enumerate().map(|(i, n)| (n.name.as_slice(), i)).collect();
    let wanted: HashSet<&[u8]> = joints.iter().map(|j| j.as_slice()).filter(|j| is_swinging(j)).collect();
    let (caps, rest_world) = body_capsules(&nodes, &index);
    let at = |m: &M| [m[12], m[13], m[14]];
    let mean_child = |kids: &[usize], pos: &mut dyn FnMut(usize) -> V| -> V {
        let sum = kids.iter().fold([0.0; 3], |s, &c| add(s, pos(c)));
        scale(sum, 1.0 / kids.len() as f32)
    };
    let links: Vec<(usize, Vec<[f32; 2]>)> = (0..nodes.len()).filter(|&i| wanted.contains(nodes[i].name.as_slice()) && !nodes[i].children.is_empty()).map(|j| {
        let (p0, p1) = (at(&rest_world[j]), mean_child(&nodes[j].children, &mut |c| at(&rest_world[c])));
        let reach = caps.iter().map(|&(a, b, r)| [0.5f32, 1.0].map(|s| {
            let pt = add(p0, scale(sub(p1, p0), s));
            (r + CLOTH).min(len(sub(pt, closest(pt, at(&rest_world[a]), at(&rest_world[b])))))
        })).collect();
        (j, reach)
    }).collect();
    let mut out = Collisions::default();
    let mut set_number = 0;
    for item in &model.items {
        let Top::Animation(set) = item else { continue };
        set_number += 1;
        let n = last_frame(set);
        let mut tracks: HashMap<usize, Vec<Track>> = HashMap::new();
        for it in &set.items {
            if let AnimationItem::Joint(name, t) = it && let Some(&i) = index.get(name.as_slice()) { tracks.insert(i, t.clone()); }
        }
        let mut cache = HashMap::new();
        for f in 0..n {
            for (j, reach) in &links {
                let p1 = mean_child(&nodes[*j].children, &mut |c| at(&world(c, f, &nodes, &tracks, &mut cache)));
                let p0 = at(&world(*j, f, &nodes, &tracks, &mut cache));
                for (ci, &(a, b, _)) in caps.iter().enumerate() {
                    let (wa, wb) = (at(&world(a, f, &nodes, &tracks, &mut cache)), at(&world(b, f, &nodes, &tracks, &mut cache)));
                    for (si, s) in [0.5f32, 1.0].iter().enumerate() {
                        let pt = add(p0, scale(sub(p1, p0), *s));
                        let depth = reach[ci][si] - len(sub(pt, closest(pt, wa, wb)));
                        out.samples += 1;
                        if depth > 0.25 { out.inside += 1; if depth > out.deepest { out.deepest = depth; out.worst = (set_number - 1, f + 1) } }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rotation_matrix_and_its_key_are_each_others_inverse() {
        for v in [[0.3, -0.2, 0.5], [1.4, 0.1, -0.9], [0.0, 0.0, 0.0], [-2.0, 0.5, 0.2], [3.0, 0.1, 0.0]] {
            let m = turn(v);
            let back = key_matrix(matrix_key(&m));
            for i in 0..16 { assert!((m[i] - back[i]).abs() < 1e-4, "{v:?} {i}: {m:?} {back:?}") }
        }
    }

    #[test]
    fn a_turn_moves_a_vector_the_right_hand_way_about_its_axis() {
        // Row vector: x turned a quarter about +z goes to +y.
        let p = vec_by([1.0, 0.0, 0.0], &turn([0.0, 0.0, std::f32::consts::FRAC_PI_2]));
        assert!((p[0]).abs() < 1e-5 && (p[1] - 1.0).abs() < 1e-5, "{p:?}");
    }

    #[test]
    fn swinging_joints_are_a_chains_links_not_its_root() {
        assert!(is_swinging(b"mantL_02") && is_swinging(b"skirt_L1_01") && is_swinging(b"eri_L") && is_swinging(b"hair03"));
        assert!(!is_swinging(b"mant_root") && !is_swinging(b"hair_root") && !is_swinging(b"upper_02"));
    }
}
