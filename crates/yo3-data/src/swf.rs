//! Flash movies made on the player's machine from the game's own (#97): Revival's screens are the game's movies with
//! their timeline replaced by ours, so they show the game's own parts (art, exported symbols and their classes) without
//! Konami's bytes leaving the player's install. The repo carries only our compiled script (a one-frame SWF made by
//! `tools/mod/make-flash.py`); [`with_timeline`] puts its frame on the game movie's definitions.
//!
//! SWF layout (Adobe's SWF File Format Specification, version 8): `FWS` or `CWS` (zlib after the first 8 bytes), the
//! version, the file's length, then the frame RECT, the frame rate (u16) and count (u16), then tags, each a u16 of
//! `code << 6 | length` (63: a u32 length follows).
use std::io::Read;

/// The tags of a root timeline, which [`with_timeline`] replaces; every other tag (definitions, exports, class
/// initialisers, imports, file attributes) is kept. ShowFrame 1, PlaceObject 4, RemoveObject 5, DoAction 12,
/// StartSound 15, PlaceObject2 26, RemoveObject2 28, FrameLabel 43, PlaceObject3 70, End 0.
const TIMELINE: &[u16] = &[0, 1, 4, 5, 12, 15, 26, 28, 43, 70];
const SHOW_FRAME: u16 = 1;
const DO_ACTION: u16 = 12;

/// One tag: its code and body.
#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub code: u16,
    pub body: Vec<u8>,
}

/// A movie: its version, the header after the length (frame RECT, rate and count), and its tags.
#[derive(Clone, Debug)]
pub struct Movie {
    pub version: u8,
    pub header: Vec<u8>,
    pub tags: Vec<Tag>,
}

fn rect_len(first: u8) -> usize {
    let bits = (first >> 3) as usize;
    (5 + 4 * bits).div_ceil(8)
}

/// Reads a movie (compressed or not).
pub fn parse(data: &[u8]) -> Result<Movie, String> {
    if data.len() < 8 {
        return Err("not a SWF: too short".into());
    }
    let version = data[3];
    let body: Vec<u8> = match &data[..3] {
        b"FWS" => data[8..].to_vec(),
        b"CWS" => {
            let mut out = vec![];
            flate2::read::ZlibDecoder::new(&data[8..]).read_to_end(&mut out).map_err(|e| format!("not a SWF: {e}"))?;
            out
        }
        _ => return Err("not a SWF".into()),
    };
    let first = *body.first().ok_or("not a SWF: no header")?;
    let header_len = rect_len(first) + 4;
    let header = body.get(..header_len).ok_or("not a SWF: short header")?.to_vec();
    let mut tags = vec![];
    let mut at = header_len;
    while at + 2 <= body.len() {
        let word = u16::from_le_bytes([body[at], body[at + 1]]);
        at += 2;
        let (code, mut len) = (word >> 6, (word & 0x3F) as usize);
        if len == 0x3F {
            let long = body.get(at..at + 4).ok_or("not a SWF: a cut tag")?;
            len = u32::from_le_bytes([long[0], long[1], long[2], long[3]]) as usize;
            at += 4;
        }
        let tag = body.get(at..at + len).ok_or("not a SWF: a cut tag")?;
        at += len;
        tags.push(Tag { code, body: tag.to_vec() });
        if code == 0 {
            break;
        }
    }
    Ok(Movie { version, header, tags })
}

/// Writes a movie uncompressed (`FWS`), always with a long length for tags that may be read as such (the game's own
/// DefineBits tags keep theirs; any tag of 63 bytes or more needs one).
pub fn write(movie: &Movie) -> Vec<u8> {
    let mut body = movie.header.clone();
    for tag in &movie.tags {
        if tag.body.len() < 0x3F {
            body.extend((tag.code << 6 | tag.body.len() as u16).to_le_bytes());
        } else {
            body.extend((tag.code << 6 | 0x3F).to_le_bytes());
            body.extend((tag.body.len() as u32).to_le_bytes());
        }
        body.extend(&tag.body);
    }
    let mut out = b"FWS".to_vec();
    out.push(movie.version);
    out.extend(((body.len() + 8) as u32).to_le_bytes());
    out.extend(body);
    out
}

/// The game movie `game` with its root timeline replaced by `ours`'s first frame: every definition, export and class of
/// the game's movie, then our frame's scripts, one ShowFrame and End. The frame count becomes 1.
pub fn with_timeline(game: &[u8], ours: &[u8]) -> Result<Vec<u8>, String> {
    let mut movie = parse(game)?;
    let ours = parse(ours)?;
    let frame: Vec<Tag> = ours.tags.iter().take_while(|t| t.code != SHOW_FRAME).filter(|t| t.code == DO_ACTION).cloned().collect();
    if frame.is_empty() {
        return Err("our movie has no script in its first frame".into());
    }
    movie.tags.retain(|t| !TIMELINE.contains(&t.code));
    movie.tags.extend(frame);
    movie.tags.push(Tag { code: SHOW_FRAME, body: vec![] });
    movie.tags.push(Tag { code: 0, body: vec![] });
    let n = movie.header.len();
    movie.header[n - 2..].copy_from_slice(&1u16.to_le_bytes());
    Ok(write(&movie))
}

