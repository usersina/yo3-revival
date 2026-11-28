//! The animations a part brings of its own: a designer's new bones (wings, a tail, a disk's moving piece) keyed in Blender.
//!
//! `tools/models/gltf-to-mdl.py` writes a part's Blender actions as animations of the part's file, named for the game's
//! set they are for: the set's name (`summon_00c`), its number among the donor's 53 (`3`) or `all`, and holding rotation
//! (and position) keys, one a frame at the game's 30 a second, for the part's new joints and for the cape, skirt, collar
//! and hair joints of the rig. [`apply`] writes them into the figure's sets: a set takes the keys of an action named for it,
//! else those of `all`, run as a loop over the set's length; a joint an action does not key keeps the avatar master's keys or
//! the baked follow-through ([`crate::bake`]). The donor's own joints are never touched: its keys move them.

use crate::mdl::{AnimationItem, Model, Name, Top, Track};
use std::collections::{HashMap, HashSet};

/// The name of the action that is a loop for every set.
pub const ALL: &str = "all";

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

/// Writes the actions into the model's animation sets, for the joints `allowed` accepts (the figure's added joints and the
/// swinging joints that exist), and returns the (set number, joint) pairs it keyed, so the baked follow-through leaves them.
pub fn apply(model: &mut Model, actions: &[Action], allowed: &dyn Fn(&[u8]) -> bool) -> HashSet<(usize, Name)> {
    let mut keyed = HashSet::new();
    if actions.is_empty() { return keyed }
    let mut index = 0;
    for item in &mut model.items {
        let Top::Animation(set) = item else { continue };
        let last = crate::bake::last_frame(set).max(1) as u16;
        let mut chosen: HashMap<Name, Vec<Track>> = HashMap::new();
        let mut order: Vec<Name> = vec![];
        let mut put = |joint: &Name, tracks: Vec<Track>, chosen: &mut HashMap<Name, Vec<Track>>| {
            if chosen.insert(joint.clone(), tracks).is_none() { order.push(joint.clone()) }
        };
        for a in actions.iter().filter(|a| a.name.eq_ignore_ascii_case(ALL)) {
            for (joint, tracks) in &a.joints {
                if allowed(joint) { put(joint, tracks.iter().map(|t| looped(t, last)).collect(), &mut chosen) }
            }
        }
        for a in actions.iter().filter(|a| !a.name.eq_ignore_ascii_case(ALL) && is_for(&a.name, &set.name, index)) {
            for (joint, tracks) in &a.joints {
                if allowed(joint) { put(joint, tracks.clone(), &mut chosen) }
            }
        }
        for joint in order {
            let tracks = chosen.remove(&joint).unwrap();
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
    fn all_is_a_loop_over_every_set_and_a_named_action_replaces_it_in_its_own() {
        let wing = b"wing_L_01".to_vec();
        // an `all` of a 5-frame loop (frames 1-5, the last the first pose) and a `summon_00c` that holds one pose
        let all = Action { name: "all".into(), joints: vec![(wing.clone(), vec![(0, (1..=5).map(|f| rot_key(f, [1.0 - (f.min(5 - f + 1) as f32 - 1.0) * 0.1, 0.0, 0.0, 0.0])).collect())])] };
        let summon = Action { name: "summon_00c".into(), joints: vec![(wing.clone(), vec![(0, vec![rot_key(1, [0.5, 0.0, 0.0, 0.5])])])] };
        let mut m = model_with_sets(&["draw_00c", "summon_00c", "posture_00a"], 9);
        let allowed = |j: &[u8]| j == b"wing_L_01";
        let keyed = apply(&mut m, &[all.clone(), summon.clone()], &allowed);
        assert_eq!(keyed.len(), 3);
        let looped = keys_of(&m, 0, &wing).unwrap();
        assert_eq!(looped[0].1.len(), 9, "one key a frame over the set's length");
        // period 4: frame 5 is frame 1's pose, frame 9 too
        let v = |k: &Vec<u8>| f32::from_le_bytes(k[2..6].try_into().unwrap());
        assert!((v(&looped[0].1[0]) - v(&looped[0].1[4])).abs() < 1e-5 && (v(&looped[0].1[0]) - v(&looped[0].1[8])).abs() < 1e-5);
        assert_eq!(keys_of(&m, 1, &wing).unwrap()[0].1.len(), 1, "the named action's keys, as they are");
        assert_eq!(keys_of(&m, 2, &wing).unwrap()[0].1.len(), 9, "the third set is a plain loop");
        // the joint the donor moves is not touched, and a joint nobody allowed is not written
        assert_eq!(keys_of(&m, 0, b"upper_02").unwrap()[0].1.len(), 2);
        let other = Action { name: "all".into(), joints: vec![(b"upper_02".to_vec(), vec![(0, vec![rot_key(1, [0.0, 1.0, 0.0, 0.0])])])] };
        assert!(apply(&mut m, &[other], &allowed).is_empty());
        assert_eq!(keys_of(&m, 0, b"upper_02").unwrap()[0].1.len(), 2);
    }

    #[test]
    fn a_set_is_chosen_by_number_and_a_single_key_holds() {
        let tail = b"tail_01".to_vec();
        let by_number = Action { name: "2".into(), joints: vec![(tail.clone(), vec![(0, vec![rot_key(1, [0.9, 0.1, 0.0, 0.0]), rot_key(20, [0.8, 0.2, 0.0, 0.0])])])] };
        let mut m = model_with_sets(&["a", "b", "c"], 30);
        let keyed = apply(&mut m, &[by_number], &|_| true);
        assert_eq!(keyed.into_iter().collect::<Vec<_>>(), vec![(2, tail.clone())]);
        assert!(keys_of(&m, 1, &tail).is_none() && keys_of(&m, 2, &tail).is_some());
    }
}
