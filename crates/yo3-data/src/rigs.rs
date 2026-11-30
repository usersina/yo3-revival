//! The animations a part brings of its own: a designer's actions keyed in Blender, each a layer on the motion under it.
//!
//! `tools/models/gltf-to-mdl.py` writes a part's Blender actions as animations of the part's file, named for the game's
//! set they are for: the set's name (`summon_00c`), its number among the donor's 53 (`3`), a prefix with `*` (`summon_*`) or
//! `all`, and holding rotation (and position) keys, one a frame at the game's 30 a second. [`layer`] writes them into the
//! figure's sets on the player's machine, each **on top of** the keys the joint has there: the donor's own keys for an arm, the
//! head or the hips, the avatar master's and the baked follow-through ([`crate::bake`]) for the cape, skirt, collar and hair
//! joints, the rest pose for a part's new bones (wings, a tail). A set takes `all` (run as a loop over its length) and then the
//! action named for it, one on top of the other. That is Blender's Combine blending of the actions over the game's motion, which
//! the game view plays, so what Blender shows is what the game shows; and a part file carries only the designer's change, never
//! the game's motion.

use crate::mdl::{AnimationItem, Frame, FrameItem, Model, Name, Top, Track};
use std::collections::{HashMap, HashSet};

/// The name of the action that is a loop for every set.
pub const ALL: &str = "all";

/// A track kind of our own part files only: a change of position, in the world's axes at bind, that a layer adds to a game
/// joint's position (`tools/models/gltf-to-mdl.py` writes it beside the position track of every joint an action moves). The game
/// doesn't know it, so it never goes into a figure.
pub const POSITION_CHANGE: u8 = 3;

/// One action of a part: its name as the designer gave it (`all`, `summon_00c`, `3`) and its joints' tracks.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub name: String,
    pub joints: Vec<(Name, Vec<Track>)>,
}

/// The actions of a part's model file (its animations).
pub fn actions_of(part: &Model) -> Vec<Action> {
    part.items.iter().filter_map(|i| match i {
        Top::Animation(a) => Some(Action {
            name: String::from_utf8_lossy(&a.name).to_string(),
            joints: a.items.iter().filter_map(|j| if let AnimationItem::Joint(n, t) = j { Some((n.clone(), t.clone())) } else { None }).collect(),
        }),
        _ => None,
    }).collect()
}

/// A set's name without its last letter (`summon_00c` -> `summon_00`, `turncall_00_b` -> `turncall_00_`): the 25 donors name the
/// same 53 sets in the same order but end some of the names with another letter (`posture_00a`, `posture_00b`), and the stems
/// are the same and distinct for all of them.
pub fn stem(name: &[u8]) -> &[u8] {
    match name {
        [rest @ .., prev, last] if last.is_ascii_alphabetic() && (prev.is_ascii_digit() || *prev == b'_') => &name[..rest.len() + 1],
        _ => name,
    }
}

/// Whether an action named `name` is for the set called `set` that stands at `index` among the donor's: its name, the name
/// without the last letter, its number, or a prefix of the set's stem ending in `*` (`summon_*` is every summon set, `summon_0*` the
/// first three).
pub fn is_for(name: &str, set: &[u8], index: usize) -> bool {
    if let Some(prefix) = name.strip_suffix('*') {
        let stem = stem(set);
        return !prefix.is_empty() && stem.len() >= prefix.len() && stem[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes());
    }
    stem(name.as_bytes()).eq_ignore_ascii_case(stem(set)) || name.parse::<usize>().ok() == Some(index)
}

fn frame_of(key: &[u8]) -> u16 { u16::from_le_bytes([key[0], key[1]]) }

/// The keys of a track as a loop over frames 1 to `last`: each frame takes the value of the action's own frame
/// `first + (frame - 1) % period`, `period` being the span of the action's keys (a seamless loop ends on its first pose, so
/// its last frame is the first of the next round). A track with one key (or no span) holds.
fn looped(track: &Track, last: u16) -> Track {
    let (kind, keys) = track;
    let (Some(first), Some(end)) = (keys.first(), keys.last()) else { return track.clone() };
    let (f0, f1) = (frame_of(first), frame_of(end));
    if f1 <= f0 { return (*kind, vec![first.clone()]) }
    let n = if *kind == 0 { 4 } else { 3 };
    let period = (f1 - f0) as u32;
    let out = (1..=last as u32).filter_map(|f| {
        let at = f0 as u32 + (f - 1) % period;
        let v = crate::bake::sample(keys, at as f32, n, *kind == 0)?;
        let mut key = (f as u16).to_le_bytes().to_vec();
        for x in v { key.extend(x.to_le_bytes()) }
        Some(key)
    }).collect();
    (*kind, out)
}

