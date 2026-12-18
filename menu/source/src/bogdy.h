// Bogdy Menu - by ByBogdy: engine handshake, favourites and search (bogdy.cpp).
#pragma once
#include <cstdint>
#include <string>

namespace bogdy {
// Optional exports of the VIctory-AMD engine (bogdy.exe). Looked up at run time, so nothing breaks without them.
//   int  bogdy_engine_menu_open(void)       nonzero while the engine's own F1 menu has the keys
//   void bogdy_menu_hold(uint32_t mask)     called every frame while this menu is open (0 once when it closes):
//                                           XINPUT_GAMEPAD_* buttons the menu is using, bit 31 = keyboard
//                                           navigation keys. The engine gives the game those buttons at rest.
bool engineMenuOpen();
// Puts ViceHook's drawing window back over the game window when the engine's borderless
// fullscreen left it behind (the menu then opened without showing). Cheap; call each tick.
void keepOverlayAbove(double now);
void holdInput(bool menuOpen);
constexpr uint32_t kHoldKeyboard = 0x80000000u;

std::string engineVersion();                  // the host exe's product version, "" if it has none
int buildMenu();                              // the Bogdy page (engine, keys, language, pad, credits)
int favouritesMenu();
int searchMenu();
void startSearch();                           // asks for text, then opens the results
void togglePin(const std::string& menuTitle, const std::string& label);
bool pinned(const std::string& menuTitle, const std::string& label);
void loadFavourites();
}  // namespace bogdy
