// Bogdy Menu - Scenes: one row sets the hour, the weather, traffic, pedestrians and game speed at once.
// Four are built in; four slots are yours (BogdyMenu\scenes.ini) and can also remember the outfit.
#include "menu.h"

namespace scenes {
namespace {
constexpr int kBuiltIn = 4, kSlots = 4;
const char* const kBuiltInNames[kBuiltIn] = {"Sunset Drive", "Night Storm", "Foggy Morning", "Quiet City"};
const char* const kSlotNames[kSlots] = {"My Scene 1", "My Scene 2", "My Scene 3", "My Scene 4"};
const char* const kBuiltInWeather[kBuiltIn] = {"am_clear", "am_thunder_storm", "am_veryfoggy", "am_sunny"};
// scenes.ini from Bogdy Menu 0.x kept a position in its old 11-entry weather list.
const char* const kOldWeather[] = {"am_sunny", "am_clear", "am_highpressure", "am_mixed", "am_fog", "am_veryfoggy",
                                   "am_heavyrain", "am_thunder_storm", "am_thunder_lightning", "am_thunder_storm", "am_hurricane"};
// hour, minute, weather (set from kBuiltInWeather), traffic, peds (4 = normal), speed, clock frozen, keep weather
const world::Env kBuiltInEnv[kBuiltIn] = {
    {19, 0, 1, 4, 4, 1.0f, false, true},
    {23, 30, 7, 3, 2, 1.0f, false, true},
    {7, 0, 5, 3, 3, 1.0f, false, true},
    {12, 0, 0, 0, 1, 1.0f, false, true},
};
bool g_withOutfit = false;

std::wstring path() { return util::dataDir() + L"scenes.ini"; }
std::string key(int slot, const char* field) { return util::fmt("scene%d_%s", slot + 1, field); }

bool readSlot(int slot, world::Env* e, std::string* outfit, int* male) {
    util::Ini ini;
    if (!ini.load(path()) || ini.get(key(slot, "hour")).empty()) return false;
    auto clampi = [](int v, int lo, int hi) { return std::max(lo, std::min(hi, v)); };
    e->hour = clampi(ini.geti(key(slot, "hour"), 12), 0, 23);
    e->minute = clampi(ini.geti(key(slot, "minute"), 0), 0, 59);
    std::string id = ini.get(key(slot, "weather_id"));
    if (const int old = ini.geti(key(slot, "weather"), -1); id.empty() && old >= 0 && old <= 10) id = kOldWeather[old];
    e->weather = weather::indexOf(id);
    e->traffic = clampi(ini.geti(key(slot, "traffic"), 4), 0, 6);
    e->peds = clampi(ini.geti(key(slot, "peds"), 4), 0, 6);
    e->speed = std::max(0.1f, std::min(1.f, ini.getf(key(slot, "speed"), 1.f)));
    e->clockFrozen = ini.geti(key(slot, "clock_frozen"), 0) != 0;
    e->holdWeather = ini.geti(key(slot, "keep_weather"), 0) != 0;
    *outfit = ini.get(key(slot, "outfit"));
    *male = ini.geti(key(slot, "male"), 1);
    return true;
}
}  // namespace

std::string name(int i) {
    if (i >= 0 && i < kBuiltIn) return kBuiltInNames[i];
    if (i >= kBuiltIn && i < kBuiltIn + kSlots) return kSlotNames[i - kBuiltIn];
    return "";
}

void apply(int i) {
    if (!game::me().valid() || name(i).empty()) return;
    world::Env e;
    std::string outfit;
    int male = 1;
    if (i < kBuiltIn) {
        e = kBuiltInEnv[i];
        e.weather = weather::indexOf(kBuiltInWeather[i]);
    }
    else if (!readSlot(i - kBuiltIn, &e, &outfit, &male)) return util::notify("%s is empty: save one first", i18n::tr(name(i)).c_str());
    world::apply(e);
    if (!outfit.empty()) wardrobe::wearOutfit(male, outfit, name(i));
    util::notify("Scene: %s", i18n::tr(name(i)).c_str());
}

void save(int i) {
    const int slot = i - kBuiltIn;
    if (slot < 0 || slot >= kSlots || !game::me().valid()) return;
    const world::Env e = world::capture();
    util::Ini ini;
    ini.load(path());
    ini.seti(key(slot, "hour"), e.hour);
    ini.seti(key(slot, "minute"), e.minute);
    ini.set(key(slot, "weather_id"), weather::idOf(e.weather));
    ini.seti(key(slot, "weather"), -1);
    ini.seti(key(slot, "traffic"), e.traffic);
    ini.seti(key(slot, "peds"), e.peds);
    ini.setf(key(slot, "speed"), e.speed);
    ini.seti(key(slot, "clock_frozen"), e.clockFrozen ? 1 : 0);
    ini.seti(key(slot, "keep_weather"), e.holdWeather ? 1 : 0);
    std::string outfit;
    int male = 1;
    if (g_withOutfit && !wardrobe::currentOutfit(&outfit, &male)) {
        outfit.clear();
        util::notify("The outfit could not be read: saved without it");
    }
    ini.set(key(slot, "outfit"), outfit);
    ini.seti(key(slot, "male"), male);
    ini.save(path(), "# Bogdy Menu scenes (Time & Weather values; outfit = clothing item ids)\n");
    util::notify("Saved: %s", i18n::tr(name(i)).c_str());
}

int buildMenu() {
    const int id = ui::create("Scenes", "scenes");
    const int saveM = ui::create("Save Scene", "scenes_save");
    ui::Menu& m = ui::get(id);
    for (int i = 0; i < kBuiltIn; ++i)
        m.action(kBuiltInNames[i], "Sets the hour, weather, traffic and people for this mood.", [i] { apply(i); });
    for (int i = 0; i < kSlots; ++i)
        m.action(kSlotNames[i], "Your saved scene.", [i] { apply(kBuiltIn + i); });
    m.link("Save Scene", saveM, "Store how the world looks now in one of your 4 slots.");
    ui::Menu& s = ui::get(saveM);
    s.toggle("Include Outfit", &g_withOutfit, "Also remember what the story character wears. Applying it respawns the character.");
    const char* const rows[kSlots] = {"Save to My Scene 1", "Save to My Scene 2", "Save to My Scene 3", "Save to My Scene 4"};
    for (int i = 0; i < kSlots; ++i)
        s.action(rows[i], "Overwrites that slot with the current hour, weather, traffic, people and speed.", [i] { save(kBuiltIn + i); });
    return id;
}
}  // namespace scenes