/// The game movie `game` with `ours`'s first-frame scripts added after the game's own first-frame scripts: everything
/// else of the game's movie stays (its timeline, labels, placements), so it plays as before plus our script.
pub fn with_script(game: &[u8], ours: &[u8]) -> Result<Vec<u8>, String> {
    let mut movie = parse(game)?;
    let ours = parse(ours)?;
    let frame: Vec<Tag> = ours.tags.iter().take_while(|t| t.code != SHOW_FRAME).filter(|t| t.code == DO_ACTION).cloned().collect();
    if frame.is_empty() {
        return Err("our movie has no script in its first frame".into());
    }
    let first_frame_end = movie.tags.iter().position(|t| t.code == SHOW_FRAME).ok_or("the game's movie has no frame")?;
    movie.tags.splice(first_frame_end..first_frame_end, frame);
    Ok(write(&movie))
}

/// The movie `movie` with the definitions of `library` too (its imports, shapes, sprites and exports; tools/mod/flash/kit.swf),
/// before its first frame's end, so its scripts can attach them. Their ids must be free in `movie`: the kit's start at 20000.
pub fn with_library(movie: &[u8], library: &[u8]) -> Result<Vec<u8>, String> {
    let mut movie = parse(movie)?;
    let defined = |tags: &[Tag]| -> std::collections::HashSet<u16> {
        tags.iter().filter(|t| DEFINITIONS.contains(&t.code) && t.body.len() >= 2).map(|t| u16::from_le_bytes([t.body[0], t.body[1]])).collect()
    };
    let parts: Vec<Tag> = parse(library)?.tags.into_iter().filter(|t| !TIMELINE.contains(&t.code) && t.code != FILE_ATTRIBUTES).collect();
    if let Some(id) = defined(&movie.tags).intersection(&defined(&parts)).next() {
        return Err(format!("both movies define the character {id}"));
    }
    let at = movie.tags.iter().position(|t| [SHOW_FRAME, DO_ACTION].contains(&t.code)).ok_or("the movie has no frame")?;
    movie.tags.splice(at..at, parts);
    Ok(write(&movie))
}

/// FileAttributes, one per movie; and the definitions whose body starts with their character's id: shapes (2, 22, 32, 83),
/// bitmaps (6, 20, 21, 35, 36), buttons (7, 34), fonts (10, 48, 75), texts (11, 33, 37), sounds (14) and sprites (39).
const FILE_ATTRIBUTES: u16 = 69;
const DEFINITIONS: &[u16] = &[2, 22, 32, 83, 6, 20, 21, 35, 36, 7, 34, 10, 48, 75, 11, 33, 37, 14, 39];

/// DefineEditText, a text field's definition.
const DEFINE_EDIT_TEXT: u16 = 37;

/// Where a DefineEditText body keeps its MaxLength (a u16), when it has one, and its variable name (Adobe's SWF 8
/// specification: CharacterID, Bounds, two bytes of flags, then FontID, FontClass, FontHeight, TextColor and MaxLength
/// each when flagged, the layout when flagged, then VariableName).
fn edit_text_fields(body: &[u8]) -> Option<(Option<usize>, &[u8])> {
    let mut at = 2 + rect_len(*body.get(2)?);
    let (a, b) = (*body.get(at)?, *body.get(at + 1)?);
    at += 2;
    let (has_font, has_max, has_color, has_class, has_layout) = (a & 0x01 != 0, a & 0x02 != 0, a & 0x04 != 0, b & 0x80 != 0, b & 0x20 != 0);
    if has_font { at += 2 }
    if has_class { at += body.get(at..)?.iter().position(|&c| c == 0)? + 1 }
    if has_font { at += 2 }
    if has_color { at += 4 }
    let max = has_max.then_some(at);
    if has_max { at += 2 }
    if has_layout { at += 9 }
    let rest = body.get(at..)?;
    Some((max, &rest[..rest.iter().position(|&c| c == 0)?]))
}

