// Bogdy Menu - developer builds only (build.bat lab): runs every row of every page in game and logs what each one
// changed, and saves screenshots of the pages. Driven by BogdyMenu\audit.run: "photos" or "rows [page [row]]".
// Results go to ViceHook.log, prefixed "audit:".
#ifdef MENU_LAB
#include "menu.h"

#include <objidl.h>
#include <gdiplus.h>

#pragma comment(lib, "gdiplus.lib")
#pragma comment(lib, "ole32.lib")

namespace audit {
namespace {
enum class Mode { Off, Photos, Rows };
Mode g_mode = Mode::Off;
int g_page = 0, g_row = 0, g_phase = 0, g_photo = 0, g_done = 0;
double g_next = 0, g_look = 0;

std::string state() {
    const Ped p = game::me();
    if (!game::exists(p)) return "noplayer";
    const Vector3 c = game::coords(p);
    uint64_t guid[2] = {};
    uint32_t cash = 0;
    const bool wallet = player::walletRecord(guid, &cash);
    const Vehicle v = game::vehicle();
    return util::fmt("cash=%lld hp=%d pos=%.0f,%.0f,%.0f veh=%016llX near=%d/%d model=%016llX clock=%d wx=%08X wanted=%d vis=%d",
                     wallet ? (long long)cash : -1ll, ENTITY::GET_ENTITY_HEALTH(p), c.x, c.y, c.z,
                     (unsigned long long)(game::exists(v) ? game::modelOf(v) : 0), int(game::nearbyVehicles(60.f, 64).size()),
                     int(game::nearbyPeds(60.f, 64).size()), (unsigned long long)game::modelOf(p), CLOCK::GET_CLOCK_HOURS(),
                     MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME(), engine::world::wantedLevel(), ENTITY::IS_ENTITY_VISIBLE(p) ? 1 : 0);
}

// Rows that would end the run, wipe saved data, wait for typing or a key, or restart the menu.
bool skip(const std::string& page, const ui::Item& it) {
    static const char* const pages[] = {"Hotkeys", "Key Bindings", "Mission", "Reset", "Favourites", "Search Results", "Addons"};
    for (const char* s : pages)
        if (page.find(s) != std::string::npos) return true;
    static const char* const rows[] = {"Unload", "Reset", "Delete", "Remove All", "Clear All", "Search", "...", "Type ", "Language",
                                       "Rename", "Reload Plugins", "Mission", "Forget", "Become", "Rebuild", "Check for", "Hide From Capture",
                                       "Clean Recording", "Clean Mode", "Buscar", "Restablecer", "Borrar", "Descargar", "Recargar"};
    for (const char* s : rows)
        if (it.label.find(s) != std::string::npos) return true;
    return it.badge == ui::Badge::NA || it.type == ui::Type::Info || it.type == ui::Type::Link;
}

bool png(const std::wstring& path) {
    HWND w = GetForegroundWindow();
    DWORD pid = 0;
    GetWindowThreadProcessId(w, &pid);
    if (pid != GetCurrentProcessId()) return false;
    RECT rc;
    GetClientRect(GetWindow(w, GW_OWNER) ? GetWindow(w, GW_OWNER) : w, &rc);
    POINT tl{0, 0};
    ClientToScreen(GetWindow(w, GW_OWNER) ? GetWindow(w, GW_OWNER) : w, &tl);
    HDC screen = GetDC(nullptr), mem = CreateCompatibleDC(screen);
    HBITMAP bmp = CreateCompatibleBitmap(screen, rc.right, rc.bottom);
    HGDIOBJ old = SelectObject(mem, bmp);
    BitBlt(mem, 0, 0, rc.right, rc.bottom, screen, tl.x, tl.y, SRCCOPY | CAPTUREBLT);
    SelectObject(mem, old);
    static ULONG_PTR token = 0;
    if (!token) {
        Gdiplus::GdiplusStartupInput in;
        Gdiplus::GdiplusStartup(&token, &in, nullptr);
    }
    bool ok = false;
    {
        Gdiplus::Bitmap b(bmp, nullptr);
        CLSID id;
        CLSIDFromString(L"{557CF406-1A04-11D3-9A73-0000F81EF32E}", &id);
        ok = b.Save(path.c_str(), &id) == Gdiplus::Ok;
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(nullptr, screen);
    return ok;
}

const char* const kPhotoPages[] = {"Main Menu", "Player", "Cash & Bank", "Weapons", "Vehicle", "Vehicle Modifications", "Spawner",
                                   "Vehicle Spawner", "Teleport", "World", "Visuals", "Sandbox", "Spooner", "Remote Menu", "Scenes",
                                   "Cinema Camera", "Bogdy Menu", "Settings", "Appearance", "NPC Inspector"};

void photos(double now) {
    if (g_photo >= int(std::size(kPhotoPages))) {
        ui::close();
        g_mode = Mode::Off;
        return util::log("audit: photos done");
    }
    const char* want = kPhotoPages[g_photo];
    if (g_phase == 0) {
        int id = -1;
        for (int i = 0; i < ui::menuCount() && id < 0; ++i)
            if (ui::get(i).title == want) id = i;
        if (id < 0) {
            util::log("audit: photo: no page \"%s\"", want);
            ++g_photo;
            return;
        }
        if (!ui::isOpen()) ui::open();
        ui::push(id);
        g_phase = 1;
        g_next = now + 1.2;
        return;
    }
    std::string file = util::fmt("%02d-%s", g_photo, want);
    for (char& c : file)
        if (c == ' ' || c == '&') c = '_';
    CreateDirectoryW((util::dataDir() + L"audit").c_str(), nullptr);
    const bool ok = png(util::dataDir() + L"audit\\" + util::toWide(file) + L".png");
    util::log("audit: photo %s %s (%zu rows)", file.c_str(), ok ? "saved" : "FAILED (game not in front)",
              ui::get(ui::currentMenu()).items.size());
    ui::close();
    ++g_photo;
    g_phase = 0;
    g_next = now + 0.4;
}

ui::Item g_item;  // a copy: the page may rebuild while the row runs
std::string g_before;
int g_oldInt = 0;
float g_oldFloat = 0;
bool g_oldBool = false;
int g_perPage = 0, g_cap = 30;
std::vector<std::string> g_titles;

int g_endPage = 0, g_carTries = 0;
bool g_car = false;

void rows(double now) {
    if (g_page >= ui::menuCount() || (g_endPage && g_page >= g_endPage)) {
        g_mode = Mode::Off;
        return util::log("audit: rows done, %d run", g_done);
    }
    const std::string page = ui::get(g_page).title;
    // "car" runs: the vehicle pages need a car under the player.
    if (g_car && g_phase == 0 && !game::exists(game::vehicle()) && g_carTries < 40) {
        ++g_carTries;
        jobs::post("Audit", [] {
            const uint64_t key = util::modelKey("cheetah2");
            game::loadModel(key, 5000);
            Vehicle v;
            const bool ok = game::createVehicle(key, game::offset(game::me(), 0.f, 6.f, 0.5f), game::heading(game::me()), &v);
            game::releaseModel(key);
            if (ok) PED::SET_PED_INTO_VEHICLE(game::me(), v, -1);
            util::log("audit: car %s", ok ? "spawned" : "FAILED");
        });
        g_next = now + 4.0;
        return;
    }
    if (g_phase == 0) {
        if (g_row == 0) {
            g_perPage = 0;
            ui::rebuildMenu(g_page);
            // Generated lists (clothing, models, places): three rows stand for the rest.
            const bool seen = std::find(g_titles.begin(), g_titles.end(), page) != g_titles.end();
            if (!seen) g_titles.push_back(page);
            g_cap = ui::get(g_page).items.size() > 40 || seen || page == "Category" ? 3 : 30;
            util::log("audit: page %d \"%s\" %zu rows", g_page, page.c_str(), ui::get(g_page).items.size());
        }
        // Long generated lists (hundreds of models or pieces): the first few stand for the rest.
        if (g_row >= int(ui::get(g_page).items.size()) || g_perPage >= g_cap) {
            ++g_page;
            g_row = 0;
            return;
        }
        g_item = ui::get(g_page).items[size_t(g_row)];
        if (skip(page, g_item)) {
            util::log("audit: skip %d:%d \"%s\" type %d badge %d", g_page, g_row, g_item.label.c_str(), int(g_item.type), int(g_item.badge));
            ++g_row;
            return;
        }
        if (game::exists(game::me())) ENTITY::SET_ENTITY_HEALTH(game::me(), ENTITY::GET_ENTITY_MAX_HEALTH(game::me(), FALSE), Entity{}, FALSE, FALSE);
        g_before = state();
        util::log("audit: run %d:%d \"%s\" \"%s\" | %s", g_page, g_row, page.c_str(), g_item.label.c_str(), g_before.c_str());
        ++g_done;
        ++g_perPage;
        switch (g_item.type) {
            case ui::Type::Toggle:
                if (!g_item.b) break;
                g_oldBool = *g_item.b;
                *g_item.b = !g_oldBool;
                if (g_item.fn) g_item.fn();
                break;
            case ui::Type::Int:
            case ui::Type::List:
                if (!g_item.i) break;
                g_oldInt = *g_item.i;
                if (g_item.type == ui::Type::List)
                    *g_item.i = g_item.opts.empty() ? g_oldInt : (g_oldInt + 1) % int(g_item.opts.size());
                else
                    *g_item.i = g_oldInt + g_item.istep <= g_item.imax ? g_oldInt + g_item.istep : g_item.imin;
                if (g_item.fn) g_item.fn();
                if (g_item.enter) g_item.enter();
                break;
            case ui::Type::Float:
                if (!g_item.f) break;
                g_oldFloat = *g_item.f;
                *g_item.f = g_oldFloat + g_item.fstep <= g_item.fmax ? g_oldFloat + g_item.fstep : g_item.fmin;
                if (g_item.fn) g_item.fn();
                break;
            default:
                if (g_item.fn) g_item.fn();
                break;
        }
        g_phase = 1;
        g_next = now + (g_item.type == ui::Type::Action ? 2.0 : 1.0);
        return;
    }
    if (ui::textInputActive() || ui::capturingKey()) {
        util::log("audit: row asked for input");
        ui::close();  // drops the text box or key capture
    }
    if (jobs::busy() && now < g_look + 15.0) {
        g_next = now + 0.5;
        return;
    }
    util::log("audit: end %d:%d | %s", g_page, g_row, state().c_str());
    // Put values back.
    if (g_item.type == ui::Type::Toggle && g_item.b) {
        *g_item.b = g_oldBool;
        if (g_item.fn) g_item.fn();
    } else if ((g_item.type == ui::Type::Int || g_item.type == ui::Type::List) && g_item.i) {
        *g_item.i = g_oldInt;
        if (g_item.fn) g_item.fn();
    } else if (g_item.type == ui::Type::Float && g_item.f) {
        *g_item.f = g_oldFloat;
        if (g_item.fn) g_item.fn();
    }
    ++g_row;
    g_phase = 0;
    g_next = now + 0.3;
}
}  // namespace

void tick(double now) {
    static double nextFile = 0;
    static FILETIME stamp{};
    static bool first = true;
    if (now >= nextFile) {
        nextFile = now + 2.0;
        const std::wstring path = util::dataDir() + L"audit.run";
        WIN32_FILE_ATTRIBUTE_DATA fa;
        if (GetFileAttributesExW(path.c_str(), GetFileExInfoStandard, &fa) && CompareFileTime(&fa.ftLastWriteTime, &stamp) != 0) {
            stamp = fa.ftLastWriteTime;
            if (!first) {
                std::string line;
                for (const std::string& l : util::readLines(path))
                    if (!util::trim(l).empty()) line = util::trim(l);
                std::vector<std::string> t = util::split(line, ' ');
                if (!t.empty() && t[0] == "remote") {  // the key goes to the log: this build only
                    remote::set(true);
                    util::log("audit: remote %s", remote::url().c_str());
                }
                g_mode = t.empty() ? Mode::Off : t[0] == "photos" ? Mode::Photos : t[0] == "rows" || t[0] == "car" ? Mode::Rows : Mode::Off;
                g_car = !t.empty() && t[0] == "car";
                g_endPage = t.size() > 3 ? atoi(t[3].c_str()) : 0;
                g_carTries = 0;
                g_page = t.size() > 1 ? atoi(t[1].c_str()) : 0;
                g_row = t.size() > 2 ? atoi(t[2].c_str()) : 0;
                g_phase = g_photo = g_done = 0;
                g_titles.clear();
                g_next = now;
                util::log("audit: start \"%s\", %d pages, player %s", line.c_str(), ui::menuCount(), state().c_str());
            }
        }
        first = false;
    }
    if (g_mode == Mode::Off || now < g_next) return;
    if (g_phase == 1) g_look = g_look ? g_look : now;
    else g_look = 0;
    if (g_mode == Mode::Photos) photos(now);
    else rows(now);
}
}  // namespace audit
#else
namespace audit {
void tick(double) {}
}
#endif
