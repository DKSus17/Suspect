#pragma once
#include <Xinput.h>
#include "FolderBridge.h"

namespace folder_radio {
inline constexpr DWORD selectorInputInterval = 12; // Shorter sampling only inside the active radio selector.

inline void publishDesktopCommand(volatile LONG& word, unsigned pressed) {
    LONG previous = InterlockedCompareExchange(&word, 0, 0);
    for (;;) {
        const auto serial = (static_cast<uint32_t>(previous) >> 7) + 1;
        const auto next = static_cast<LONG>((serial << 7) | (pressed & 7));
        const LONG observed = InterlockedCompareExchange(&word, next, previous);
        if (observed == previous) return;
        previous = observed;
    }
}

struct ControlInput {
    explicit ControlInput(const std::wstring& ini) {
        const auto setting = [&](const wchar_t* key, UINT fallback, UINT limit) {
            const UINT value = GetPrivateProfileIntW(L"Controls", key, fallback, ini.c_str());
            return value <= limit ? value : 0u;
        };
        constexpr const wchar_t* keyNames[]{L"PlayPauseKey", L"NextKey", L"PreviousKey", L"VolumeUpKey", L"VolumeDownKey"};
        constexpr const wchar_t* padNames[]{L"PlayPausePad", L"NextPad", L"PreviousPad", L"VolumeUpPad", L"VolumeDownPad"};
        constexpr UINT defaults[]{'K', 'L', 'J', 'U', 'M'};
        enabled = setting(L"Enabled", 1, 1) != 0;
        modifier = setting(L"PadModifier", 0, 65535);
        for (size_t i = 0; i < keys.size(); ++i) {
            keys[i] = setting(keyNames[i], defaults[i], 254);
            buttons[i] = setting(padNames[i], 0, 65535);
        }
        radioNextPad = setting(L"RadioNextPad", buttons[1] ? buttons[1] : XINPUT_GAMEPAD_B, 65535);
        radioPreviousPad = setting(L"RadioPreviousPad", buttons[2] ? buttons[2] : XINPUT_GAMEPAD_X, 65535);
    }

    bool isEnabled() const { return enabled; }

    unsigned pollLegacy(DWORD pid, bool selected) {
        if (!enabled || !foreground(pid)) { ready = false; return 0; }
        const bool chord = down(VK_CONTROL) && down(VK_MENU);
        const WORD rawPad = modifier ? currentPad() : 0;
        const WORD pad = held(rawPad, modifier) ? rawPad : 0;
        unsigned active = 0;
        for (size_t i : {0u, 3u, 4u})
            if ((chord && down(keys[i])) || held(pad, buttons[i])) active |= 1u << i;
        const auto pressed = selected && ready ? active & ~previous : 0;
        previous = active;
        ready = true;
        return pressed;
    }

    unsigned pollTrack(DWORD pid, bool selectorOpen) {
        if (!enabled || !selectorOpen || !foreground(pid)) {
            selectorReady = false;
            return 0;
        }
        const WORD pad = radioNextPad || radioPreviousPad ? currentPad() : 0;
        unsigned track = 0;
        if (down(keys[1]) || held(pad, radioNextPad)) track |= 2;
        if (down(keys[2]) || held(pad, radioPreviousPad)) track |= 4;
        const auto pressed = selectorReady ? track & ~previousTrack : 0;
        previousTrack = track;
        selectorReady = true;
        return pressed;
    }

private:
    static bool foreground(DWORD pid) {
        DWORD owner = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &owner);
        return owner == pid;
    }

    static bool down(UINT key) { return key && (GetAsyncKeyState(static_cast<int>(key)) & 0x8000); }
    static bool held(WORD state, UINT binding) { return binding && (state & binding) == binding; }

    static WORD currentPad() {
        XINPUT_STATE state{};
        for (DWORD slot = 0; slot < XUSER_MAX_COUNT; ++slot)
            if (XInputGetState(slot, &state) == ERROR_SUCCESS) return state.Gamepad.wButtons;
        return 0;
    }

    std::array<UINT, 5> keys{}, buttons{};
    UINT modifier = 0, radioNextPad = 0, radioPreviousPad = 0;
    unsigned previous = 0, previousTrack = 0;
    bool enabled = false, ready = false, selectorReady = false;
};
}
