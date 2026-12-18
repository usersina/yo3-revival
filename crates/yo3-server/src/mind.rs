//! An NPC's mind (#117): how it plays and what it says, two parts chosen per character. A [`Brain`] answers the rules
//! engine's prompts for the NPC's seat; a [`Voice`] says its lines at the duel's moments, which `banter` finds in the
//! engine's messages and paces to what the client shows. Today's are the duel bot ([`EngineBrain`], crates/yo3-engine's
//! `think` with the character's style) and the lines file (`banter::LinesVoice`, `npc_lines.txt`); later brains and
//! voices (a language model's, with these as its fallback) plug in here without the duel session changing.
use std::io;

use serde_json::Value as Json;

use crate::engine::Engine;

/// The duel's dice for a mind's choices: seeded from the duel's seed, so a duel's words come out the same for a seed.
#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed | 1)
    }

    pub fn roll(&mut self) -> u64 {
        crate::duel::next(&mut self.0)
    }
}

/// How an NPC decides its moves.
pub trait Brain: Send {
    /// The name a character gives it (`brain` in `npc_characters.json`).
    fn name(&self) -> &'static str;
    /// The answer to the engine's pending `prompt` for the NPC's seat, given back to the engine with `respond`.
    fn decide(&mut self, engine: &mut Engine, prompt: &Json) -> io::Result<Json>;
    /// The engine's messages of each step, in order, before its prompt is answered: for a brain that follows the duel
    /// beyond what the engine's state query says (the turn, the chain: `decision::Track`). Nothing for the duel bot.
    fn observe(&mut self, _messages: &[Json]) {}
    /// Whether deciding `prompt` may take long enough for the player to notice (a language model's call): the duel
    /// session then sends what the NPC has done so far before asking (#122). Never for the duel bot, which answers in
    /// moments, so its turns go out whole.
    fn slow(&self, _prompt: &Json) -> bool {
        false
    }
    /// A line the brain wants said in the duel's chat after its last decision (a language model's `say`, #121), taken
    /// once; the voice's rules (a few lines a turn, cleaned) decide whether it goes. Nothing for the duel bot.
    fn take_say(&mut self) -> Option<String> {
        None
    }
}

/// A brain that waits before every decision of its inner brain and calls each one slow: the way to see an NPC's turn
/// sent as it is decided (#122) before a language model plays. `YO3_NPC_SLOW_MS` makes every NPC's brain one (a test
/// aid: docs/development.md); tests build one with a delay of 0.
pub struct SlowBrain {
    pub inner: Box<dyn Brain>,
    pub delay: std::time::Duration,
}

impl Brain for SlowBrain {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    fn decide(&mut self, engine: &mut Engine, prompt: &Json) -> io::Result<Json> {
        std::thread::sleep(self.delay);
        self.inner.decide(engine, prompt)
    }

    fn observe(&mut self, messages: &[Json]) {
        self.inner.observe(messages);
    }

    fn slow(&self, _prompt: &Json) -> bool {
        true
    }

    fn take_say(&mut self) -> Option<String> {
        self.inner.take_say()
    }
}

/// The delay `YO3_NPC_SLOW_MS` asks of every NPC decision (the test aid above), if set.
pub fn slow_from_env() -> Option<std::time::Duration> {
    std::env::var("YO3_NPC_SLOW_MS").ok()?.parse().ok().map(std::time::Duration::from_millis)
}

/// The duel bot (crates/yo3-engine/src/bot): the engine's `think` with the character's style, which also names the
/// engine's own brain (`search`, `rules`, `placeholder`) and carries the skills and Pegasus' sight.
pub struct EngineBrain {
    pub style: Json,
}

impl Brain for EngineBrain {
    fn name(&self) -> &'static str {
        "engine"
    }

    fn decide(&mut self, engine: &mut Engine, _prompt: &Json) -> io::Result<Json> {
        engine.think(self.style.clone())
    }
}

