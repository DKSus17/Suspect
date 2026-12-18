// Bogdy Menu - start screen overlay, the parts without a window: texts, the screen detector and the painting.
// Shared by startscreen.cpp and tools/ui_preview.cpp.
#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <objidl.h>

#include <algorithm>
using std::max;
using std::min;
#include <gdiplus.h>

#include <cstdint>
#include <cstdlib>
#include <string>

namespace startscreen {

inline const wchar_t* prompt(LANGID id) {
    switch (PRIMARYLANGID(id)) {
    case LANG_SPANISH: return L"Pulsa A para jugar";
    case LANG_FRENCH: return L"Appuyez sur A pour jouer";
    case LANG_GERMAN: return L"Drücke A, um zu spielen";
    case LANG_ITALIAN: return L"Premi A per giocare";
    case LANG_PORTUGUESE:
        return SUBLANGID(id) == SUBLANG_PORTUGUESE_BRAZILIAN ? L"Pressione A para jogar" : L"Prima A para jogar";
    default: return L"Press A to play";
    }
}

// The game's "press A" screen, from its own pixels (32-bit BGRA, top-down, client size). All of:
//  1. everything above the prompts is one flat colour, RGB 32 32 44;
//  2. the bottom-right prompt strip holds a believable amount of white text;
//  3. the round white A button sits at the far right.
// Anything else (art, fades, menus, another aspect ratio, HDR tone mapping) says no: fail closed.
inline bool looksLikeStartScreen(const uint32_t* px, int w, int h) {
    if (!px || w < 640 || h < 360) return false;
    auto at = [&](float fx, float fy) { return px[size_t(int(fy * (h - 1))) * w + int(fx * (w - 1))]; };
    for (int j = 0; j < 12; ++j)
        for (int i = 0; i < 20; ++i) {
            const uint32_t p = at(0.01f + 0.98f * i / 19.f, 0.01f + 0.88f * j / 11.f);
            const int r = (p >> 16) & 255, g = (p >> 8) & 255, b = p & 255;
            if (abs(r - 32) > 3 || abs(g - 32) > 3 || abs(b - 44) > 3) return false;
        }
    auto white = [&](float x0, float x1, float y0, float y1) {
        int n = 0, all = 0;
        for (int y = int(y0 * h); y < int(y1 * h); ++y)
            for (int x = int(x0 * w); x < int(x1 * w); ++x, ++all) {
                const uint32_t p = px[size_t(y) * w + x];
                if (((p >> 16) & 255) > 220 && ((p >> 8) & 255) > 220 && (p & 255) > 220) ++n;
            }
        return all ? float(n) / float(all) : 0.f;
    };
    const float strip = white(0.785f, 0.983f, 0.946f, 0.976f);
    const float button = white(0.9655f, 0.9790f, 0.949f, 0.973f);
    return strip > 0.10f && strip < 0.45f && button > 0.35f && button < 0.90f;
}

inline void centred(Gdiplus::Graphics& g, const wchar_t* s, const wchar_t* face, float size, int style, Gdiplus::Color c,
                    float cx, float cy, float track, float maxW) {
    using namespace Gdiplus;
    FontFamily wanted(face), fallback(L"Segoe UI");
    const FontFamily* fam = wanted.IsAvailable() ? &wanted : &fallback;
    const StringFormat* fmt = StringFormat::GenericTypographic();
    for (;;) {  // letter by letter for the tracking; shrink until it fits
        Font font(fam, size, style, UnitPixel);
        StringFormat f(fmt);
        f.SetFormatFlags(f.GetFormatFlags() | StringFormatFlagsMeasureTrailingSpaces);
        const size_t n = wcslen(s);
        float total = 0;
        if (track > 0) {
            for (size_t i = 0; i < n; ++i) {
                RectF b;
                g.MeasureString(s + i, 1, &font, PointF(0, 0), &f, &b);
                total += b.Width + (i + 1 < n ? track * size : 0);
            }
        } else {
            RectF b;
            g.MeasureString(s, -1, &font, PointF(0, 0), &f, &b);
            total = b.Width;
        }
        if (total > maxW && size > 8) { size *= 0.95f; continue; }
        SolidBrush brush(c);
        float x = cx - total / 2;
        const float y = cy - font.GetHeight(&g) / 2;
        if (track <= 0) { g.DrawString(s, -1, &font, PointF(x, y), &f, &brush); return; }
        for (size_t i = 0; i < n; ++i) {
            RectF b;
            g.MeasureString(s + i, 1, &font, PointF(0, 0), &f, &b);
            g.DrawString(s + i, 1, &font, PointF(x, y), &f, &brush);
            x += b.Width + track * size;
        }
        return;
    }
}

inline void glow(Gdiplus::Graphics& g, float cx, float cy, float rx, float ry, int alpha) {
    using namespace Gdiplus;
    GraphicsPath path;
    path.AddEllipse(cx - rx, cy - ry, rx * 2, ry * 2);
    PathGradientBrush brush(&path);
    brush.SetCenterColor(Color(BYTE(alpha), 255, 45, 149));
    Color edge(0, 255, 45, 149);
    int count = 1;
    brush.SetSurroundColors(&edge, &count);
    brush.SetCenterPoint(PointF(cx, cy));
    g.FillPath(&brush, &path);
}

// The official logo is drawn on black. Turn that black into transparency ("unmultiply"): alpha = the brightest
// channel, colour divided by it, so the logo sits on any dark background (and on the gold glow) without a box.
// Returns a new 32bpp ARGB bitmap, or nullptr.
inline Gdiplus::Bitmap* unmultiplyBlack(Gdiplus::Bitmap* src) {
    using namespace Gdiplus;
    if (!src || src->GetLastStatus() != Ok) return nullptr;
    const int w = int(src->GetWidth()), h = int(src->GetHeight());
    Bitmap* out = src->Clone(0, 0, w, h, PixelFormat32bppARGB);
    if (!out || out->GetLastStatus() != Ok) { delete out; return nullptr; }
    const Rect all(0, 0, w, h);
    BitmapData d;
    if (out->LockBits(&all, ImageLockModeRead | ImageLockModeWrite, PixelFormat32bppARGB, &d) != Ok) { delete out; return nullptr; }
    for (int y = 0; y < h; ++y) {
        uint32_t* row = reinterpret_cast<uint32_t*>(static_cast<uint8_t*>(d.Scan0) + size_t(y) * d.Stride);
        for (int x = 0; x < w; ++x) {
            const uint32_t p = row[x];
            const int r = (p >> 16) & 255, g = (p >> 8) & 255, b = p & 255, a0 = p >> 24;
            int a = max(r, max(g, b));
            a = a < 6 ? 0 : min(255, (a - 6) * 255 / 249);  // the logo's near-black is clean black
            if (!a) { row[x] = 0; continue; }
            const int rr = min(255, r * 255 / max(a, 1)), gg = min(255, g * 255 / max(a, 1)), bb = min(255, b * 255 / max(a, 1));
            row[x] = (uint32_t(a * a0 / 255) << 24) | (uint32_t(rr) << 16) | (uint32_t(gg) << 8) | uint32_t(bb);
        }
    }
    out->UnlockBits(&d);
    return out;
}

// The logo's gold (its frame: RGB 242 188 72; highlight 255 228 156).
inline Gdiplus::Color gold(BYTE a = 255) { return Gdiplus::Color(a, 255, 45, 149); }
inline Gdiplus::Color goldLight(BYTE a = 255) { return Gdiplus::Color(a, 255, 170, 214); }

inline void goldGlow(Gdiplus::Graphics& g, float cx, float cy, float rx, float ry, int alpha) {
    using namespace Gdiplus;
    GraphicsPath path;
    path.AddEllipse(cx - rx, cy - ry, rx * 2, ry * 2);
    PathGradientBrush brush(&path);
    brush.SetCenterColor(Color(BYTE(alpha), 255, 60, 160));
    Color edge(0, 255, 60, 160);
    int count = 1;
    brush.SetSurroundColors(&edge, &count);
    brush.SetCenterPoint(PointF(cx, cy));
    g.FillPath(&brush, &path);
}

// A horizontal gold rule that fades out at both ends, with a small diamond in the middle (the logo's shape).
inline void goldRule(Gdiplus::Graphics& g, float cx, float y, float half, float u, bool diamond) {
    using namespace Gdiplus;
    LinearGradientBrush rule(PointF(cx - half - 1, 0), PointF(cx + half + 1, 0), gold(0), gold(0));
    const Color stops[3] = {gold(0), gold(230), gold(0)};
    const REAL where[3] = {0.f, 0.5f, 1.f};
    rule.SetInterpolationColors(stops, where, 3);
    g.FillRectangle(&rule, cx - half, y - max(1.f, u) / 2, half * 2, max(1.f, u * 1.4f));
    if (!diamond) return;
    const float d = 6.f * u;
    const PointF pts[4] = {PointF(cx, y - d), PointF(cx + d, y), PointF(cx, y + d), PointF(cx - d, y)};
    SolidBrush fill(Color(255, 0, 0, 0));
    g.FillPolygon(&fill, pts, 4);
    Pen pen(goldLight(), max(1.f, 1.4f * u));
    g.DrawPolygon(&pen, pts, 4);
}

// The art-deco frame: a double gold hairline inset from the window edges, diamonds at the corners.
inline void goldFrame(Gdiplus::Graphics& g, int w, int h, float u) {
    using namespace Gdiplus;
    const float a = 30.f * u, b = 38.f * u;
    Pen outer(gold(150), max(1.f, 1.3f * u)), inner(gold(60), max(1.f, u));
    g.DrawRectangle(&outer, a, a, w - 2 * a, h - 2 * a);
    g.DrawRectangle(&inner, b, b, w - 2 * b, h - 2 * b);
    const float d = 7.f * u;
    SolidBrush fill(goldLight(235));
    for (int i = 0; i < 4; ++i) {
        const float x = (i & 1) ? w - a : a, y = (i & 2) ? h - a : a;
        const PointF pts[4] = {PointF(x, y - d), PointF(x + d, y), PointF(x, y + d), PointF(x - d, y)};
        g.FillPolygon(&fill, pts, 4);
    }
}

// Logo placement: centre and side, in window pixels.
inline float logoSide(int w, int h) { return min(h * 0.50f, w * 0.40f); }
inline float logoCentreY(int h) { return h * 0.365f; }

// Everything that does not move: onyx background, gold frame, glow, the logo, edition, version. Opaque.
// `logo`: from unmultiplyBlack (nullptr: a text title instead).
inline void paintBackground(Gdiplus::Graphics& g, int w, int h, const wchar_t* version, Gdiplus::Image* logo) {
    using namespace Gdiplus;
    g.SetSmoothingMode(SmoothingModeAntiAlias);
    g.SetTextRenderingHint(TextRenderingHintAntiAliasGridFit);
    g.SetInterpolationMode(InterpolationModeHighQualityBicubic);
    g.SetPixelOffsetMode(PixelOffsetModeHalf);
    LinearGradientBrush bg(Point(0, 0), Point(0, h), Color(255, 14, 5, 11), Color(255, 2, 2, 2));
    bg.SetWrapMode(WrapModeTileFlipXY);  // no light seam on the first row
    g.FillRectangle(&bg, 0, 0, w, h);
    const float u = h / 1080.f, cx = w / 2.f, ly = logoCentreY(h), side = logoSide(w, h);
    goldGlow(g, cx, ly, side * 0.62f, side * 0.62f, 34);   // warm halo behind the logo
    goldGlow(g, cx, h * 1.05f, w * 0.42f, h * 0.20f, 22);  // and a low light on the floor
    goldFrame(g, w, h, u);

    if (logo) {
        g.DrawImage(logo, RectF(cx - side / 2, ly - side / 2, side, side));
    } else {
        centred(g, L"BOGDY", L"Bahnschrift", 132 * u, FontStyleBold, goldLight(), cx, ly, 0.14f, w * 0.86f);
    }
    const float below = ly + side / 2;
    goldRule(g, cx, below + 34 * u, 300 * u, u, true);
    centred(g, L"AMD PORT  ·  PC EDITION", L"Segoe UI Light", 28 * u, FontStyleRegular, Color(255, 244, 222, 235), cx,
            below + 78 * u, 0.30f, w * 0.80f);
    centred(g, version, L"Segoe UI Semibold", 16 * u, FontStyleRegular, gold(200), cx, h - 70 * u, 0.32f, w * 0.6f);
}

// The pulsing line between two short gold rules. t: seconds.
inline float promptY(int h) { return h * 0.835f; }
inline RECT promptArea(int w, int h) {
    const float y = promptY(h), u = h / 1080.f;
    return RECT{w / 8, int(y - 52 * u), w - w / 8, int(y + 52 * u)};
}
inline void paintPrompt(Gdiplus::Graphics& g, int w, int h, const wchar_t* text, double t) {
    using namespace Gdiplus;
    g.SetSmoothingMode(SmoothingModeAntiAlias);
    g.SetTextRenderingHint(TextRenderingHintAntiAliasGridFit);
    double phase = t / 2.6;
    phase -= double(long long(phase));
    const double tri = phase < 0.5 ? phase * 2 : 2 - phase * 2;
    const double e = tri * tri * (3 - 2 * tri);  // smooth in and out
    const float u = h / 1080.f, y = promptY(h), cx = w / 2.f;
    goldGlow(g, cx, y, 330 * u, 44 * u, int(8 + 22 * e));
    // Measure the text once to place the side rules just outside it.
    FontFamily wanted(L"Segoe UI Light"), fallback(L"Segoe UI");
    Font font(wanted.IsAvailable() ? &wanted : &fallback, 38 * u, FontStyleRegular, UnitPixel);
    RectF box;
    g.MeasureString(text, -1, &font, PointF(0, 0), StringFormat::GenericTypographic(), &box);
    const float half = min(box.Width, w * 0.62f) / 2 + 34 * u, len = 90 * u;
    const BYTE ra = BYTE(110 + 120 * e);
    for (int s = -1; s <= 1; s += 2) {
        const float x0 = s < 0 ? cx - half - len : cx + half;
        LinearGradientBrush rule(PointF(x0 - 1, 0), PointF(x0 + len + 1, 0), s < 0 ? gold(0) : gold(ra), s < 0 ? gold(ra) : gold(0));
        g.FillRectangle(&rule, x0, y - max(1.f, u) / 2, len, max(1.f, u * 1.4f));
    }
    centred(g, text, L"Segoe UI Light", 38 * u, FontStyleRegular, Color(BYTE(140 + 115 * e), 250, 232, 242), cx, y, 0.f,
            w * 0.62f);
}

}  // namespace startscreen
