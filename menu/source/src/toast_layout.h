// Bogdy Menu - toast layout ("Bogdy Noir" cards). Pure: the mod and tools/ui_preview.cpp share it.
// Colours are 0xRRGGBBAA, positions are window pixels.
#pragma once
#include <algorithm>
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

namespace toastlayout {

struct Rect { float x, y, w, h; uint32_t c; };
struct Text { std::string s; float x, top, size; uint32_t c; };  // top: drawText's y, size: px
struct Card { std::vector<Rect> rects; std::vector<Text> texts; Rect icon{}; float height = 0; };  // icon: the logo
// Pixel width of a UTF-8 string at `size` px.
using Measure = std::function<float(const std::string&, float size)>;

inline size_t charLen(const std::string& s, size_t i) {
    size_t n = 1;
    while (i + n < s.size() && (static_cast<unsigned char>(s[i + n]) & 0xC0) == 0x80) ++n;
    return n;
}

// Word wrap by measured width; a word wider than the line is cut between characters.
inline std::vector<std::string> wrap(const std::string& s, float maxW, float size, const Measure& m, size_t maxLines) {
    std::vector<std::string> lines;
    std::string cur;
    size_t i = 0;
    while (i < s.size()) {
        const size_t end = std::min(s.find(' ', i), s.size());
        std::string word = s.substr(i, end - i);
        i = end + 1;
        if (word.empty()) continue;
        const std::string trial = cur.empty() ? word : cur + " " + word;
        if (m(trial, size) <= maxW) { cur = trial; continue; }
        if (!cur.empty()) lines.push_back(cur);
        cur.clear();
        for (size_t k = 0; k < word.size();) {
            const size_t n = charLen(word, k);
            const std::string next = cur + word.substr(k, n);
            if (!cur.empty() && m(next, size) > maxW) { lines.push_back(cur); cur = word.substr(k, n); }
            else cur = next;
            k += n;
        }
    }
    if (!cur.empty()) lines.push_back(cur);
    if (maxLines && lines.size() > maxLines) {
        lines.resize(maxLines);
        std::string& last = lines.back();
        while (!last.empty() && m(last + "...", size) > maxW) {
            size_t k = last.size() - 1;
            while (k && (static_cast<unsigned char>(last[k]) & 0xC0) == 0x80) --k;
            last.resize(k);
        }
        last += "...";
    }
    return lines;
}

// Palette, from the official logo's gold frame (2026-12-08). RGB only: rgba() adds the alpha.
constexpr uint32_t kGold = 0xFF2D95u;
constexpr uint32_t kGoldLight = 0xFF9CCEu;
inline uint32_t rgba(uint32_t rgb, uint32_t a) { return (rgb << 8) | (a & 0xFFu); }

// Card width in window pixels (the mod and the preview place cards with it).
inline float cardWidth(float winW, float winH) { return std::min(480.f * (winH / 1080.f), winW * 0.92f); }

// One card with its top-left at (x, y). `left` is the remaining life 0..1 (the gold line at the bottom).
// A message "headline: detail" gets a bright headline and a muted detail. Onyx card, the logo's gold double
// frame with corner marks, the logo at the left (Card::icon); the text is measured, so it always fits.
inline Card card(const std::string& msg, float x, float y, float winW, float winH, float left, const Measure& m) {
    Card c;
    const float u = winH / 1080.f;
    const float w = cardWidth(winW, winH);
    const float padY = 16.f * u, padR = 22.f * u, iconS = 54.f * u, iconL = 16.f * u;
    const float textL = iconL + iconS + 17.f * u;  // text column, right of the logo
    const float head = 12.5f * u, body = 19.f * u, detail = 16.f * u;
    const float inner = (w - textL - padR) * 0.96f;  // slack: the overlay font may differ by a hair

    std::string title = msg, rest;
    const size_t cut = msg.find(": ");
    if (cut != std::string::npos && cut > 6 && cut + 2 < msg.size()) { title = msg.substr(0, cut); rest = msg.substr(cut + 2); }
    const std::vector<std::string> a = wrap(title, inner, body, m, 4);
    const std::vector<std::string> b = rest.empty() ? std::vector<std::string>() : wrap(rest, inner, detail, m, 5);

    const float lineA = body * 1.36f, lineB = detail * 1.42f, headH = head * 1.6f, gap = 6.f * u;
    const float textH = headH + gap + lineA * float(a.size()) + (b.empty() ? 0.f : gap * 0.7f + lineB * float(b.size()));
    c.height = padY + std::max(textH, iconS) + padY + 3.f * u;
    const float h = c.height, px = std::max(1.f, u);

    for (int i = 3; i >= 1; --i) {  // soft shadow
        const float g = 4.f * u * float(i);
        c.rects.push_back({x - g, y - g + 3.f * u, w + 2 * g, h + 2 * g, 0x00000012u});
    }
    const int bands = 12;
    for (int i = 0; i < bands; ++i) {  // onyx: a warm black, a touch lighter at the top
        const float t = float(i) / float(bands - 1);
        const uint32_t r = uint32_t(20 - 15 * t), g = uint32_t(9 - 6 * t), bl = uint32_t(17 - 12 * t);
        const float y0 = y + h * float(i) / bands, y1 = y + h * float(i + 1) / bands;
        c.rects.push_back({x, y0, w, y1 - y0, (r << 24) | (g << 16) | (bl << 8) | 0xF6u});
    }
    // Outer gold hairline, brighter on top; an inner hairline 4 px in (the logo's double frame).
    c.rects.push_back({x, y, w, px, rgba(kGold, 0xD0)});
    c.rects.push_back({x, y + h - px, w, px, rgba(kGold, 0x80)});
    c.rects.push_back({x, y, px, h, rgba(kGold, 0x90)});
    c.rects.push_back({x + w - px, y, px, h, rgba(kGold, 0x90)});
    const float in = 4.f * u;
    c.rects.push_back({x + in, y + in, w - 2 * in, px, rgba(kGold, 0x38)});
    c.rects.push_back({x + in, y + h - in - px, w - 2 * in, px, rgba(kGold, 0x28)});
    c.rects.push_back({x + in, y + in, px, h - 2 * in, rgba(kGold, 0x30)});
    c.rects.push_back({x + w - in - px, y + in, px, h - 2 * in, rgba(kGold, 0x30)});
    const float k = 14.f * u, t2 = 2.f * px;  // corner marks
    c.rects.push_back({x, y, k, t2, rgba(kGoldLight, 0xFF)});
    c.rects.push_back({x, y, t2, k, rgba(kGoldLight, 0xFF)});
    c.rects.push_back({x + w - k, y, k, t2, rgba(kGoldLight, 0xFF)});
    c.rects.push_back({x + w - t2, y, t2, k, rgba(kGoldLight, 0xFF)});
    c.rects.push_back({x, y + h - t2, k, t2, rgba(kGold, 0xE0)});
    c.rects.push_back({x, y + h - k, t2, k, rgba(kGold, 0xE0)});
    c.rects.push_back({x + w - k, y + h - t2, k, t2, rgba(kGold, 0xE0)});
    c.rects.push_back({x + w - t2, y + h - k, t2, k, rgba(kGold, 0xE0)});
    // Time left: a gold line on the inner frame's bottom.
    const float lx = x + in + px, lw = (w - 2 * in - 2 * px) * std::max(0.f, std::min(1.f, left));
    c.rects.push_back({lx, y + h - in - 3.f * px, lw, 2.f * px, rgba(kGold, 0xE8)});

    // The logo, centred on the text block (top-aligned when the text is tall), and a faint divider.
    const float iy = y + padY + std::max(0.f, (std::min(textH, 2.f * iconS) - iconS) * 0.5f);
    c.icon = {x + iconL, iy, iconS, iconS, 0xFFFFFFFFu};
    c.rects.push_back({x + textL - 9.f * u, y + padY, px, h - 2 * padY - 3.f * u, rgba(kGold, 0x40)});

    float ty = y + padY;
    c.texts.push_back({"B O G D Y   M E N U", x + textL, ty, head, rgba(kGold, 0xFF)});
    ty += headH + gap;
    for (const std::string& l : a) { c.texts.push_back({l, x + textL, ty, body, 0xF6E9F1FFu}); ty += lineA; }
    if (!b.empty()) ty += gap * 0.7f;
    for (const std::string& l : b) { c.texts.push_back({l, x + textL, ty, detail, 0xC39BB0FFu}); ty += lineB; }
    return c;
}

}  // namespace toastlayout
