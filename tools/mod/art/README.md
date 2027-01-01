# The project's pictures in the game

Pictures the game shows that were made for the project: the connection DLL's "∞" pictures below, the new Types'
icons ([below](#the-new-types-pictures)), and the Tag Duel Hall's team screen's in [`tag-duel/`](#the-tag-duel-halls-team-screen-tag-duel). The DLL's pictures are made for the project: original project artwork, permitted for use,
modification and distribution under the repository's MIT license. Each PNG is rendered from the editable SVG beside it
and compiled into the DLL (nothing ships beside it), so a change here needs a new Desktop release. All are drawn at
**four times** the size they appear on screen (the DLL shows them at 25%, centred on the digits they replace), on a
transparent background (PNG RGBA).

| Picture | Where | Canvas | Style |
| --- | --- | --- | --- |
| `lp-infinity.png` | the duel's LP disc, in place of the five LP digits, while a player's LP is ∞ | 160 × 64 | a bold white sign: 12 px strokes along a 108 × 32 centre line, a 4 px near-black outline, a sharp 75% black shadow 4 px right and down, as heavy as the "LP" label above it |
| `damage-infinity-loss.png` | the damage pop-up of an ∞ loss ("-∞") | 354 × 136 | the pop-up's loss digits (duel_font_e_anim_01): red #FD134F, 28 px strokes with an 8 px black outline, a minus as the game's |
| `damage-infinity-gain.png` | the damage pop-up of an ∞ gain ("∞", no plus: the game's gains have none) | 244 × 136 | the pop-up's gain digits (duel_font_e_anim_00): cyan #01E9FE, as the loss one |
| `k-lp.png` | after the LP counter's digits for a finite LP above 99,999 ("150k"), scaled to a digit's height | 64 × 80 | as `lp-infinity.png`: white 12 px strokes, a 4 px near-black outline, the shadow |
| `k-damage-loss.png`, `k-damage-gain.png` | after the pop-up's digits for a finite change above 99,999 ("-100k", "100k") | 112 × 136 | as the ∞ pop-ups: red or cyan 28 px strokes with an 8 px black outline |

Checked in the game under Wine (2026-11-25). The LP sign: centred in both LP discs at 200,000 LP; a first version with
8 px strokes and no outline looked thin there. The pop-ups: "-∞" beside the monster an ∞ ATK destroyed while the
opponent's LP counted down to 0, and "∞" over Mystik Wok on the anime Geh while the LP counted up to ∞, the game's
digits hidden.

To render them again (librsvg's `rsvg-convert`; CairoSVG or Inkscape give the same pictures), then the header:

```sh
rsvg-convert -w 160 -h 64 tools/mod/art/lp-infinity.svg -o tools/mod/art/lp-infinity.png
rsvg-convert tools/mod/art/damage-infinity-loss.svg -o tools/mod/art/damage-infinity-loss.png
rsvg-convert tools/mod/art/damage-infinity-gain.svg -o tools/mod/art/damage-infinity-gain.png
rsvg-convert -w 64 -h 80 tools/mod/art/k-lp.svg -o tools/mod/art/k-lp.png
rsvg-convert tools/mod/art/k-damage-loss.svg -o tools/mod/art/k-damage-loss.png
rsvg-convert tools/mod/art/k-damage-gain.svg -o tools/mod/art/k-damage-gain.png
python3 tools/mod/make-infinity-pictures.py
```

`make-infinity-pictures.py` writes `tools/mod/infinity-pictures.h` from those six PNGs (`--check` tells when they
differ; `tools/mod/test_infinity_pictures.py` checks it, and that each picture is RGBA at 4× with its SVG, in `task
check`). Then `task build:mod` and a live look: a scratch server with `--duel-lp 200000` shows ∞ in both LP discs from
the duel's start, and `--duel-field 0:mzone:12671,0:hand:5978` with `anime-cards` on (the anime Geh and Mystik Wok)
shows the gain pop-up, Geh's attack the loss one (docs/client-internals.md, "Numbers in the duel: LP and ATK").

## The new Types' pictures

The four Types the game never had (Illusion, Creator God, Wyrm, Yokai: [client internals](../../../docs/client-internals.md#types-the-game-never-had))
have no picture in the game's Flash files, so the DLL draws its own (`tools/mod/new-types.h`), compiled from
`tools/mod/type-pictures.h`. They use original silhouettes, strong highlights and deep shadows on transparency,
like the game's own Type icons. There are no letters or square backplates.

| Picture | Where | Canvas | Design |
| --- | --- | --- | --- |
| `type-illusion.png`, `type-creator-god.png`, `type-wyrm.png`, `type-yokai.png` | the card panels' Type slot (duel, Edit Deck, shop, gifts), the Trunk's rows, the declare-a-Type dialog's rows and Edit Deck's Filter by Type buttons | 64 × 64, shown at 16 × 16 | Amethyst eye (Illusion), gold sun crest (Creator God), jade spirit dragon (Wyrm), red oni mask (Yokai) |
| `field-illusion.png`, `field-creator-god.png`, `field-wyrm.png`, `field-yokai.png` | the duel field's Type label under a monster whose Type an effect changed (DNA Surgery) | 64 × 64, shown at 16 × 16 | the same |

The game's own Type pictures use recognisable subjects such as Pyro's flame and Zombie's skull. Draw each icon
at 64 × 64 and check it at 16 × 16. Then render and rebuild the header:

```sh
for f in type-illusion type-creator-god type-wyrm type-yokai field-illusion field-creator-god field-wyrm field-yokai; do
  rsvg-convert -w 64 -h 64 tools/mod/art/$f.svg -o tools/mod/art/$f.png
done
python3 tools/mod/make-infinity-pictures.py
```

`test_infinity_pictures.py` checks that each is a 64 × 64 RGBA picture with its SVG and that the header is current. A
live look: Edit Deck's search for "metaphys" (the panel and the Trunk), its Filter by Type, and a duel with DNA Surgery
(`--duel-field 0:szone-set:4951,0:mzone:11212`, the declare dialog and the field label).

## The request for an artist (the LP sign)

The LP sign was first a placeholder, with this request for an artist; the pop-up pictures follow the same rules in the
pop-up's own font.

> One picture: an **infinity sign (∞)** that replaces the life-point number inside the round LP badge of a duel screen.
> It must look like it belongs to the same font as the digits it replaces.
>
> - **File:** PNG, RGBA (transparent background), **160 × 64 pixels**. Nothing else in the picture: no badge, no
>   background, no "LP" label.
> - **Scale:** the picture is drawn at **4× the size it appears on screen** (the game shows it at 25%: 40 × 16 screen
>   pixels). Design it at 4× and check it reduced to 40 × 16: it must stay crisp and readable at that size.
> - **Size of the sign:** centred on the canvas; about **48 px tall** (12 on screen, the digits' height) and
>   **112–128 px wide** (28–32 on screen, about two and a half digits). The rest of the canvas stays transparent; the
>   game centres the whole canvas on the digits' place.
> - **Style:** the LP digits' own: **pure white** (#FFFFFF), **blocky, geometric strokes** with squared, slightly
>   chamfered corners (the digits' 0 and 8 are rounded rectangles, not ovals), the ∞ as two squared loops joined at a
>   crossing, a **drop shadow** in black at about 75% opacity, offset **4 px right and 4 px down**, no blur.
> - **Background it sits on:** a dark slate-grey disc (about #4A5563, a lighter rim) under a white "LP" label.
> - **One version only:** the game's red "low LP" colour never applies to an LP this high.
> - **Deliver:** the PNG, plus the source file (layers or vector), and a note that it may be used in the project.

## The Tag Duel Hall's team screen (`tag-duel/`)

The owner's design for the team screen (#97, asset kits v1 and v2 of 2026-12-04: v2 slimmed the title's accents and smoothed the silhouette): original artwork made for the project, under
the repository's MIT license. Transparent RGBA PNGs at **1x** for the 1024×768 frame, each with its vector source (the
lettering outlined: no fonts needed). The screen (`tools/mod/flash/tag-team`) loads them as `yo3_NAME.png`: the launcher
writes them beside it (`yo3_data::added::TAG_TEAM_PICTURES`, so a change here needs a new Desktop release) and the DLL
serves `data/gfx/yo3_*.png` from its folder. Placed as the owner's reference mockup (positions in
docs/client-internals.md, "Tag duels"); in the 1024×600 frame they show smaller.

| Picture | Canvas | Where |
| --- | --- | --- |
| `plate-blue`, `plate-red` | 250 × 34 | above each team's column in the lobby |
| `plate-{start,ready,cancel}-{normal,hover,pressed,disabled}` | 340 × 62 | the main button: Start Tag Duel for the host, Ready and Cancel Ready for the others |
| `plate-blank-{blue,red}`, `plate-blank-{normal,hover,pressed,disabled}` | 250 × 34, 340 × 62 | the same signs and button without lettering: a game in another language than English has the movie write the words on them |
| `order-1st-neutral`, `order-2nd-neutral` | 72 × 28 | each seat's order badge just under its portrait frame's top edge, from inside its inner side towards the centre, tinted to the team in Flash (colours multiplied: cyan `#60DFF1`, pink `#F18CA6`) |
| `you-tag` | 60 × 24 | inside your seat's top left corner |
| `you-silhouette` | 110 × 110 | a person's portrait, in the lobby and the list of open tag duels (the map has no face of anyone) |
| `person-yours`, `person-opponent` | 128 × 128 | in a tag duel among people, the portrait of a partner on either side (`you-silhouette` on the side's colour): each game draws only its own avatar and the opposing leader's |
| `vs` | 160 × 88 | the VS between the teams (the reference's; `?vs=font` in the preview draws the game font's instead) |

The plates come from `make-plates.py` (fontTools and Liberation Sans for the outlined lettering, `rsvg-convert` for the PNGs), in the
metal and blue of the game's own buttons. The owner's earlier title, headers, Start and Ready buttons
(`tag-duel-logo`, `team-header-*`, `start-tag-duel-*`, `ready-*`) stay here but no longer ship: the
lobby's title and signs are the game's own parts (docs/client-internals.md, "The tag duel lobby").

The kit's rendering script and its editable-text SVGs stay with the owner's originals (`logs/artwork/`, not in git).
`added.rs` `the_team_screens_pictures_have_their_sizes_and_colours_issue_97` checks each picture's size and transparency.

Artwork refinement v2 (2026-12-04): the title uses two slim accents per side, with no underline; the player silhouette
has a smooth head and softer cyan rim. Their canvases are unchanged. The team's partner bracket is drawn in the
movie, attached to the first seat's deck plate and the second portrait's rim, with square nodes only at its endpoints.

## The map's "coming soon" card (`coming-soon/`)

`budget-went-to-blue-eyes.png` is the owner's "ARTWORK NOT FOUND" card ("Budget went to Blue-Eyes."), the note the map's
Arcade and Team Meeting Place open shows it. It is a raster picture with no SVG source: made from the owner's 1041×1510
original (kept with the owner) at 300×435, twice the 150×218 the note shows it at, then quantised with
`pngquant --quality 75-95`. The launcher writes it beside our screens as `data/gfx/yo3_budget-went-to-blue-eyes.png`
(`added::MAP_PICTURES`). Checked in the game under Wine (2026-12-11).
