// Bogdy Menu - Cinema Camera maths (no game): a smooth path through the marked camera points.
#pragma once
#include <algorithm>
#include <cmath>
#include <vector>

namespace cinemath {

struct Pose {
    float x = 0, y = 0, z = 0;
    float yaw = 0, pitch = 0;  // degrees
    float fov = 60;
};

// Catmull-Rom: passes through b (t = 0) and c (t = 1).
inline float spline(float a, float b, float c, float d, float t) {
    const float t2 = t * t, t3 = t2 * t;
    return 0.5f * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t2 + (3 * b - a - 3 * c + d) * t3);
}

// The angle equal to `a` that is nearest to `ref`, so the camera turns the short way.
inline float nearAngle(float ref, float a) {
    while (a - ref > 180.f) a -= 360.f;
    while (a - ref < -180.f) a += 360.f;
    return a;
}

// progress 0..1 over the whole path, eased in and out.
inline Pose sample(const std::vector<Pose>& p, float progress) {
    if (p.empty()) return Pose{};
    if (p.size() == 1) return p[0];
    const float k = std::max(0.f, std::min(1.f, progress));
    const float u = k * k * (3.f - 2.f * k) * float(p.size() - 1);
    const int last = int(p.size()) - 1;
    const int i = std::min(int(u), last - 1);
    const float t = u - float(i);
    const Pose& b = p[size_t(i)];
    const Pose& c = p[size_t(i + 1)];
    const Pose& a = p[size_t(std::max(0, i - 1))];
    const Pose& d = p[size_t(std::min(last, i + 2))];
    Pose o;
    o.x = spline(a.x, b.x, c.x, d.x, t);
    o.y = spline(a.y, b.y, c.y, d.y, t);
    o.z = spline(a.z, b.z, c.z, d.z, t);
    const float y1 = b.yaw, y0 = nearAngle(y1, a.yaw), y2 = nearAngle(y1, c.yaw), y3 = nearAngle(y2, d.yaw);
    o.yaw = nearAngle(0.f, spline(y0, y1, y2, y3, t));
    o.pitch = std::max(-89.f, std::min(89.f, spline(a.pitch, b.pitch, c.pitch, d.pitch, t)));
    o.fov = std::max(10.f, std::min(120.f, spline(a.fov, b.fov, c.fov, d.fov, t)));
    return o;
}

}  // namespace cinemath
