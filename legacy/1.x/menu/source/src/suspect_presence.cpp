// VIctory Suspect 1.2.0. No Discord client, file I/O or network on the game thread.
// The engine reads a single transient record. Never include player names, custom
// strings, mission names, IDs, money, or coordinates.
#include "menu.h"
#include "engine.h"
#include <cstring>
#include <cwchar>
#include <cwctype>

namespace locations { const char* presenceDistrict(const Vector3& pos); }

namespace suspect_presence {
namespace {
HANDLE mapping = nullptr;
unsigned char* record = nullptr;
ULONGLONG nextSample = 0;
// The engine helper advertises the need for data only while it is active.
// A disabled setting or a helper exit also stops sampling in an existing game.
bool requested() {
    wchar_t setting[32] = {};
    auto len = GetEnvironmentVariableW(L"VICTORY_DISCORD_PRESENCE", setting, 32);
    if (len >= 32) return false;
    while (len && std::iswspace(setting[len - 1])) setting[--len] = 0;
    const wchar_t* opt = setting;
    while (*opt && std::iswspace(*opt)) ++opt;
    if (!wcscmp(opt, L"0") || !_wcsicmp(opt, L"false") ||
        !_wcsicmp(opt, L"off") || !_wcsicmp(opt, L"no")) return false;
    wchar_t name[80] = {};
    swprintf_s(name, L"Local\\SUSPECT_PresenceReady_%lu", GetCurrentProcessId());
    HANDLE ready = OpenEventW(SYNCHRONIZE, FALSE, name);
    if (!ready) return false;
    const bool active = WaitForSingleObject(ready, 0) == WAIT_OBJECT_0;
    CloseHandle(ready);
    return active;
}

bool openRecord() {
    wchar_t name[80] = {};
    swprintf_s(name, L"Local\\SUSPECT_Presence_%lu", GetCurrentProcessId());
    HANDLE h = CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE, 0, 256, name);
    if (!h) return false;
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        CloseHandle(h);
        return false;
    }
    record = static_cast<unsigned char*>(MapViewOfFile(h, FILE_MAP_WRITE, 0, 0, 256));
    if (!record) {
        CloseHandle(h);
        return false;
    }
    mapping = h;
    return true;
}

void publish(ULONGLONG stamp, unsigned char wanted, unsigned char mode,
             unsigned char actor, const char* district) {
    auto* generation = reinterpret_cast<volatile LONG*>(record);
    InterlockedIncrement(generation);
    std::memcpy(record + 8, &stamp, sizeof(stamp));
    record[16] = wanted;
    record[17] = mode;
    record[18] = actor;
    std::memset(record + 20, 0, 64);
    if (district && std::strlen(district) < 64)
        std::memcpy(record + 20, district, std::strlen(district));
    InterlockedIncrement(generation);
}
} // namespace

void stop() {
    if (record) {
        InterlockedExchange(reinterpret_cast<volatile LONG*>(record), 0);
        UnmapViewOfFile(record);
        record = nullptr;
    }
    if (mapping) { CloseHandle(mapping); mapping = nullptr; }
}

void tick() {
    const auto now = GetTickCount64();
    if (now < nextSample) return;
    nextSample = now + 2000;
    if (!requested() || !engine::build::known()) { stop(); return; }
    if (!record && !openRecord()) return;
    const Ped ped = game::me();
    if (!ped.valid() || !game::exists(ped)) {
        publish(0, 255, 0, 0, nullptr);
        return;
    }

    const int stars = engine::world::wantedLevel();
    const auto* model = models::find(models::PEDS, game::modelOf(ped));
    const int lead = game::lead();
    const unsigned char actor = model && model->name == "cs_mandy" ? 3 :
                                lead == 1 ? 1 : lead == 0 ? 2 : model ? 4 : 0;
    const bool seated = PED::IS_PED_IN_ANY_VEHICLE(ped, FALSE, FALSE, FALSE) != 0;
    const unsigned char mode = !seated ? 1 :
        !game::vehicle().valid() ? 0 : game::driverSeat() ? 2 : 3;
    const char* district = locations::presenceDistrict(game::coords(ped));
    publish(now, stars >= 0 && stars <= 5 ? static_cast<unsigned char>(stars) : 255,
            mode, actor, district);
}
} // namespace suspect_presence
