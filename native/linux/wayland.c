#include "../rain.h"
#include <gtk/gtk.h>
#include <gdk/gdkwayland.h>
#include <wayland-client.h>
#include "idle.h"

static const char help[] =
    "matrix-rain-wayland [--idle SECONDS | --fullscreen | --saver] [--red | --blue]\n"
    "  --idle waits for inactivity and repeats. --saver runs once until input.\n"
    "  --density 0..4  --size 0..4  --palette 0..5  --speed 0..5\n"
    "  --length 0..4   --camera 0..5  --effect 0..4\n"
    "Preview: 1/2/3 classic/red/blue, Space camera, C color, E effect, Esc quit.\n";
static const char *keys[] = {"--density","--size","--palette","--speed","--length","--camera","--effect"};
static const int counts[] = {5,5,6,6,5,6,5};
static uint32_t options, timeout_ms;
static enum { WINDOW, FULL, IDLE, ONCE } mode;
static GList *windows;
static guint timer;
static struct ext_idle_notifier_v1 *notifier;

static void set_option(int field, unsigned value) {
    unsigned shift = field * 4;
    options = (options & ~(15u << shift)) | (value << shift);
}

static gboolean draw(GtkWidget *widget, cairo_t *cr, gpointer scene) {
    int w = gtk_widget_get_allocated_width(widget);
    int h = gtk_widget_get_allocated_height(widget);
    int rw = w, rh = h;
    while (rw > 16384 || rh > 16384 || (gint64)rw * rh > 2304000) {
        rw = MAX(1, rw / 2);
        rh = MAX(1, rh / 2);
    }
    cairo_surface_t *surface = g_object_get_data(G_OBJECT(widget), "frame");
    if (!surface || cairo_image_surface_get_width(surface) != rw ||
                    cairo_image_surface_get_height(surface) != rh) {
        surface = cairo_image_surface_create(CAIRO_FORMAT_RGB24, rw, rh);
        g_object_set_data_full(G_OBJECT(widget), "frame", surface,
                               (GDestroyNotify)cairo_surface_destroy);
    }
    cairo_surface_flush(surface);
    rain_frame(scene, (uint32_t *)cairo_image_surface_get_data(surface), rw, rh, options);
    cairo_surface_mark_dirty(surface);
    cairo_scale(cr, (double)w / rw, (double)h / rh);
    cairo_set_source_surface(cr, surface, 0, 0);
    cairo_paint(cr);
    return TRUE;
}

static gboolean tick(gpointer unused G_GNUC_UNUSED) {
    for (GList *it = windows; it; it = it->next)
        gtk_widget_queue_draw(it->data);
    return G_SOURCE_CONTINUE;
}

static void dismiss(void) {
    if (!windows) return;
    g_source_remove(timer);
    for (GList *it = windows; it; it = it->next)
        gtk_widget_destroy(it->data);
    g_clear_pointer(&windows, g_list_free);
    if (mode != IDLE) gtk_main_quit();
}

static gboolean input(GtkWidget *widget G_GNUC_UNUSED, GdkEvent *event,
                      gpointer unused G_GNUC_UNUSED) {
    if (event->type == GDK_MOTION_NOTIFY && mode != ONCE) return FALSE;
    if (event->type == GDK_KEY_PRESS && mode != IDLE && mode != ONCE) {
        guint key = gdk_keyval_to_lower(event->key.keyval);
        if (key >= GDK_KEY_1 && key <= GDK_KEY_3)
            options = rain_preset(key - GDK_KEY_1);
        else if (key == GDK_KEY_space || key == GDK_KEY_c || key == GDK_KEY_e) {
            int k = key == GDK_KEY_space ? 5 : key == GDK_KEY_c ? 2 : 6;
            set_option(k, (((options >> (4*k)) & 15) + 1) % counts[k]);
        }
        if (key != GDK_KEY_Escape) return TRUE;
    }
    dismiss();
    return TRUE;
}

