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
    fn our_movie_needs_a_script() {
        let game = movie(&[(39, &[1]), (1, &[]), (0, &[])], 1);
        let ours = movie(&[(1, &[]), (0, &[])], 1);
        assert!(with_timeline(&game, &ours).is_err());
    }
}
