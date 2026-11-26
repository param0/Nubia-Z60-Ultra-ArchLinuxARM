#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <dirent.h>
#include <time.h>
#include <sys/ioctl.h>
#include <linux/input.h>

static uint64_t now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000ULL + (uint64_t)ts.tv_nsec / 1000000ULL;
}

static int find_touchscreen(char *path, size_t len) {
    DIR *d = opendir("/dev/input");
    if (!d) return -1;
    struct dirent *e;
    while ((e = readdir(d))) {
        if (strncmp(e->d_name, "event", 5) != 0) continue;
        snprintf(path, len, "/dev/input/%s", e->d_name);
        int fd = open(path, O_RDONLY);
        if (fd < 0) continue;
        char name[128] = {0};
        if (ioctl(fd, EVIOCGNAME(sizeof(name)), name) >= 0) {
            if (strstr(name, "Goodix") || strstr(name, "TouchScreen") || strstr(name, "Touchscreen")) {
                closedir(d);
                return fd;
            }
        }
        close(fd);
    }
    closedir(d);
    return -1;
}

/* Query Phoc/Mutter DisplayConfig transform: 1 or 3 = landscape (90/270 deg) */
static bool is_landscape(void) {
    static uint64_t last_check = 0;
    static bool cached = false;
    uint64_t t = now_ms();
    if (t - last_check < 1500) return cached;
    last_check = t;

    FILE *fp = popen("gdbus call --session --dest org.gnome.Mutter.DisplayConfig --object-path /org/gnome/Mutter/DisplayConfig --method org.gnome.Mutter.DisplayConfig.GetCurrentState 2>/dev/null", "r");
    if (!fp) return cached;
    char buf[4096] = {0};
    size_t n = fread(buf, 1, sizeof(buf) - 1, fp);
    pclose(fp);
    if (n == 0) return cached;

    /* Look for logical monitor tuple: "uint32 X, true, [('DSI-1'" */
    char *p = strstr(buf, "true, [('DSI-1'");
    if (p) {
        char *q = p;
        while (q > buf && strncmp(q, "uint32 ", 7) != 0) q--;
        if (strncmp(q, "uint32 ", 7) == 0) {
            int tr = atoi(q + 7);
            cached = (tr == 1 || tr == 3);
        }
    }
    return cached;
}

static bool close_osk_if_visible(void) {
    FILE *fp = popen("gdbus call --session --dest sm.puri.OSK0 --object-path /sm/puri/OSK0 --method org.freedesktop.DBus.Properties.Get sm.puri.OSK0 Visible 2>/dev/null", "r");
    if (!fp) return false;
    char buf[128] = {0};
    (void)fread(buf, 1, sizeof(buf) - 1, fp);
    pclose(fp);
    if (strstr(buf, "true")) {
        (void)system("gdbus call --session --dest sm.puri.OSK0 --object-path /sm/puri/OSK0 --method sm.puri.OSK0.SetVisible false >/dev/null 2>&1");
        return true;
    }
    return false;
}

static void send_back(void) {
    if (close_osk_if_visible())
        return;
    (void)system("wtype -M alt -k Left -m alt >/dev/null 2>&1");
    (void)system("wtype -k XF86Back >/dev/null 2>&1");
}

int main(void) {
    char devpath[128];
    int tfd = -1;
    for (int i = 0; i < 30 && tfd < 0; i++) {
        tfd = find_touchscreen(devpath, sizeof(devpath));
        if (tfd < 0) sleep(1);
    }
    if (tfd < 0) { fprintf(stderr, "No touchscreen found\n"); return 1; }

    struct input_absinfo abs_x = {0}, abs_y = {0};
    ioctl(tfd, EVIOCGABS(ABS_MT_POSITION_X), &abs_x);
    ioctl(tfd, EVIOCGABS(ABS_MT_POSITION_Y), &abs_y);
    int max_x = abs_x.maximum > 0 ? abs_x.maximum : 17855;
    int max_y = abs_y.maximum > 0 ? abs_y.maximum : 39679;

    int edge_x = max_x / 10, min_dx = max_x / 10, max_dy = max_y / 5;
    int edge_y = max_y / 14, min_dy = max_y / 12, max_dx = max_x / 4;

    bool tracking = false, fired = false;
    bool edge_low = false, edge_high = false, land = false;
    int cur_x = -1, cur_y = -1, start_x = -1, start_y = -1;
    int slot = 0;
    uint64_t last_fire = 0;

    struct input_event ev;
    while (read(tfd, &ev, sizeof(ev)) == (ssize_t)sizeof(ev)) {
        if (ev.type == EV_ABS) {
            if (ev.code == ABS_MT_SLOT) {
                slot = ev.value;
            } else if (slot == 0) {
                if (ev.code == ABS_MT_TRACKING_ID) {
                    if (ev.value >= 0) {
                        tracking = true;
                        fired = false;
                        start_x = start_y = -1;
                        edge_low = edge_high = false;
                        land = is_landscape();
                    } else {
                        tracking = false;
                    }
                } else if (ev.code == ABS_MT_POSITION_X) {
                    cur_x = ev.value;
                    if (tracking && start_x < 0) {
                        start_x = cur_x;
                        if (!land) {
                            edge_low  = (start_x <= edge_x);
                            edge_high = (start_x >= max_x - edge_x);
                        }
                    }
                } else if (ev.code == ABS_MT_POSITION_Y) {
                    cur_y = ev.value;
                    if (tracking && start_y < 0) {
                        start_y = cur_y;
                        if (land) {
                            edge_low  = (start_y <= edge_y);
                            edge_high = (start_y >= max_y - edge_y);
                        }
                    }
                }
            }
        } else if (ev.type == EV_SYN && ev.code == SYN_REPORT) {
            if (tracking && !fired && start_x >= 0 && start_y >= 0 && (edge_low || edge_high)) {
                int dx = cur_x - start_x;
                int dy = cur_y - start_y;
                uint64_t t = now_ms();
                bool trigger = false;
                if (!land) {
                    trigger = (abs(dy) < max_dy) &&
                              ((edge_low && dx >= min_dx) || (edge_high && -dx >= min_dx));
                } else {
                    trigger = (abs(dx) < max_dx) &&
                              ((edge_low && dy >= min_dy) || (edge_high && -dy >= min_dy));
                }
                if (trigger && (t - last_fire) > 450) {
                    send_back();
                    fired = true;
                    last_fire = t;
                }
            }
        }
    }
    return 0;
}
