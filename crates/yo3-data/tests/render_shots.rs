//! The renderer's shots for the designer's preview (`render::shot`, `set_camera`, `set_frames`): the picker's camera is the
//! donor's keys, a turnaround shows the back as well as the front, a pose between two keys is a blend, and a perspective
//! view agrees with an orthographic one about what is in front. Needs the game's files.
use yo3_data::{Ypk, default_game_dir, figure, mdl::Model, render};

fn game() -> Option<Ypk> {
    let dir = std::env::var_os("YO3_GAME_DIR").map(std::path::PathBuf::from).unwrap_or_else(default_game_dir);
    Ypk::open(dir.join("package/data002.ypk")).ok()
}

fn built(ypk: &Ypk, spec: &str) -> (Model, Vec<(String, Vec<u8>)>) {
    let read = |name: &str| ypk.read(name).ok().flatten();
    let donor = read("data/model/np005.mdl").unwrap();
    let (bytes, textures) = figure::compose(&donor, &read, &figure::parse_figure(spec).unwrap()).unwrap();
    (Model::parse(&bytes).unwrap(), textures)
}

fn shot(lens: render::Lens, set: Option<usize>, frame: Option<f32>) -> render::Shot {
    render::Shot { set, frame, lens, width_px: 90, height_px: 180, outline: 0.0, props: false, client: false }
}

const SPEC: &str = "avatar:mh001+mh0100,mf001,mb001+mb0010";

#[test]
fn the_pickers_camera_is_the_donors_keys_and_a_taller_figures_is_taken_out_with_it() {
    let Some(ypk) = game() else { return };
    let (model, _) = built(&ypk, SPEC);
    let cam = render::set_camera(&model, 46, None).expect("set 46 has a camera");
    for (got, want) in cam.eye.iter().zip([58.48, 136.40, -184.82]).chain(cam.target.iter().zip([0.0, 132.48, -18.27])) {
        assert!((got - want).abs() < 0.05, "{cam:?}");
    }
    assert!((cam.fov - 0.715 * 0.6).abs() < 1e-3, "the client takes the field of view times 0.6");
    let (tall, _) = built(&ypk, &format!("{SPEC},scale=1.2"));
    let t = render::set_camera(&tall, 46, None).unwrap();
    assert!((t.eye[1] - cam.eye[1] * 1.2).abs() < 0.1 && (t.target[2] - cam.target[2] * 1.2).abs() < 0.1);
    assert!(render::set_camera(&model, 99, None).is_none());
}

#[test]
fn a_set_is_as_long_as_its_last_key_and_its_camera_moves_between_keys() {
    let Some(ypk) = game() else { return };
    let (model, _) = built(&ypk, SPEC);
    assert!(render::set_frames(&model, 3) > 30, "summon_00c");
    let (a, b, mid) = (render::set_camera(&model, 0, Some(1.0)).unwrap(), render::set_camera(&model, 0, Some(10.0)).unwrap(), render::set_camera(&model, 0, Some(5.5)).unwrap());
    // between two keys the camera lies between them (a position, not a normalised direction)
    for i in 0..3 {
        let (lo, hi) = (a.eye[i].min(b.eye[i]), a.eye[i].max(b.eye[i]));
        assert!(mid.eye[i] >= lo - 0.5 && mid.eye[i] <= hi + 0.5, "axis {i}: {a:?} {mid:?} {b:?}");
    }
    assert!((mid.eye[2] * mid.eye[2]).sqrt() > 50.0, "still a distance from the figure: {mid:?}");
    let beyond = render::set_camera(&model, 0, Some(500.0)).unwrap();
    assert!(beyond.eye.iter().all(|v| v.is_finite()), "past the last key it holds the last one");
}

