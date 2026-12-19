// Pointer sintetis untuk dua output 1280x720 dalam compositor uji.
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include "ptr.h"

static struct zwlr_virtual_pointer_manager_v1 *manager;

static void global(void *data, struct wl_registry *registry, uint32_t id,
                   const char *name, uint32_t version) {
    if (!strcmp(name, zwlr_virtual_pointer_manager_v1_interface.name))
        manager = wl_registry_bind(registry, id, &zwlr_virtual_pointer_manager_v1_interface, 1);
}
static void removed(void *data, struct wl_registry *registry, uint32_t id) {}

static uint32_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000 + t.tv_nsec / 1000000;
}

int main(int argc, char **argv) {
    if (argc != 3 || !getenv("WLR_BACKENDS") || strcmp(getenv("WLR_BACKENDS"), "headless"))
        return 1;
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) return 1;
    struct wl_registry *registry = wl_display_get_registry(display);
    struct wl_registry_listener listener = {global, removed};
    wl_registry_add_listener(registry, &listener, NULL);
    wl_display_roundtrip(display);
    if (!manager) return 1;
    struct zwlr_virtual_pointer_v1 *pointer =
        zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager, NULL);
    wl_display_roundtrip(display);
    int x = atoi(argv[1]), y = atoi(argv[2]);
    for (int i = 0; i <= 24; i++) {
        zwlr_virtual_pointer_v1_motion_absolute(pointer, now(), x + (getenv("DR_CLICK") ? 0 : 1280 * i / 24), y, 2560, 720);
        zwlr_virtual_pointer_v1_frame(pointer);
        wl_display_roundtrip(display);
        usleep(18000);
        if (i == 0 || i == 24) {
            zwlr_virtual_pointer_v1_button(pointer, now(), 0x110, i == 0);
            zwlr_virtual_pointer_v1_frame(pointer);
            wl_display_roundtrip(display);
            usleep(80000);
        }
    }
    zwlr_virtual_pointer_v1_destroy(pointer);
    wl_display_roundtrip(display);
    wl_display_disconnect(display);
    return 0;
}