/// A moment the NPC may speak at: its kind (`banter`'s: greet, turn, ace, direct, hurt, win, lose, heart, eye_hand,
/// eye_set, trump and the blind ones), the card it is about, and the player's name.
#[derive(Clone, Copy, Debug)]
pub struct Moment<'a> {
    pub kind: &'static str,
    pub card: Option<&'a str>,
    pub you: &'a str,
    /// The damage the NPC took (a `hurt` moment).
    pub amount: Option<u64>,
}

/// What an NPC says. `banter` decides when it may speak (the first time a moment comes, then by chance, at most a few
/// lines a turn); the voice decides the words.
pub trait Voice: Send {
    /// The name a character gives it (`voice` in `npc_characters.json`).
    fn name(&self) -> &'static str;
    /// Whether it speaks at moments of `kind` at all (a character without `eye_hand` lines never reads the hand).
    fn speaks(&self, kind: &str) -> bool;
    /// Whether `card` is one of its trump cards, hailed once a duel when the NPC plays it.
    fn trump(&self, card: &str) -> bool;
    /// Its words at `moment`, if any; `dice` for any choice it makes.
    fn say(&mut self, moment: &Moment, dice: &mut Dice) -> Option<String>;
    /// Right after `say` gave its line for `moment`: words still being written for it (a language model's), which go
    /// instead of the line when they are in by the moment's time (crate::llm_voice). None for a voice that has them all.
    fn ask(&mut self, _moment: &Moment) -> Option<crate::llm_voice::Pending> {
        None
    }
}

/// The brain a character's `style` asks for (crate::npc::style; null for an NPC with none).
pub fn brain(style: &Json) -> Box<dyn Brain> {
    Box::new(EngineBrain { style: style.clone() })
}

/// The voices a character may name (`voice` in `npc_characters.json`; none names the lines file).
pub const VOICES: &[&str] = &["lines"];
// The language model's voice (`llm_voice::LlmVoice`) is not a character's own choice: a host turns it on for the NPCs
// it names (`npc-llm-npcs`), and the lines file stays under it as its fallback.

/// The voice of the NPC named `name`, if it has one: the lines file's ([`VOICES`]); `Banter::llm` puts the language
/// model's over it.
pub fn voice(name: &str) -> Option<Box<dyn Voice>> {
    crate::banter::LinesVoice::of(name).map(|v| Box::new(v) as Box<dyn Voice>)
}

/// One NPC seat's mind through one duel: its brain, and its voice with the moments it speaks at (`banter`), its npc_id
/// and name for the chat window.
pub struct Mind {
    pub brain: Box<dyn Brain>,
    pub banter: Option<(crate::banter::Banter, u32, String)>,
    /// A tag duel's NPC leader's partner's voice (#97): it watches the duel as the leader's does, and its lines are the
    /// ones said while it plays.
    pub tag_banter: Option<(crate::banter::Banter, u32, String)>,
    /// A tag duel's player's own partner's voice (#97): it watches the duel for its end only, and says its `win` or
    /// `lose` line in the partners' tab (its other words are the language model's, `Duel::tag_chats`).
    pub mine_banter: Option<(crate::banter::Banter, u32, String)>,
}

impl Default for Mind {
    /// The duel bot with no style and no voice: before a duel starts, and an NPC the client names but we don't know.
    fn default() -> Mind {
        Mind { brain: brain(&Json::Null), banter: None, tag_banter: None, mine_banter: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_has_the_bot_for_a_brain_and_its_lines_for_a_voice() {
        for c in crate::npc::characters() {
            let style = crate::npc::style(&c.name);
            assert_eq!(brain(&style).name(), "engine", "{}", c.name);
            assert_eq!(voice(&c.name).map(|v| v.name()), Some("lines"), "{}", c.name);
        }
        assert!(voice("Someone Else").is_none(), "an NPC with no lines says nothing");
        assert_eq!(Mind::default().brain.name(), "engine");
    }

    #[test]
    fn the_dice_follow_the_seed() {
        let roll = |seed| {
            let mut d = Dice::new(seed);
            [d.roll(), d.roll(), d.roll()]
        };
        assert_eq!(roll(7), roll(7));
        assert_ne!(roll(7), roll(8));
    }
}