static void show(void) {
    if (windows) return;
    GdkDisplay *display = gdk_display_get_default();
    int n = mode == WINDOW ? 1 : gdk_display_get_n_monitors(display);
    for (int i = 0; i < n; ++i) {
        GtkWidget *win = gtk_window_new(GTK_WINDOW_TOPLEVEL);
        gtk_window_set_title(GTK_WINDOW(win), "Matrix Rain");
        gtk_window_set_default_size(GTK_WINDOW(win), 960, 540);
        void *scene = rain_new();
        g_object_set_data_full(G_OBJECT(win), "scene", scene, rain_free);
        g_signal_connect(win, "draw", G_CALLBACK(draw), scene);
        gtk_widget_add_events(win, GDK_BUTTON_PRESS_MASK | GDK_POINTER_MOTION_MASK |
                                   GDK_TOUCH_MASK | GDK_SCROLL_MASK);
        const char *events[] = {"delete-event","button-press-event","key-press-event",
                                "motion-notify-event","touch-event","scroll-event"};
        for (unsigned j = 0; j < G_N_ELEMENTS(events); ++j)
            g_signal_connect(win, events[j], G_CALLBACK(input), NULL);
        if (mode != WINDOW) {
            gtk_window_fullscreen_on_monitor(GTK_WINDOW(win),
                gdk_display_get_default_screen(display), i);
            gtk_widget_realize(win);
            GdkCursor *cursor = gdk_cursor_new_for_display(display, GDK_BLANK_CURSOR);
            gdk_window_set_cursor(gtk_widget_get_window(win), cursor);
            g_object_unref(cursor);
        }
        windows = g_list_prepend(windows, win);
        gtk_widget_show(win);
    }
    if (windows) timer = g_timeout_add(33, tick, NULL);
}

static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version) {
    (void)data;
    if (!notifier && version && !strcmp(interface, ext_idle_notifier_v1_interface.name))
        notifier = wl_registry_bind(registry, name, &ext_idle_notifier_v1_interface, 1);
}
static void removed(void *data, struct wl_registry *registry, uint32_t name) {
    (void)data; (void)registry; (void)name;
}
static void idled(void *data, struct ext_idle_notification_v1 *watch) {
    (void)data; (void)watch;
    if (mode == IDLE) show();
}
static void resumed(void *data, struct ext_idle_notification_v1 *watch) {
    (void)data; (void)watch;
    dismiss();
}

static gboolean listen_idle(void) {
    static const struct wl_registry_listener globals = {global, removed};
    static const struct ext_idle_notification_v1_listener listener = {idled, resumed};
    GdkDisplay *display = gdk_display_get_default();
    struct wl_display *wl = gdk_wayland_display_get_wl_display(display);
    struct wl_registry *registry = wl_display_get_registry(wl);
    wl_registry_add_listener(registry, &globals, NULL);
    int result = wl_display_roundtrip(wl);
    wl_registry_destroy(registry);
    GdkSeat *seat = gdk_display_get_default_seat(display);
    if (result < 0 || !seat || !notifier) return FALSE;
    struct ext_idle_notification_v1 *watch = ext_idle_notifier_v1_get_idle_notification(
        notifier, timeout_ms, gdk_wayland_seat_get_wl_seat(seat));
    return ext_idle_notification_v1_add_listener(watch, &listener, NULL) == 0;
}

int main(int argc, char **argv) {
    options = rain_preset(0);
    for (int i = 1; i < argc; ++i) {
        const char *arg = argv[i];
        if (!strcmp(arg, "--help")) { fputs(help, stdout); return 0; }
        if (!strcmp(arg, "--red")) options = rain_preset(1);
        else if (!strcmp(arg, "--blue")) options = rain_preset(2);
        else if (mode == WINDOW && !strcmp(arg, "--fullscreen")) mode = FULL;
        else if (mode == WINDOW && !strcmp(arg, "--saver")) mode = ONCE;
        else if (mode == WINDOW && !strcmp(arg, "--idle") && i+1 < argc) {
            guint64 seconds;
            if (!g_ascii_string_to_unsigned(argv[++i], 10, 1, G_MAXUINT32 / 1000,
                                            &seconds, NULL)) goto invalid;
            timeout_ms = seconds * 1000;
            mode = IDLE;
        } else {
            unsigned k = 0;
            while (k < G_N_ELEMENTS(keys) && strcmp(arg, keys[k])) ++k;
            if (k == G_N_ELEMENTS(keys) || ++i == argc || !g_ascii_isdigit(argv[i][0]) ||
                argv[i][1] || argv[i][0] - '0' >= counts[k]) goto invalid;
            set_option(k, argv[i][0] - '0');
        }
    }
    gdk_set_allowed_backends("wayland");
    if (!gtk_init_check(NULL, NULL)) {
        fputs("A native Wayland session is required.\n", stderr);
        return 1;
    }
    if (mode == IDLE) {
        if (!listen_idle()) {
            fputs("No ext-idle-notify seat. Launch --saver from your idle manager.\n", stderr);
            return 1;
        }
    } else {
        if (mode == ONCE) {
            // Observe seat-wide activity even if another surface holds focus.
            timeout_ms = 1;
            listen_idle();
        }
        show();
    }
    gtk_main();
    return 0;
invalid:
    fputs(help, stderr);
    return 2;
}
