// Bogdy Menu - by ByBogdy: the VIctory-AMD engine handshake, the Bogdy page, favourites and search across every menu.
// An engine file: it only uses the menu engine and Windows, never a native.
#include "core.h"

#include "bogdy.h"

#ifdef _WIN32
#pragma comment(lib, "version.lib")
#endif

namespace settingsm { void save(); }

// ---------------------------------------------------------------------------------------------
//  Engine handshake
// ---------------------------------------------------------------------------------------------
namespace bogdy {
namespace {
typedef int (*EngineMenuOpenFn)();
typedef void (*MenuHoldFn)(uint32_t);
EngineMenuOpenFn g_engineOpen = nullptr;
MenuHoldFn g_hold = nullptr;
bool g_looked = false, g_held = false;
void lookUp() {
    if (g_looked) return;
    g_looked = true;
    if (HMODULE host = GetModuleHandleW(nullptr)) {
        g_engineOpen = reinterpret_cast<EngineMenuOpenFn>(GetProcAddress(host, "bogdy_engine_menu_open"));
        g_hold = reinterpret_cast<MenuHoldFn>(GetProcAddress(host, "bogdy_menu_hold"));
    }
    util::log("engine handshake: menu-open flag %s, input hold %s", g_engineOpen ? "found" : "not exported",
              g_hold ? "found" : "not exported");
}
}  // namespace

void keepOverlayAbove(double now) {
    static double next = 0;
    if (now < next) return;
    next = now + 0.5;
    const HWND overlay = FindWindowW(L"ViceHookOverlay", nullptr);
    if (!overlay) return;
    DWORD pid = 0;
    GetWindowThreadProcessId(overlay, &pid);
    const HWND game = GetWindow(overlay, GW_OWNER);
    if (pid != GetCurrentProcessId() || !game || GetForegroundWindow() != game) return;
    for (HWND above = GetWindow(game, GW_HWNDPREV); above; above = GetWindow(above, GW_HWNDPREV))
        if (above == overlay) return;  // already over the game
    // Posted: the overlay belongs to another thread, which the game's script thread must not wait for.
    SetWindowPos(overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS);
}

bool engineMenuOpen() {
    lookUp();
    return g_engineOpen && g_engineOpen() != 0;
}

void holdInput(bool menuOpen) {
    lookUp();
    if (!g_hold) return;
    if (menuOpen) {
        // d-pad, A, B, RB (the menu's own buttons) and the keyboard navigation keys
        g_hold(0x000Fu | 0x1000u | 0x2000u | 0x0200u | kHoldKeyboard);
        g_held = true;
    } else if (g_held) {
        g_hold(0);
        g_held = false;
    }
}

std::string engineVersion() {
#ifdef _WIN32
    wchar_t path[MAX_PATH] = {};
    GetModuleFileNameW(nullptr, path, MAX_PATH);
    DWORD dummy = 0;
    const DWORD size = GetFileVersionInfoSizeW(path, &dummy);
    if (!size) return "";
    std::vector<uint8_t> data(size);
    if (!GetFileVersionInfoW(path, 0, size, data.data())) return "";
    VS_FIXEDFILEINFO* fi = nullptr;
    UINT len = 0;
    if (!VerQueryValueW(data.data(), L"\\", reinterpret_cast<void**>(&fi), &len) || !fi) return "";
    return util::fmt("%u.%u.%u", HIWORD(fi->dwProductVersionMS), LOWORD(fi->dwProductVersionMS), HIWORD(fi->dwProductVersionLS));
#else
    return "";
#endif
}

// ---------------------------------------------------------------------------------------------
//  Favourites: "menu title|row label" lines in BogdyMenu\favourites.txt
// ---------------------------------------------------------------------------------------------
namespace {
std::vector<std::pair<std::string, std::string>> g_pins;
int g_favMenu = -1, g_searchMenu = -1;
std::string g_query;
std::wstring favPath() { return util::dataDir() + L"favourites.txt"; }

void saveFavourites() {
    std::string out = "# Bogdy Menu favourites: menu title|row label (Tab on a row pins or unpins it)\n";
    for (const auto& p : g_pins) out += p.first + "|" + p.second + "\n";
    util::writeFile(favPath(), out);
}

// The live row behind a pin or a search hit: its menu and index, found by title and label.
bool findRow(const std::string& title, const std::string& label, int* menu, size_t* row) {
    for (int id = 0; id < ui::menuCount(); ++id) {
        if (id == g_favMenu || id == g_searchMenu) continue;
        const ui::Menu& m = ui::get(id);
        if (m.title != title) continue;
        for (size_t i = 0; i < m.items.size(); ++i)
            if (m.items[i].label == label || m.items[i].key == label) { *menu = id; *row = i; return true; }
    }
    return false;
}

void addCopy(ui::Menu& into, int menu, size_t row) {
    into.items.push_back(ui::get(menu).items[row]);
    into.items.back().origin = ui::get(menu).title;
}
}  // namespace

void loadFavourites() {
    g_pins.clear();
    for (const std::string& line : util::readLines(favPath())) {
        const std::string l = util::trim(line);
        if (l.empty() || l[0] == '#') continue;
        const size_t bar = l.find('|');
        if (bar == std::string::npos) continue;
        std::string title = l.substr(0, bar), label = l.substr(bar + 1);  // pages renamed since 0.x
        if (title == "Vehicle Options") title = "Vehicle";
        else if (title == "Menu Settings") title = "Settings";
        else if (title == "Phone Remote") title = "Remote Menu";
        else if (title == "Player" && (label == "Never Wanted" || label == "Clear Wanted Level")) title = "Wanted Level";
        if (label == "Phone Remote On") label = "Remote Menu On";
        g_pins.emplace_back(title, i18n::tr(label));  // rows carry translated labels
    }
}

bool pinned(const std::string& title, const std::string& label) {
    for (const auto& p : g_pins)
        if (p.first == title && p.second == label) return true;
    return false;
}

void togglePin(const std::string& title, const std::string& label) {
    if (title.empty() || label.empty()) return;
    for (size_t i = 0; i < g_pins.size(); ++i)
        if (g_pins[i].first == title && g_pins[i].second == label) {
            g_pins.erase(g_pins.begin() + long(i));
            saveFavourites();
            util::notify("Removed from Favourites: %s", i18n::tr(label).c_str());
            if (ui::currentMenu() == g_favMenu) ui::refresh();
            return;
        }
    g_pins.emplace_back(title, i18n::tr(label));  // rows carry translated labels
    saveFavourites();
    util::notify("Pinned to Favourites: %s", i18n::tr(label).c_str());
}

int favouritesMenu() { return g_favMenu; }
int searchMenu() { return g_searchMenu; }

void startSearch() {
    ui::textInput(i18n::tr("Search every menu:"), g_query, [](const std::string& q) {
        g_query = util::trim(q);
        if (g_query.empty()) return;
        ui::push(g_searchMenu);
    });
}

// ---------------------------------------------------------------------------------------------
//  The Bogdy page
// ---------------------------------------------------------------------------------------------
int buildMenu() {
    const int page = ui::create("Bogdy Menu", "bogdy");
    g_favMenu = ui::create("Favourites", "favourites");
    g_searchMenu = ui::create("Search Results", "search");
    loadFavourites();

    ui::get(page)
        .info("Bogdy Menu", "By ByBogdy. Story mode only.", [] { return std::string("v" MENU_VERSION_STRING); })
        .info("Engine", "The emulator the game runs in, and its version when the program has one.", [] {
            const std::string v = engineVersion();
            return std::string(ui::layerName()) + (v.empty() ? "" : " " + v);
        })
        .link("Favourites", g_favMenu, "Rows you pinned with Tab, from any page.")
        .action("Search Every Menu...", "Type part of a row's name: every page is searched.", [] { startSearch(); })
        .info("Licences", "Licences and credits: the NOTICE file in the licenses folder of the zip.")
        .info("Offline Only", "Story mode only. Bogdy Menu never touches online play.");

    ui::get(g_favMenu).remember = false;
    ui::get(g_favMenu).rebuild = [](ui::Menu& m) {
        for (const auto& p : g_pins) {
            int menu = -1;
            size_t row = 0;
            if (findRow(p.first, p.second, &menu, &row)) addCopy(m, menu, row);
            else {
                m.info(p.second, "Open its page once (" + p.first + ") and it works from here. Tab removes it.");
                m.items.back().origin = p.first;
                m.na();
            }
        }
        if (g_pins.empty()) m.info("Nothing pinned yet", "Open the menu, go to any row and press Tab to pin it here.");
    };

    ui::get(g_searchMenu).remember = false;
    ui::get(g_searchMenu).rebuild = [](ui::Menu& m) {
        const std::string q = util::lower(g_query);
        size_t hits = 0;
        for (int id = 0; id < ui::menuCount() && hits < 80; ++id) {
            if (id == g_favMenu || id == g_searchMenu) continue;
            const ui::Menu& src = ui::get(id);
            for (size_t i = 0; i < src.items.size() && hits < 80; ++i) {
                const ui::Item& it = src.items[i];
                if (it.label.empty() || it.type == ui::Type::Info) continue;
                if (util::lower(it.label).find(q) == std::string::npos && util::lower(i18n::tr(it.label)).find(q) == std::string::npos)
                    continue;
                addCopy(m, id, i);
                ++hits;
            }
        }
        if (!hits) m.info("No matches", "Nothing found. Pages you haven't opened yet (long lists) are only searched once opened.");
    };
    return page;
}
}  // namespace bogdy
