// Bogdy Menu - ViceHook.dll is delay-loaded from the .asi's own folder (see vicehook_load.cpp).
#pragma once
namespace vicehook {
bool ensure();  // true when ViceHook.dll is loaded; call before the first ViceHook function
}  // namespace vicehook