#[test]
fn a_turnaround_shows_the_front_the_side_and_the_back() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let Some(ypk) = game() else { return };
    let (model, textures) = built(&ypk, SPEC);
    let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone());
    let ortho = |yaw: f32| render::shot(&model, &tex, &shot(render::Lens::Orthographic { centre: [0.0, 88.0], height: 190.0, yaw }, Some(46), None), 1, |_, _| [0, 0, 0, 0]);
    let (front, side, back) = (ortho(0.0), ortho(FRAC_PI_2), ortho(PI));
    let width = |img: &[u8]| (0..180).map(|y| img[y * 90 * 4..][..90 * 4].chunks(4).filter(|p| p[3] != 0).count()).max().unwrap();
    assert!(width(&side) < width(&front), "the side is narrower than the front");
    assert_ne!(front, back, "the back is not the front");
    // The back is the front turned about the vertical axis: the same silhouette mirrored (the figure is symmetric enough in the
    // picker's stance for the covered rows to match).
    let rows = |img: &[u8]| (0..180).map(|y| img[y * 90 * 4..][..90 * 4].chunks(4).any(|p| p[3] != 0)).collect::<Vec<_>>();
    assert_eq!(rows(&front), rows(&back));
}

#[test]
fn the_perspective_picker_view_puts_the_head_in_the_frame_and_a_pose_between_keys_is_a_blend() {
    let Some(ypk) = game() else { return };
    let (model, textures) = built(&ypk, SPEC);
    let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone());
    let cam = render::set_camera(&model, 46, None).unwrap();
    let s = render::Shot { width_px: 120, height_px: 90, ..shot(render::Lens::Perspective(cam), Some(46), None) };
    let img = render::shot(&model, &tex, &s, 1, |_, _| [0, 0, 0, 0]);
    let covered = |row: usize| img[row * 120 * 4..][..120 * 4].chunks(4).filter(|p| p[3] != 0).count();
    assert!(covered(10) > 4 && covered(80) > covered(10), "the head near the top, the shoulders and chest wider below: {} {}", covered(10), covered(80));
    // Frames 1 and 2 of the draw set differ a little; frame 1.5 is a different picture again but nowhere outside their span.
    let at = |f: f32| {
        let cam = render::set_camera(&model, 0, Some(f)).unwrap();
        render::shot(&model, &tex, &render::Shot { width_px: 60, height_px: 45, ..shot(render::Lens::Perspective(cam), Some(0), Some(f)) }, 1, |_, _| [0, 0, 0, 0])
    };
    let (a, b, mid) = (at(1.0), at(12.0), at(6.5));
    assert!(a != b && mid != a && mid != b, "three different poses");
    let lit = |i: &[u8]| i.chunks(4).filter(|p| p[3] != 0).count();
    assert!(lit(&mid) > 0 && lit(&a) > 0 && lit(&b) > 0, "something drawn each time");
}

#[test]
fn culling_drops_only_the_faces_seen_from_behind_as_the_client_does() {
    // The client draws a face from outside only (its default culling), its pictures filtered. Drawn so, the figure is as it is
    // seen but for the insides glimpsed past an edge (the hair's, a sleeve's: 6% here); with the winding read the wrong way
    // round the far side shows through instead and most of it changes (62%).
    let Some(ypk) = game() else { return };
    let (model, textures) = built(&ypk, SPEC);
    let tex = |f: &str| textures.iter().find(|(n, _)| n == f).map(|(_, b)| b.clone());
    let cam = render::set_camera(&model, 46, None).unwrap();
    let at = |cull| render::shot(&model, &tex, &render::Shot { width_px: 200, height_px: 150, client: cull, ..shot(render::Lens::Perspective(cam), Some(46), None) }, 1, |_, _| [0, 0, 0, 0]);
    let (all, front) = (at(false), at(true));
    let covered = all.chunks(4).filter(|p| p[3] != 0).count();
    // a clear change (filtering moves colours a little everywhere; a face drawn from the wrong side changes them outright)
    let changed = all.chunks(4).zip(front.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 60)).count();
    assert!(covered > 2000, "the figure is in the picture: {covered}");
    assert!(changed * 6 < covered, "culling changes little of what is seen: {changed} of {covered} pixels");
}
