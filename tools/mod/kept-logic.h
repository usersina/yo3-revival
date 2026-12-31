#ifndef YO3_KEPT_LOGIC_H
#define YO3_KEPT_LOGIC_H
/* Forgetting a game object the moment the game destroys it (kept.h says which and why), without the game: kept-test.c.
 * A C++ object's vtable slot 0 is its deleting destructor (thiscall, one flag word, ret 4). Ours takes that slot in each
 * class we keep an object of, clears every place that still holds the object, then runs the game's. */
#include <stdint.h>
#include <string.h>
typedef void *(__attribute__((thiscall)) *Yo3Gone)(void *, unsigned);
typedef struct {
    uint32_t vtable, destructor;    /* evidence addresses (game-image.h) */
    const char *name;
    void (*before)(void *object);   /* what of ours goes with it, or NULL */
    void *at; Yo3Gone game;         /* the vtable in this process and the game's destructor, once installed */
} Yo3KeptClass;
static struct { Yo3KeptClass *classes; unsigned class_count; void *const *places; unsigned place_count; } yo3_kept;

/* Clears each place that holds `object`: how many did. Copied as bytes, as some places keep it as a number. */
static unsigned yo3_forget(const void *object) {
    unsigned cleared=0;
    for(unsigned i=0;object && i<yo3_kept.place_count;++i) {
        const void *held;
        memcpy(&held,yo3_kept.places[i],sizeof held);
        if(held==object) { memset(yo3_kept.places[i],0,sizeof held); ++cleared; }
    }
    return cleared;
}
static void *__attribute__((thiscall,force_align_arg_pointer)) kept_gone(void *object, unsigned flags) {
    Yo3KeptClass *of=yo3_kept.classes;
    /* Reached through one of the slots below, so the class is there: a derived class has a vtable of its own. */
    while(of->at!=*(void **)object) ++of;
    if(of->before) of->before(object);
    yo3_forget(object);
    return of->game(object,flags);
}
#endif
