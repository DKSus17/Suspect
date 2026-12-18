// Bogdy Menu - corner notifications: up to four "Bogdy Noir" cards, top right. Text is measured with GDI
// (ViceHook draws with Segoe UI), wrapped and padded by toast_layout.h.
#include "toast.h"

#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <main.h>

#include <algorithm>
#include <string>
#include <vector>

#include "resource.h"
#include "toast_layout.h"

extern "C" IMAGE_DOS_HEADER __ImageBase;

namespace toast {
namespace {
struct Note { std::string text; float life, left; };
SRWLOCK g_lock = SRWLOCK_INIT;
std::vector<Note> g_notes;

// The logo for the card: ViceHook's createTexture wants a file, so the embedded PNG is written once to
// BogdyMenu\logo-toast.png beside the .asi (or %TEMP% when that folder is read-only). -1: no icon.
int logoTexture() {
    static int tex = -2;
    if (tex != -2) return tex;
    tex = -1;
    HMODULE self = reinterpret_cast<HMODULE>(&__ImageBase);
    HRSRC r = FindResourceW(self, MAKEINTRESOURCEW(IDR_LOGO_SMALL), MAKEINTRESOURCEW(10));  // RT_RCDATA
    HGLOBAL g = r ? LoadResource(self, r) : nullptr;
    const void* data = g ? LockResource(g) : nullptr;
    const DWORD size = r ? SizeofResource(self, r) : 0;
    if (!data || !size) return tex;
    wchar_t p[MAX_PATH] = {};
    const DWORD n = GetModuleFileNameW(self, p, MAX_PATH);
    std::wstring dir = (n && n < MAX_PATH) ? std::wstring(p, n) : std::wstring();
    dir = dir.substr(0, dir.find_last_of(L"\\/") + 1) + L"BogdyMenu\\";
    wchar_t tmp[MAX_PATH] = {};
    GetTempPathW(MAX_PATH, tmp);
    for (const std::wstring& file : {dir + L"logo-toast.png", std::wstring(tmp) + L"BogdyMenu-logo-toast.png"}) {
        WIN32_FILE_ATTRIBUTE_DATA a{};
        bool ok = GetFileAttributesExW(file.c_str(), GetFileExInfoStandard, &a) && a.nFileSizeHigh == 0 && a.nFileSizeLow == size;
        if (!ok) {
            HANDLE h = CreateFileW(file.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
            if (h == INVALID_HANDLE_VALUE) continue;
            DWORD written = 0;
            ok = WriteFile(h, data, size, &written, nullptr) && written == size;
            CloseHandle(h);
        }
        if (!ok) continue;
        char u8[MAX_PATH * 3] = {};
        if (WideCharToMultiByte(CP_UTF8, 0, file.c_str(), -1, u8, sizeof u8, nullptr, nullptr) > 0) tex = createTexture(u8);
        if (tex >= 0) break;
    }
    return tex;
}

float measure(const std::string& s, float size) {
    static HDC dc = CreateCompatibleDC(nullptr);
    static HFONT font = nullptr;
    static int fontPx = 0;
    const int px = std::max(1, int(size + 0.5f));
    if (px != fontPx) {
        HFONT f = CreateFontW(-px, 0, 0, 0, FW_SEMIBOLD, FALSE, FALSE, FALSE, DEFAULT_CHARSET, OUT_TT_PRECIS,
                              CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, DEFAULT_PITCH, L"Segoe UI Semibold");
        if (f) {
            SelectObject(dc, f);
            if (font) DeleteObject(font);
            font = f;
            fontPx = px;
        }
    }
    wchar_t w[600];
    const int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), int(s.size()), w, 600);
    SIZE out{};
    if (n > 0 && GetTextExtentPoint32W(dc, w, n, &out)) return float(out.cx);
    return float(s.size()) * size * 0.56f;
}

void windowSize(float* w, float* h) {
    static float sw = 1920.f, sh = 1080.f;
    HWND fg = GetForegroundWindow();
    DWORD pid = 0;
    if (fg) GetWindowThreadProcessId(fg, &pid);
    RECT rc;
    if (fg && pid == GetCurrentProcessId() && GetClientRect(fg, &rc) && rc.right > 64 && rc.bottom > 64) {
        sw = float(rc.right);
        sh = float(rc.bottom);
    }
    *w = sw;
    *h = sh;
}

uint32_t fade(uint32_t c, float a) { return (c & 0xFFFFFF00u) | uint32_t(float(c & 0xFFu) * a + 0.5f); }
}  // namespace

void push(const char* utf8) {
    if (!utf8 || !*utf8) return;
    std::string s = utf8;
    const float life = std::min(10.f, 4.f + float(s.size()) * 0.035f);
    AcquireSRWLockExclusive(&g_lock);
    if (g_notes.size() >= 4) g_notes.erase(g_notes.begin());
    g_notes.push_back({std::move(s), life, life});
    ReleaseSRWLockExclusive(&g_lock);
}

void draw(float dt) {
    AcquireSRWLockExclusive(&g_lock);
    for (Note& n : g_notes) n.left -= dt;  // dt is clamped, so a loading hitch does not eat a card
    g_notes.erase(std::remove_if(g_notes.begin(), g_notes.end(), [](const Note& n) { return n.left <= 0.f; }), g_notes.end());
    const std::vector<Note> notes = g_notes;
    ReleaseSRWLockExclusive(&g_lock);
    if (notes.empty()) return;

    float winW, winH;
    windowSize(&winW, &winH);
    const float u = winH / 1080.f, width = toastlayout::cardWidth(winW, winH);
    const int logo = logoTexture();
    float y = 28.f * u;
    for (const Note& n : notes) {
        const float in = std::min(1.f, (n.life - n.left) / 0.22f), out = std::min(1.f, n.left / 0.35f);
        const float a = std::max(0.f, std::min(in, out));
        const float x = winW - width - 28.f * u + (1.f - std::min(1.f, in)) * 24.f * u;
        const toastlayout::Card c = toastlayout::card(n.text, x, y, winW, winH, n.left / n.life, measure);
        for (const auto& r : c.rects) {
            const uint32_t col = fade(r.c, a);
            if (col & 0xFFu) drawRect(r.x / winW, r.y / winH, r.w / winW, r.h / winH, col);
        }
        if (logo >= 0 && a > 0.f) drawImage(logo, c.icon.x / winW, c.icon.y / winH, c.icon.w / winW, c.icon.h / winH, a);
        for (const auto& t : c.texts) {
            const uint32_t col = fade(t.c, a);
            if (col & 0xFFu) drawText(t.s.c_str(), t.x / winW, t.top / winH, t.size / winH, col, 0);
        }
        y += c.height + 12.f * u;
    }
}
}  // namespace toast