/// The game movie `game` with the text field bound to `variable` taking up to `max` characters (its MaxLength), the rest
/// as it was: Edit Deck's Save dialog's deck name (`deck_edit_regist.swf`, `_root.deck_name_s`) takes 15.
pub fn with_text_limit(game: &[u8], variable: &str, max: u16) -> Result<Vec<u8>, String> {
    let mut movie = parse(game)?;
    let field = movie.tags.iter().enumerate().filter(|(_, t)| t.code == DEFINE_EDIT_TEXT)
        .find_map(|(i, t)| edit_text_fields(&t.body).filter(|(_, name)| *name == variable.as_bytes()).map(|(at, _)| (i, at)));
    match field {
        Some((i, Some(at))) => movie.tags[i].body[at..at + 2].copy_from_slice(&max.to_le_bytes()),
        Some((_, None)) => return Err(format!("the text field {variable} has no length limit")),
        None => return Err(format!("no text field {variable}")),
    }
    Ok(write(&movie))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny movie: header (RECT with 5-bit fields of 0, rate, count 2), then `tags`.
    fn movie(tags: &[(u16, &[u8])], frames: u16) -> Vec<u8> {
        // A RECT of 0-bit fields is one byte; then the rate (30 fps) and the frame count.
        let header = [vec![0x00], 0x1E00u16.to_le_bytes().to_vec(), frames.to_le_bytes().to_vec()].concat();
        let tags = tags.iter().map(|(c, b)| Tag { code: *c, body: b.to_vec() }).collect();
        write(&Movie { version: 8, header, tags })
    }

    #[test]
    fn a_movie_round_trips() {
        let long = vec![7u8; 100];
        let data = movie(&[(39, &[1, 2, 3]), (26, &long), (1, &[]), (0, &[])], 1);
        let parsed = parse(&data).unwrap();
        assert_eq!(parsed.tags.len(), 4);
        assert_eq!(parsed.tags[1].body, long);
        assert_eq!(write(&parsed), data);
    }

    #[test]
    fn the_game_movies_definitions_stay_and_its_timeline_is_ours() {
        // The game's: a sprite definition (39), an export (56), a class initialiser (59), its timeline (a placement, a
        // label, a script, two frames). Ours: a script and a frame.
        let game = movie(&[(39, &[1]), (56, &[2]), (59, &[3]), (26, &[4]), (43, b"init\0"), (12, &[5]), (1, &[]), (12, &[6]), (1, &[]), (0, &[])], 2);
        let ours = movie(&[(69, &[0, 0, 0, 0]), (12, &[9, 9]), (1, &[]), (0, &[])], 1);
        let made = parse(&with_timeline(&game, &ours).unwrap()).unwrap();
        let codes: Vec<u16> = made.tags.iter().map(|t| t.code).collect();
        assert_eq!(codes, [39, 56, 59, 12, 1, 0]);
        assert_eq!(made.tags[3].body, [9, 9], "our script");
        assert_eq!(&made.header[made.header.len() - 2..], &1u16.to_le_bytes(), "one frame");
    }

    #[test]
    fn our_script_follows_the_game_movies_first_frame_scripts() {
        let game = movie(&[(39, &[1]), (12, &[5]), (26, &[4]), (1, &[]), (12, &[6]), (1, &[]), (0, &[])], 2);
        let ours = movie(&[(12, &[9]), (1, &[]), (0, &[])], 1);
        let made = parse(&with_script(&game, &ours).unwrap()).unwrap();
        let codes: Vec<u16> = made.tags.iter().map(|t| t.code).collect();
        assert_eq!(codes, [39, 12, 26, 12, 1, 12, 1, 0]);
        assert_eq!(made.tags[3].body, [9], "ours, last in the first frame");
        assert_eq!(&made.header[made.header.len() - 2..], &2u16.to_le_bytes(), "its frames as they were");
    }

    #[test]
    fn a_text_fields_length_limit_is_raised_by_its_variable() {
        // CharacterID 7, a RECT of 0-bit fields (one byte), flags HasFont|HasMaxLength|HasTextColor and HasLayout, FontID,
        // FontHeight, RGBA, MaxLength 15, the layout's 9 bytes, then the variable name.
        let field = |name: &str| [&[7, 0, 0x00, 0x07, 0x20, 1, 0, 0xF0, 0], &[0xFF; 4][..], &[15, 0], &[0; 9], name.as_bytes(), &[0]].concat();
        let game = movie(&[(37, &field("_root.other")), (37, &field("_root.deck_name_s")), (1, &[]), (0, &[])], 1);
        let made = parse(&with_text_limit(&game, "_root.deck_name_s", 32).unwrap()).unwrap();
        assert_eq!(made.tags[1].body[13..15], [32, 0]);
        assert_eq!(made.tags[0].body, field("_root.other"), "another field stays");
        assert!(with_text_limit(&game, "_root.nope", 32).is_err());
    }

    #[test]
    fn a_librarys_definitions_join_a_movie() {
        let game = movie(&[(69, &[0, 0, 0, 0]), (39, &[1, 0]), (12, &[5]), (1, &[]), (0, &[])], 1);
        let kit = movie(&[(69, &[0, 0, 0, 0]), (71, b"dlg_lib.swf\0"), (2, &[0x20, 0x4E, 7]), (56, &[2]), (1, &[]), (0, &[])], 1);
        let made = parse(&with_library(&game, &kit).unwrap()).unwrap();
        let codes: Vec<u16> = made.tags.iter().map(|t| t.code).collect();
        assert_eq!(codes, [69, 39, 71, 2, 56, 12, 1, 0]);
        let clash = movie(&[(2, &[1, 0, 9]), (1, &[]), (0, &[])], 1);
        assert!(with_library(&game, &clash).is_err(), "an id both define");
    }

    #[test]
    fn our_movie_needs_a_script() {
        let game = movie(&[(39, &[1]), (1, &[]), (0, &[])], 1);
        let ours = movie(&[(1, &[]), (0, &[])], 1);
        assert!(with_timeline(&game, &ours).is_err());
    }
}
