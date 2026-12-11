#ifndef YO3_PLAYER_SELECT_LOGIC_H
#define YO3_PLAYER_SELECT_LOGIC_H
/* Select Player: a picked player's model never loads while the screen closes (#132), and the steps are logged.
 *
 * login.swf (Konami's movie, unchanged) calls the game on its own: hovering a name calls goROverS at once and, 30
 * frames later, goROver, which loads that player's model into LoginWindow's one viewer (+0xA4). A click calls the
 * movie's btn_erase, which empties the buttons' handlers but not the frame counter, then goSelect (or hideAvator for
 * an empty slot, goCansel for Cancel). So a click within 30 frames of hovering a name gets goROver after goSelect:
 * a model load starts while the screen fades out and closes. A player on a slow Android emulator froze there after a
 * click, and waiting for the model before clicking avoided it. The guard, the same whichever player's model it is,
 * since every slot loads into the one viewer:
 *   - after a pick, a model load is dropped (goROver does nothing) until the list is live again: a new hover
 *     (goROverS) only comes from buttons the movie set up again (after a cancelled player creation, a deletion);
 *   - the window doesn't close (LoginWindow's frame handler setting its close flag and the viewer's) while the viewer
 *     still loads a model: the close waits for the load, at most YO3_SELECT_HOLD_MS, then goes ahead anyway;
 *   - each step is logged, and a screen still open YO3_SELECT_STUCK_MS after a pick says what it waits for.
 * Tested without the game by player-select-test.c. */
#include <stdint.h>

#define YO3_SELECT_HOLD_MS 20000u
#define YO3_SELECT_STUCK_MS 20000u

enum { YO3_PICK_NONE, YO3_PICK_SELECT, YO3_PICK_EMPTY, YO3_PICK_CANCEL, YO3_PICK_AVATAR, YO3_PICK_DELETE };

typedef struct {
    uintptr_t window;
    int pick;               /* YO3_PICK_*: what the player clicked last, until the list is live again */
    uint32_t pick_at;       /* when */
    uint32_t held_since;    /* the close waits for a model since then (0: not waiting) */
    int closed, stuck_said, dropped;
} Yo3PlayerSelect;

static const char *yo3_pick_name(int pick) {
    switch (pick) {
    case YO3_PICK_SELECT: return "a player"; case YO3_PICK_EMPTY: return "an empty slot";
    case YO3_PICK_CANCEL: return "Cancel"; case YO3_PICK_AVATAR: return "the avatar"; case YO3_PICK_DELETE: return "Delete";
    default: return "nothing";
    }
}

/* Another LoginWindow (each sign-in makes its own): start over. */
static void yo3_select_window(Yo3PlayerSelect *s, uintptr_t window) {
    if (s->window == window) return;
    Yo3PlayerSelect fresh = {0}; fresh.window = window; *s = fresh;
}

/* goROverS: a hover, so the movie's buttons are live (again). */
static void yo3_select_hover(Yo3PlayerSelect *s, uintptr_t window) {
    yo3_select_window(s, window);
    s->pick = YO3_PICK_NONE; s->held_since = 0; s->stuck_said = 0;
}

/* goSelect, hideAvator, goCansel, goAvatar, goDelete. */
static void yo3_select_pick(Yo3PlayerSelect *s, uintptr_t window, int pick, uint32_t now) {
    yo3_select_window(s, window);
    s->pick = pick; s->pick_at = now ? now : 1; s->stuck_said = 0;
}

/* goROver: whether to load the hovered player's model (0: dropped, a click came first). */
static int yo3_select_model(Yo3PlayerSelect *s, uintptr_t window) {
    yo3_select_window(s, window);
    if (s->pick == YO3_PICK_NONE) return 1;
    ++s->dropped; return 0;
}

enum { YO3_CLOSE_NOW, YO3_CLOSE_WAIT, YO3_CLOSE_GIVE_UP };
/* The frame handler is about to close the window: now, or wait for the viewer's load (`loading`). */
static int yo3_select_close(Yo3PlayerSelect *s, uintptr_t window, int loading, uint32_t now) {
    yo3_select_window(s, window);
    if (!loading) { s->held_since = 0; s->closed = 1; return YO3_CLOSE_NOW; }
    if (!s->held_since) s->held_since = now ? now : 1;
    if (now - s->held_since < YO3_SELECT_HOLD_MS) return YO3_CLOSE_WAIT;
    s->held_since = 0; s->closed = 1; return YO3_CLOSE_GIVE_UP;
}

/* Each frame: whether to say now (once per pick) that the screen is still open long after a pick. */
static int yo3_select_stuck(Yo3PlayerSelect *s, uintptr_t window, uint32_t now) {
    if (s->window != window || s->closed || s->stuck_said || s->pick == YO3_PICK_NONE
        || s->pick == YO3_PICK_DELETE || s->pick == YO3_PICK_EMPTY) return 0;   /* those stay on the screen on purpose */
    if (now - s->pick_at < YO3_SELECT_STUCK_MS) return 0;
    s->stuck_said = 1; return 1;
}
#endif
