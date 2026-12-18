// Bogdy Menu - our own start screen over the game's "press A" screen. Opt-in (BogdyMenu\startscreen.ini).
// Runs on its own thread: the game's scripts, and so the menu, do not run yet on that screen.
#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
namespace startscreen {
void start(HMODULE module);  // from DllMain; does nothing unless enabled=1
void stop();                 // from DllMain on unload
}  // namespace startscreen
