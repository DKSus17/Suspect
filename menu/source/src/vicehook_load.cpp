// Bogdy Menu - finds ViceHook.dll beside BogdyMenu.asi.
//
// ViceHook.dll is delay-loaded (build.bat: /DELAYLOAD:ViceHook.dll). A loader that loads mods\ by full path
// and in name order (the VIctory engine: BogdyMenu.asi before ViceHook.dll) would otherwise fail with Windows
// error 126: a plain LoadLibraryW does not search the folder of the DLL being loaded for its imports.
// DllMain calls vicehook::ensure() first; when ViceHook cannot be found it fails the load cleanly instead of
// crashing on the first ViceHook call.
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <delayimp.h>

#include <cstring>
#include <string>

#include "vicehook_load.h"

extern "C" IMAGE_DOS_HEADER __ImageBase;

namespace {
HMODULE load() {
    if (HMODULE m = GetModuleHandleW(L"ViceHook.dll")) return m;  // already loaded (ViceHook first, or its own loader)
    wchar_t p[MAX_PATH] = {};
    const DWORD n = GetModuleFileNameW(reinterpret_cast<HMODULE>(&__ImageBase), p, MAX_PATH);
    if (n && n < MAX_PATH) {
        std::wstring s(p, n);
        s = s.substr(0, s.find_last_of(L"\\/") + 1) + L"ViceHook.dll";
        if (GetFileAttributesW(s.c_str()) != INVALID_FILE_ATTRIBUTES)
            if (HMODULE m = LoadLibraryExW(s.c_str(), nullptr, LOAD_WITH_ALTERED_SEARCH_PATH)) return m;
    }
    return LoadLibraryW(L"ViceHook.dll");  // the usual search, last
}

FARPROC WINAPI notify(unsigned note, PDelayLoadInfo info) {
    if (note == dliNotePreLoadLibrary && info && info->szDll && _stricmp(info->szDll, "ViceHook.dll") == 0)
        return reinterpret_cast<FARPROC>(load());
    return nullptr;
}
}  // namespace

extern "C" const PfnDliHook __pfnDliNotifyHook2 = notify;

namespace vicehook {
bool ensure() { return load() != nullptr; }
}  // namespace vicehook