type M = [f32; 16];
const IDENT: M = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

fn key(frame: u16, v: &[f32]) -> Vec<u8> {
    let mut k = frame.to_le_bytes().to_vec();
    for x in v { k.extend(x.to_le_bytes()) }
    k
}

/// Writes the actions' changes into the model's sets for the joints `layered` accepts (the donor's own, not swinging), on top of
/// the set's keys, and returns the (set number, joint) pairs it changed. In a set, a joint's change is `all`'s (as a loop over the
/// set) and then the set's own action's, one on top of the other as Blender stacks Combine layers (turns multiplied, position
/// changes added). `inverse` holds every skeleton joint's inverse bind matrix as the figure is skinned
/// ([`crate::render::complete_inverse_binds`]).
///
/// A layer key is a turn in the world's axes at bind about the joint (what Blender's pose rotation of the bone is, read against
/// its rest: `gltf-to-mdl.py`) and a position change in the world's axes ([`POSITION_CHANGE`]). In Blender the layered bone is
/// skinned by `S' = S'(parent) S(parent)^-1 T(change) S d` (column vectors, `S` a skinning matrix, `d` the turn), so the game's
/// local matrix `L = G(parent)^-1 G` becomes `T(B(parent) change) L B d B^-1`, `B` the joint's inverse bind: the turn
/// expressed in the joint's own axes at bind after its keys, the position change in its parent's axes at bind added to its
/// position. Every frame of the set gets a key.
pub fn layer(model: &mut Model, actions: &[Action], layered: &dyn Fn(&[u8]) -> bool, inverse: &std::collections::HashMap<Name, M>) -> HashSet<(usize, Name)> {
    let mut keyed = HashSet::new();
    let changes = |a: &Action| a.joints.iter().filter(|(j, _)| layered(j)).count() > 0;
    if !actions.iter().any(changes) { return keyed }
    // each skeleton joint's rest matrix and parent
    let mut frames: HashMap<Name, (M, Option<Name>)> = HashMap::new();
    fn walk(f: &Frame, parent: Option<&Name>, out: &mut HashMap<Name, (M, Option<Name>)>) {
        let rest = f.items.iter().find_map(|i| if let FrameItem::Matrix(m) = i { Some(*m) } else { None })
            .map_or(IDENT, |m| std::array::from_fn(|i| f32::from_le_bytes(m[i * 4..i * 4 + 4].try_into().unwrap())));
        out.insert(f.name.clone(), (rest, parent.cloned()));
        for i in &f.items { if let FrameItem::Child(c) = i { walk(c, Some(&f.name), out) } }
    }
    for item in &model.items { if let Top::Frame(f) = item && f.is_skeleton() { walk(f, None, &mut frames) } }
    let mut index = 0;
    for item in &mut model.items {
        let Top::Animation(set) = item else { continue };
        let last = crate::bake::last_frame(set).max(1) as u16;
        // the layers of each joint, `all`'s first; the last action of a name wins (every part of a character carries the file's actions)
        let mut stacks: Vec<(Name, Vec<Vec<Track>>)> = vec![];
        for named in [false, true] {
            let mut chosen: Vec<(Name, Vec<Track>)> = vec![];
            for a in actions.iter().filter(|a| a.name.eq_ignore_ascii_case(ALL) != named && (!named || is_for(&a.name, &set.name, index))) {
                for (joint, tracks) in a.joints.iter().filter(|(j, _)| layered(j) && frames.contains_key(j)) {
                    let tracks: Vec<Track> = if named { tracks.clone() } else { tracks.iter().map(|t| looped(t, last)).collect() };
                    match chosen.iter_mut().find(|(j, _)| j == joint) { Some(c) => c.1 = tracks, None => chosen.push((joint.clone(), tracks)) }
                }
            }
            for (joint, tracks) in chosen {
                match stacks.iter_mut().find(|(j, _)| *j == joint) { Some(s) => s.1.push(tracks), None => stacks.push((joint, vec![tracks])) }
            }
        }
        for (joint, stack) in stacks {
            let (rest, parent) = &frames[&joint];
            let b = inverse.get(&joint).copied().unwrap_or(IDENT);
            let (b_inv, bp) = (crate::render::invert(&b), parent.as_ref().and_then(|p| inverse.get(p)).copied().unwrap_or(IDENT));
            let game: Vec<Track> = set.items.iter().find_map(|i| match i { AnimationItem::Joint(n, t) if *n == joint => Some(t.clone()), _ => None }).unwrap_or_default();
            let (mut rot, mut pos) = (vec![], vec![]);
            for f in 0..=last {
                let at = f as f32;
                let l = crate::render::local_at(&game, rest, at);
                let (mut d, mut dv) = (IDENT, [0.0f32; 3]);
                for tracks in &stack {
                    for (kind, keys) in tracks {
                        if *kind == 0 && let Some(q) = crate::bake::sample(keys, at, 4, true) {
                            d = crate::render::mul(&crate::bake::key_matrix([q[0], q[1], q[2], q[3]]), &d);      // row vectors: the upper layer first
                        } else if *kind == POSITION_CHANGE && let Some(v) = crate::bake::sample(keys, at, 3, false) {
                            for c in 0..3 { dv[c] += v[c] }
                        }
                    }
                }
                let mut q = crate::render::mul(&crate::render::mul(&b_inv, &d), &b);
                q[12] = 0.0; q[13] = 0.0; q[14] = 0.0;
                let mut m = crate::render::mul(&q, &l);
                for r in 0..3 {
                    let n = (0..3).map(|c| m[r * 4 + c] * m[r * 4 + c]).sum::<f32>().sqrt().max(1e-9);
                    for c in 0..3 { m[r * 4 + c] /= n }
                }
                rot.push(key(f, &crate::bake::matrix_key(&m)));
                let p: [f32; 3] = std::array::from_fn(|c| l[12 + c] + (0..3).map(|k| dv[k] * bp[k * 4 + c]).sum::<f32>());
                pos.push(key(f, &p));
            }
            let mut tracks: Vec<Track> = game.into_iter().filter(|t| t.0 != 0 && t.0 != 2).collect();
            tracks.insert(0, (2, pos));
            tracks.insert(0, (0, rot));
            match set.items.iter_mut().find(|i| matches!(i, AnimationItem::Joint(n, _) if *n == joint)) {
                Some(AnimationItem::Joint(_, old)) => *old = tracks,
                _ => set.items.push(AnimationItem::Joint(joint.clone(), tracks)),
            }
            keyed.insert((index, joint));
        }
        index += 1;
    }
    keyed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mdl::Animation;

    fn rot_key(frame: u16, q: [f32; 4]) -> Vec<u8> {
        let mut k = frame.to_le_bytes().to_vec();
        for c in q { k.extend(c.to_le_bytes()) }
        k
    }

    fn model_with_sets(names: &[&str], last: u16) -> Model {
        let still = rot_key(last, [1.0, 0.0, 0.0, 0.0]);
        Model { items: names.iter().map(|n| Top::Animation(Animation {
            name: n.as_bytes().to_vec(),
            items: vec![AnimationItem::Joint(b"upper_02".to_vec(), vec![(0, vec![rot_key(1, [1.0, 0.0, 0.0, 0.0]), still.clone()])])],
        })).collect() }
    }

    fn keys_of<'a>(m: &'a Model, set: usize, joint: &[u8]) -> Option<&'a Vec<Track>> {
        let Top::Animation(a) = m.items.iter().filter(|i| matches!(i, Top::Animation(_))).nth(set)? else { return None };
        a.items.iter().find_map(|i| match i { AnimationItem::Joint(n, t) if n == joint => Some(t), _ => None })
    }

    #[test]
    fn an_action_is_for_a_set_by_its_name_or_its_number() {
        assert!(is_for("summon_00c", b"summon_00c", 3) && is_for("Summon_00C", b"summon_00c", 3));
        assert!(is_for("3", b"summon_00c", 3) && !is_for("4", b"summon_00c", 3) && !is_for("summon_01c", b"summon_00c", 3));
        // the donors end some names with another letter: the stem matches them all, and `all` is nobody's
        assert!(is_for("posture_00a", b"posture_00b", 46) && is_for("posture_00", b"posture_00b", 46) && is_for("turncall_00_b", b"turncall_00_a", 49));
        assert!(!is_for("all", b"all_x", 1) && !is_for("summon_00c", b"summon_10c", 6));
        // a trailing * is a prefix of the stem
        assert!(is_for("summon_*", b"summon_21c", 10) && is_for("summon_0*", b"summon_02c", 5) && !is_for("summon_0*", b"summon_10c", 6) && !is_for("*", b"draw_00c", 0));
        assert!(is_for("turncall_*", b"turncall_loop_00_b", 50));
    }

    #[test]
    fn a_new_bone_takes_the_loop_on_every_set_and_the_named_action_on_top_in_its_own_and_one_chosen_by_number() {
        // a wing hanging from `upper_02` in the parts' skeleton, no keys of its own in the sets: its rest under its parent
        let wing = b"wing_L_01".to_vec();
        let mut m = model_with_sets(&["draw_00c", "summon_00c", "posture_00a"], 9);
        let skeleton = frame("root", IDENT, vec![frame("under", IDENT, vec![frame("upper_02", IDENT, vec![frame("wing_L_01", { let mut r = IDENT; r[12] = 5.0; r }, vec![])])])]);
        m.items.insert(0, Top::Frame(skeleton));
        let inverse = crate::render::complete_inverse_binds(&m, &HashMap::new());
        let about_z = |a: f32| crate::bake::matrix_key(&turn_about([0.0, 0.0, 1.0], a, [0.0; 3], [0.0; 3]));
        // an `all` of a 4-frame loop (keys 1-5, the last the first pose) and a `summon_00c` holding one turn
        let all = Action { name: "all".into(), joints: vec![(wing.clone(), vec![(0, (1..=5u16).map(|f| key(f, &about_z(if f == 5 { 0.0 } else { (f - 1) as f32 * 0.1 }))).collect())])] };
        let summon = Action { name: "summon_00c".into(), joints: vec![(wing.clone(), vec![(0, vec![key(1, &about_z(0.5))])])] };
        let keyed = layer(&mut m, &[all, summon], &|j| j == b"wing_L_01", &inverse);
        assert_eq!(keyed.len(), 3);
        let turn = |set: usize, f: usize| {
            let k = &keys_of(&m, set, &wing).unwrap().iter().find(|t| t.0 == 0).unwrap().1[f];
            let q: Vec<f32> = (0..4).map(|i| f32::from_le_bytes(k[2 + 4 * i..6 + 4 * i].try_into().unwrap())).collect();
            2.0 * q[3].atan2(q[0]).abs()
        };
        assert_eq!(keys_of(&m, 0, &wing).unwrap()[0].1.len(), 10, "one key a frame, 0 to the set's last");
        // the loop: frame 1 is its first pose, period 4 (frames 1 and 5 alike, 2 and 6, 4 and 8)
        for (a, b) in [(1, 5), (2, 6), (4, 8)] { assert!((turn(0, a) - turn(0, b)).abs() < 1e-4) }
        assert!((turn(0, 3) - 0.2).abs() < 1e-4 && (turn(2, 3) - 0.2).abs() < 1e-4);
        // in the summon the named turn goes on top of the loop
        assert!((turn(1, 3) - 0.7).abs() < 1e-4 && (turn(1, 5) - 0.5).abs() < 1e-4);
        // the joint the donor moves is not touched
        assert_eq!(keys_of(&m, 0, b"upper_02").unwrap()[0].1.len(), 2);
        // an action named by number is that set's
        let tail = Action { name: "2".into(), joints: vec![(wing.clone(), vec![(0, vec![key(1, &about_z(0.3))])])] };
        let mut m = model_with_sets(&["a", "b", "c"], 9);
        m.items.insert(0, Top::Frame(frame("root", IDENT, vec![frame("under", IDENT, vec![frame("wing_L_01", IDENT, vec![])])])));
        let keyed = layer(&mut m, &[tail], &|j| j == b"wing_L_01", &inverse);
        assert_eq!(keyed.into_iter().collect::<Vec<_>>(), vec![(2, wing.clone())]);
        assert!(keys_of(&m, 1, &wing).is_none());
    }

    // --- layers on the game's joints

    fn bytes(m: &M) -> [u8; 64] {
        let mut b = [0u8; 64];
        for (i, x) in m.iter().enumerate() { b[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes()) }
        b
    }
    fn frame(name: &str, m: M, children: Vec<Frame>) -> Frame {
        let mut items = vec![FrameItem::Matrix(bytes(&m))];
        items.extend(children.into_iter().map(FrameItem::Child));
        Frame { name: name.as_bytes().to_vec(), items }
    }
    /// The row-vector matrix turning by `a` radians about the axis `n` (unit) through `p`, then moving by `t`.
    fn turn_about(n: [f32; 3], a: f32, p: [f32; 3], t: [f32; 3]) -> M {
        let (s, c) = a.sin_cos();
        let k = 1.0 - c;
        let col = [[c + k * n[0] * n[0], k * n[0] * n[1] - s * n[2], k * n[0] * n[2] + s * n[1]],
            [k * n[0] * n[1] + s * n[2], c + k * n[1] * n[1], k * n[1] * n[2] - s * n[0]],
            [k * n[0] * n[2] - s * n[1], k * n[1] * n[2] + s * n[0], c + k * n[2] * n[2]]];
        let mut m = IDENT;
        for r in 0..3 { for q in 0..3 { m[r * 4 + q] = col[q][r] } }
        // x -> (x - p) R + p + t
        for q in 0..3 { m[12 + q] = p[q] + t[q] - (0..3).map(|r| p[r] * m[r * 4 + q]).sum::<f32>() }
        m
    }
    fn close(a: &M, b: &M) -> f32 { a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max) }

    /// A skeleton `root` > `under` > `R_arm` > `R_hand`, the arm bound turned a quarter about x (as the GX bodies bind joints
    /// turned), and a set of 11 frames moving the hips and the arm.
    fn posed() -> Model {
        let arm_rest = turn_about([1.0, 0.0, 0.0], std::f32::consts::FRAC_PI_2, [0.0; 3], [20.0, 30.0, 0.0]);
        let hand_rest = { let mut m = IDENT; m[12] = 25.0; m };
        let under_rest = { let mut m = IDENT; m[13] = 100.0; m };
        let skeleton = frame("root", IDENT, vec![frame("under", under_rest, vec![frame("R_arm", arm_rest, vec![frame("R_hand", hand_rest, vec![])])])]);
        let mut items = vec![];
        let mut joint = |name: &str, at: &dyn Fn(u16) -> M| {
            let (mut r, mut p) = (vec![], vec![]);
            for f in 0..=10u16 { let m = at(f); r.push(key(f, &crate::bake::matrix_key(&m))); p.push(key(f, &m[12..15])) }
            items.push(AnimationItem::Joint(name.as_bytes().to_vec(), vec![(0, r), (2, p)]));
        };
        joint("under", &|f| turn_about([0.0, 1.0, 0.0], f as f32 * 0.05, [0.0; 3], [f as f32, 100.0, 0.0]));
        joint("R_arm", &|f| crate::render::mul(&turn_about([0.0, 0.0, 1.0], f as f32 * 0.08, [0.0; 3], [0.0; 3]), &arm_rest));
        Model { items: vec![Top::Frame(skeleton), Top::Animation(crate::mdl::Animation { name: b"summon_00c".to_vec(), items })] }
    }

    #[test]
    fn a_layer_on_a_game_joint_moves_it_as_blender_combines_it_over_the_game_keys() {
        let mut m = posed();
        let inverse = crate::render::complete_inverse_binds(&m, &HashMap::new());
        let before: Vec<_> = (0..=10).map(|f| crate::render::skin_matrices_with(&m, Some(0), Some(f as f32), &inverse)).collect();
        let bind = |j: &str| crate::render::bind_position(&inverse[j.as_bytes()]);
        // the layers: an `all` turn of the arm about the world's y through its bind place, the summon's own turn about z on top
        // of it, and the hips moved forward 4
        let (ya, za) = (|f: u16| f as f32 * 0.03, |f: u16| 0.4 - f as f32 * 0.02);
        let rot = |axis: [f32; 3], a: &dyn Fn(u16) -> f32, frames: std::ops::RangeInclusive<u16>| (0, frames.map(|f| key(f, &crate::bake::matrix_key(&turn_about(axis, a(f), [0.0; 3], [0.0; 3])))).collect::<Vec<_>>());
        // a loop's first key plays at the set's frame 1 (and holds before it)
        let all = Action { name: "all".into(), joints: vec![(b"R_arm".to_vec(), vec![rot([0.0, 1.0, 0.0], &ya, 1..=11)])] };
        let summon = Action { name: "summon_00c".into(), joints: vec![
            (b"R_arm".to_vec(), vec![rot([0.0, 0.0, 1.0], &za, 0..=10)]),
            (b"under".to_vec(), vec![(POSITION_CHANGE, (0..=10).map(|f| key(f, &[0.0, 0.0, 4.0])).collect())]),
        ] };
        let keyed = layer(&mut m, &[summon, all], &|j| j != b"R_hand", &inverse);
        assert_eq!(keyed.len(), 2);
        for f in 0..=10u16 {
            let after = crate::render::skin_matrices_with(&m, Some(0), Some(f as f32), &inverse);
            let s = &before[f as usize];
            let g = |j: &str| s[j.as_bytes()];
            // Blender: S'(under) = T(change) S(under); S'(arm) = S'(under) S(under)^-1 S(arm) d (column vectors), d = all then summon
            let under = crate::render::mul(&g("under"), &turn_about([1.0, 0.0, 0.0], 0.0, [0.0; 3], [0.0, 0.0, 4.0]));
            assert!(close(&after[&b"under".to_vec()], &under) < 1e-3, "frame {f}: the hips moved by the change");
            let p = bind("R_arm");
            let d = crate::render::mul(&turn_about([0.0, 0.0, 1.0], za(f), p, [0.0; 3]), &turn_about([0.0, 1.0, 0.0], ya(f.max(1)), p, [0.0; 3]));
            let arm = crate::render::mul(&crate::render::mul(&crate::render::mul(&d, &g("R_arm")), &crate::render::invert(&g("under"))), &under);
            assert!(close(&after[&b"R_arm".to_vec()], &arm) < 1e-3, "frame {f}: the arm turned about its bind place on top of the game's keys");
            // the hand follows the arm
            let hand = crate::render::mul(&crate::render::mul(&g("R_hand"), &crate::render::invert(&g("R_arm"))), &after[&b"R_arm".to_vec()]);
            assert!(close(&after[&b"R_hand".to_vec()], &hand) < 1e-3, "frame {f}: the hand follows");
        }
    }

    #[test]
    fn a_layer_of_no_change_keeps_the_game_motion_and_the_figure_never_gets_a_position_change_track() {
        let mut m = posed();
        let inverse = crate::render::complete_inverse_binds(&m, &HashMap::new());
        let before: Vec<_> = (0..=10).map(|f| crate::render::skin_matrices_with(&m, Some(0), Some(f as f32), &inverse)).collect();
        let still = Action { name: "summon_00c".into(), joints: vec![(b"R_arm".to_vec(), vec![(0, vec![key(1, &[1.0, 0.0, 0.0, 0.0])]), (POSITION_CHANGE, vec![key(1, &[0.0; 3])])])] };
        layer(&mut m, std::slice::from_ref(&still), &|_| true, &inverse);
        for (f, before) in before.iter().enumerate() {
            let after = crate::render::skin_matrices_with(&m, Some(0), Some(f as f32), &inverse);
            for (j, s) in before { assert!(close(&after[j], s) < 1e-4, "frame {f}: {} unchanged", String::from_utf8_lossy(j)) }
        }
        // the figure gets the game's own kinds of keys only: the position change is folded into the position
        let moved = Action { name: "summon_00c".into(), joints: vec![(b"R_hand".to_vec(), vec![(POSITION_CHANGE, vec![key(1, &[1.0; 3])])])] };
        layer(&mut m, &[moved], &|_| true, &inverse);
        assert!(keys_of(&m, 0, b"R_hand").unwrap().iter().all(|t| t.0 == 0 || t.0 == 2));
        assert!(Model::parse(&m.encode()).is_ok());
    }
}
