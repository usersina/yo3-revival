//! A player's recorded duel against the computer under the duel check: `YO3_RECORDING=PATH` (a `recordings/…/ID.jsonl.gz`,
//! every duel's, or the pinned one a `bug` report names). The engine plays it again exactly (its deal and both sides'
//! answers), and the model of the client follows the translator's commands: a failure names the first step where what the
//! player saw left the engine's duel. Without the variable the test does nothing. Needs the engine files the duel was
//! played with (`tools/monkey/duel-replay.py` checks that first).
use yo3_server::duelcheck::scenario::engine_dir;
use yo3_server::duelcheck::selfplay;
use yo3_server::recordings::{Recorded, read};

#[test]
fn a_recorded_duel_keeps_the_clients_view_with_the_engines() {
    let Some(path) = std::env::var_os("YO3_RECORDING").map(std::path::PathBuf::from) else { return };
    let Some(dir) = engine_dir() else { return };
    let header = read(&path).expect("the recording reads").into_iter().next().expect("a header");
    let anime = header["anime"] == true;
    let r = Recorded::load(&path).expect("a duel against the computer");
    let team = r.player_team.expect("the header names the player's team (recordings from v0.1.44 on)") as usize;
    let answers = r.answers.len();
    let played = selfplay::play_recording(&dir, r, anime, team).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    eprintln!("{}: {} engine steps, {} turns, {answers} recorded answers, winner {:?}: the client's view kept with the engine's",
        path.display(), played.steps, played.turns, played.winner);
}
