// Bogdy Menu - no update check: the menu never connects anywhere on its own. Releases are on
// github.com/ByBogdy/bogdy-menu. This file keeps the interface the rest of the menu uses.
#include "menu.h"

namespace updates {
namespace {
bool g_enabled = false;
}
bool& enabled() { return g_enabled; }
void tick(double) {}
void checkNow() {}
State state() { return State::Unknown; }
std::string latestText() { return ""; }
std::string status() { return ""; }
bool newer(const std::string&, const std::string&) { return false; }
bool valid(const std::string&) { return false; }
}  // namespace updates
