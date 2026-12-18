// Bogdy Menu - start screen overlay window.
//
// Fail closed. The window shows only while the game's own pixels match the "press A" screen (see
// startscreen_core.h); it is excluded from screen capture so that check keeps seeing the game under it, and if
// Windows refuses that, nothing is shown at all. A, Enter or a lost focus hide it; A or Enter on it ends the
// feature for the session, and so does the time limit. It never takes input or focus, and touches no game file.
#include "startscreen.h"

#include <xinput.h>

#include "startscreen_core.h"

#include <shlwapi.h>

#include "resource.h"

#pragma comment(lib, "gdiplus.lib")
#pragma comment(lib, "shlwapi.lib")
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")

namespace startscreen {
namespace {
constexpr double kLimitSeconds = 300;
HANDLE g_thread = nullptr, g_done = nullptr;
volatile LONG g_stop = 0;
HMODULE g_self = nullptr;
std::wstring g_version;

std::wstring iniPath() {
    wchar_t p[MAX_PATH] = {};
    GetModuleFileNameW(g_self, p, MAX_PATH);
    std::wstring s = p;
    return s.substr(0, s.find_last_of(L'\\') + 1) + L"BogdyMenu\\startscreen.ini";
}

struct Dib {
    HDC dc = nullptr;
    HBITMAP bmp = nullptr;
    HGDIOBJ old = nullptr;
    uint32_t* px = nullptr;
    int w = 0, h = 0;
    void release() {
        if (dc) { SelectObject(dc, old); DeleteObject(bmp); DeleteDC(dc); }
        dc = nullptr;
        px = nullptr;
        w = h = 0;
    }
    bool size(int nw, int nh) {
        if (dc && nw == w && nh == h) return true;
        release();
        BITMAPINFO bi{};
        bi.bmiHeader = {sizeof(BITMAPINFOHEADER), nw, -nh, 1, 32, BI_RGB};
        void* bits = nullptr;
        dc = CreateCompatibleDC(nullptr);
        bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
        if (!bmp) { DeleteDC(dc); dc = nullptr; return false; }
        old = SelectObject(dc, bmp);
        px = static_cast<uint32_t*>(bits);
        w = nw;
        h = nh;
        return true;
    }
};

struct Find { HWND best = nullptr; long area = 0; HWND skip = nullptr; };
BOOL CALLBACK pick(HWND h, LPARAM lp) {
    Find* f = reinterpret_cast<Find*>(lp);
    DWORD pid = 0;
    GetWindowThreadProcessId(h, &pid);
    RECT rc;
    if (pid == GetCurrentProcessId() && h != f->skip && IsWindowVisible(h) && GetClientRect(h, &rc) &&
        rc.right * rc.bottom > f->area) {
        f->best = h;
        f->area = rc.right * rc.bottom;
    }
    return TRUE;
}

using PadFn = DWORD(WINAPI*)(DWORD, XINPUT_STATE*);
bool confirmDown(PadFn pad) {
    if ((GetAsyncKeyState(VK_RETURN) | GetAsyncKeyState(VK_GAMEPAD_A)) & 0x8000) return true;
    for (DWORD i = 0; pad && i < 4; ++i) {
        XINPUT_STATE s{};
        if (pad(i, &s) == ERROR_SUCCESS && (s.Gamepad.wButtons & XINPUT_GAMEPAD_A)) return true;
    }
    return false;
}

// The official logo, embedded (bogdymenu.rc), its black made transparent. nullptr: a text title instead.
Gdiplus::Bitmap* loadLogo() {
    HRSRC r = FindResourceW(g_self, MAKEINTRESOURCEW(IDR_LOGO_LARGE), MAKEINTRESOURCEW(10));  // RT_RCDATA
    HGLOBAL res = r ? LoadResource(g_self, r) : nullptr;
    const BYTE* data = res ? static_cast<const BYTE*>(LockResource(res)) : nullptr;
    const DWORD size = r ? SizeofResource(g_self, r) : 0;
    if (!data || !size) return nullptr;
    IStream* stream = SHCreateMemStream(data, size);
    if (!stream) return nullptr;
    Gdiplus::Bitmap* png = Gdiplus::Bitmap::FromStream(stream);
    Gdiplus::Bitmap* logo = unmultiplyBlack(png);
    delete png;
    stream->Release();
    return logo;
}

void run() {
    Gdiplus::GdiplusStartupInput input;
    ULONG_PTR token = 0;
    if (Gdiplus::GdiplusStartup(&token, &input, nullptr) != Gdiplus::Ok) return;
    Gdiplus::Bitmap* logo = loadLogo();
    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    HMODULE xi = LoadLibraryExW(L"xinput1_4.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    const PadFn pad = xi ? reinterpret_cast<PadFn>(GetProcAddress(xi, "XInputGetState")) : nullptr;

    WNDCLASSW wc{};
    wc.lpfnWndProc = DefWindowProcW;
    wc.hInstance = g_self;
    wc.lpszClassName = L"BogdyStartScreen";
    RegisterClassW(&wc);
    HWND win = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                               wc.lpszClassName, L"", WS_POPUP, 0, 0, 1, 1, nullptr, nullptr, g_self, nullptr);
    // WDA_EXCLUDEFROMCAPTURE (Windows 10 2004+): without it the detector would see our own picture.
    const bool usable = win && SetWindowDisplayAffinity(win, 0x11);

    Dib shot, back, frame;
    const wchar_t* line = prompt(GetUserDefaultUILanguage());
    const ULONGLONG begin = GetTickCount64();
    ULONGLONG lastLook = 0, lastPaint = 0, shownAt = 0;
    int matches = 0;
    bool shown = false;
    POINT origin{};
    HDC screen = GetDC(nullptr);

    auto hide = [&] {
        if (shown) ShowWindow(win, SW_HIDE);
        shown = false;
        matches = 0;
    };

    while (usable && !g_stop && GetTickCount64() - begin < ULONGLONG(kLimitSeconds * 1000)) {
        MSG m;
        while (PeekMessageW(&m, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&m);
        const ULONGLONG now = GetTickCount64();

        Find f;
        f.skip = win;
        EnumWindows(pick, reinterpret_cast<LPARAM>(&f));
        const bool focused = f.best && GetForegroundWindow() == f.best && !IsIconic(f.best);
        const bool confirm = confirmDown(pad);
        if (shown && focused && confirm) break;  // the player went on: done for this session
        if (!focused || confirm) {
            hide();
        } else if (now - lastLook >= 100) {
            lastLook = now;
            RECT rc;
            POINT at{};
            GetClientRect(f.best, &rc);
            ClientToScreen(f.best, &at);
            const bool match = shot.size(rc.right, rc.bottom) &&
                               BitBlt(shot.dc, 0, 0, rc.right, rc.bottom, screen, at.x, at.y, SRCCOPY) &&
                               (GdiFlush(), looksLikeStartScreen(shot.px, shot.w, shot.h));
            if (!match) {
                hide();
            } else if (!shown && ++matches >= 3) {
                if (back.size(shot.w, shot.h) && frame.size(shot.w, shot.h)) {
                    Gdiplus::Graphics g(back.dc);
                    paintBackground(g, back.w, back.h, g_version.c_str(), logo);
                    origin = at;
                    shownAt = now;
                    lastPaint = 0;
                    shown = true;
                }
            } else if (shown && (at.x != origin.x || at.y != origin.y || shot.w != frame.w || shot.h != frame.h)) {
                hide();
            }
        }

        if (shown && now - lastPaint >= 33) {
            const bool first = lastPaint == 0;
            lastPaint = now;
            const RECT a = promptArea(frame.w, frame.h);
            if (first) BitBlt(frame.dc, 0, 0, frame.w, frame.h, back.dc, 0, 0, SRCCOPY);
            else BitBlt(frame.dc, a.left, a.top, a.right - a.left, a.bottom - a.top, back.dc, a.left, a.top, SRCCOPY);
            {
                Gdiplus::Graphics g(frame.dc);
                g.SetClip(Gdiplus::Rect(a.left, a.top, a.right - a.left, a.bottom - a.top));
                paintPrompt(g, frame.w, frame.h, line, double(now - shownAt) / 1000.0);
            }
            GdiFlush();
            SIZE size{frame.w, frame.h};
            POINT zero{};
            BLENDFUNCTION blend{AC_SRC_OVER, 0, 255, 0};  // opaque: every pixel of the window
            const BOOL ok = UpdateLayeredWindow(win, screen, &origin, &size, frame.dc, &zero, 0, &blend, ULW_OPAQUE);
            if (!ok) hide();
            else if (first) ShowWindow(win, SW_SHOWNOACTIVATE);
        }
        Sleep(15);
    }

    if (win) DestroyWindow(win);
    UnregisterClassW(wc.lpszClassName, g_self);
    ReleaseDC(nullptr, screen);
    shot.release();
    back.release();
    frame.release();
    if (xi) FreeLibrary(xi);
    delete logo;
    Gdiplus::GdiplusShutdown(token);
}

DWORD WINAPI threadMain(LPVOID) {
    run();
    SetEvent(g_done);
    return 0;
}
}  // namespace

void start(HMODULE module) {
    g_self = module;
    const std::wstring ini = iniPath();
    if (GetPrivateProfileIntW(L"StartScreen", L"enabled", 0, ini.c_str()) != 1) return;
    wchar_t v[64] = {};
    GetPrivateProfileStringW(L"StartScreen", L"version", L"V1.5", v, 64, ini.c_str());
    g_version = v;
    g_stop = 0;
    g_done = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    if (g_done) g_thread = CreateThread(nullptr, 0, threadMain, nullptr, 0, nullptr);
}

void stop() {
    if (!g_thread) return;
    InterlockedExchange(&g_stop, 1);
    // Under the loader lock: wait for the thread's own event, never for the thread.
    if (WaitForSingleObject(g_done, 2000) == WAIT_OBJECT_0) Sleep(30);
    CloseHandle(g_thread);
    CloseHandle(g_done);
    g_thread = g_done = nullptr;
}
}  // namespace startscreen
