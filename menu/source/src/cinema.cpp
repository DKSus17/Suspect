// Bogdy Menu - Cinema Camera: mark points with the freecam, then fly smoothly through them.
// Costs nothing while it isn't playing.
#include "menu.h"

namespace cinema {
namespace {
std::vector<cinemath::Pose> g_points;
bool g_playing = false, g_loop = false;
float g_seconds = 5.0f, g_progress = 0.f;
constexpr size_t kMaxPoints = 32;
}  // namespace

int points() { return int(g_points.size()); }
bool playing() { return g_playing; }

void stop() {
    if (!g_playing) return;
    g_playing = false;
    freecam::release();
}

void addPoint() {
    cinemath::Pose p;
    if (g_playing) return util::notify("Stop the camera first");
    if (!freecam::pose(&p)) return util::notify("Turn on Detached Freecam first (script camera)");
    if (g_points.size() >= kMaxPoints) return util::notify("The path is full (%d points)", int(kMaxPoints));
    g_points.push_back(p);
    util::notify("Camera point %d marked", int(g_points.size()));
}

void play() {
    cinemath::Pose p;
    if (g_points.size() < 2) return util::notify("Mark at least 2 camera points");
    if (!freecam::pose(&p)) return util::notify("Turn on Detached Freecam first (script camera)");
    g_progress = 0.f;
    g_playing = true;
    ui::close();
}

void clear() {
    stop();
    g_points.clear();
    util::notify("Camera points cleared");
}

void tick(float dt) {
    if (!g_playing) return;
    cinemath::Pose now;
    if (!freecam::pose(&now) || g_points.size() < 2) return stop();  // freecam was switched off
    const float total = g_seconds * float(g_points.size() - 1);
    g_progress += dt / total;
    if (g_progress >= 1.f) {
        if (g_loop) g_progress = 0.f;
        else {
            freecam::drive(g_points.back());
            return stop();
        }
    }
    freecam::drive(cinemath::sample(g_points, g_progress));
}

int buildMenu() {
    const int id = ui::create("Cinema Camera", "cinema");
    ui::get(id)
        .toggle("Detached Freecam", freecam::wantFlag(), "Turn this on, fly to a shot and mark it. WASD move, mouse look, Z/X zoom.")
        .noSave()
        .action("Mark Camera Point", "Saves where the camera is, where it looks and its zoom.", [] { addPoint(); })
        .val([] { return util::fmt("%d", points()); })
        .action("Play Camera Path", "Flies through the points. Needs 2 or more.", [] { play(); })
        .action("Stop Camera Path", "Stops the flight; you keep the freecam.", [] { stop(); })
        .real("Seconds Per Point", &g_seconds, 1.f, 20.f, 0.5f, "%.1f s", "Time to travel from one point to the next.")
        .toggle("Loop Camera Path", &g_loop, "Start again when the last point is reached.")
        .action("Clear Camera Points", "Forgets every point. Points are not saved between sessions.", [] { clear(); });
    return id;
}
}  // namespace cinema
