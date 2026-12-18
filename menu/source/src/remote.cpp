// Bogdy Menu - Remote Menu (VIctory-AMD only): a small web page on your home network that presses menu rows.
//
// Threads: the server thread only parses requests, queues allow-listed commands and hands out a state snapshot.
// Everything that touches the game runs on the UI fiber (tick). Off by default; nothing runs while it is off.
// An engine file: it never calls a native, it presses the same rows the menu does.
#include "core.h"

#include "qrcodegen.hpp"
#include "remote_core.h"

#ifdef _WIN32
#include <winsock2.h>
#include <ws2tcpip.h>
#include <bcrypt.h>
#pragma comment(lib, "ws2_32.lib")
#pragma comment(lib, "bcrypt.lib")
#endif

namespace weather { bool applyName(const std::string& name); }  // weather.cpp

namespace remote {
#ifndef _WIN32
// The simulator has no sockets.
bool available() { return false; }
int buildMenu() { return -1; }
void tick(double) {}
void draw() {}
void shutdown(bool) {}
bool set(bool) { return false; }
std::string url() { return ""; }
#else
namespace {
const char kPage[] =
#include "remote_page.inc"
    ;

SOCKET g_listen = INVALID_SOCKET;
HANDLE g_thread = nullptr, g_done = nullptr;
volatile LONG g_stop = 0, g_seen = 0;
SRWLOCK g_lock = SRWLOCK_INIT;
std::string g_state = "{}", g_host, g_key;
std::vector<remotecore::Command> g_queue;
std::vector<std::string> g_addresses;
int g_address = 0;
bool g_on = false, g_showQr = true, g_autoHidden = false;
std::vector<std::vector<bool>> g_qr;
int g_menu = -1;
int g_frames = 0;  // world::frameCount() at the last sample
double g_since = 0;
float g_fps = 0;

void serve(SOCKET c) {
    DWORD wait = 250;
    setsockopt(c, SOL_SOCKET, SO_RCVTIMEO, reinterpret_cast<const char*>(&wait), sizeof(wait));
    wait = 1000;
    setsockopt(c, SOL_SOCKET, SO_SNDTIMEO, reinterpret_cast<const char*>(&wait), sizeof(wait));
    std::string in;
    remotecore::Request q;
    remotecore::Parse got = remotecore::Parse::Incomplete;
    const ULONGLONG deadline = GetTickCount64() + 600;  // a slow or silent sender can't hold the server
    char buf[1024];
    while (got == remotecore::Parse::Incomplete && GetTickCount64() < deadline && !g_stop) {
        const int n = recv(c, buf, sizeof(buf), 0);
        if (n <= 0) break;
        in.append(buf, size_t(n));
        got = remotecore::parse(in, &q);
    }
    if (got != remotecore::Parse::Ok) return;
    AcquireSRWLockShared(&g_lock);
    const std::string state = g_state;
    ReleaseSRWLockShared(&g_lock);
    const remotecore::Result r = remotecore::handle(q, g_host, g_key, kPage, state);
    if (r.authorised) InterlockedExchange(&g_seen, 1);
    if (r.hasCommand) {
        AcquireSRWLockExclusive(&g_lock);
        if (g_queue.size() < 16) g_queue.push_back(r.command);
        ReleaseSRWLockExclusive(&g_lock);
    }
    for (size_t sent = 0; sent < r.reply.size();) {
        const int n = send(c, r.reply.data() + sent, int(r.reply.size() - sent), 0);
        if (n <= 0) break;
        sent += size_t(n);
    }
    ::shutdown(c, SD_SEND);  // the socket call, not remote::shutdown
}

DWORD WINAPI serverThread(LPVOID) {
    while (!g_stop) {
        fd_set set;
        FD_ZERO(&set);
        FD_SET(g_listen, &set);
        timeval tv{0, 200000};
        if (select(0, &set, nullptr, nullptr, &tv) <= 0) continue;
        sockaddr_in peer{};
        int len = sizeof(peer);
        const SOCKET c = accept(g_listen, reinterpret_cast<sockaddr*>(&peer), &len);
        if (c == INVALID_SOCKET) continue;
        u_long blocking = 0;
        ioctlsocket(c, FIONBIO, &blocking);
        if (remotecore::privateIPv4(ntohl(peer.sin_addr.s_addr))) serve(c);
        closesocket(c);
    }
    SetEvent(g_done);
    return 0;
}

bool addAddress(uint32_t net) {
    const uint32_t ip = ntohl(net);
    if (!remotecore::privateIPv4(ip) || (ip >> 24) == 127) return false;
    const std::string s = util::fmt("%u.%u.%u.%u", ip >> 24, (ip >> 16) & 255, (ip >> 8) & 255, ip & 255);
    if (std::find(g_addresses.begin(), g_addresses.end(), s) == g_addresses.end()) g_addresses.push_back(s);
    return true;
}

// The address on the default route first (asking the route table sends nothing), then the others.
void findAddresses() {
    g_addresses.clear();
    const SOCKET u = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    if (u != INVALID_SOCKET) {
        sockaddr_in to{};
        to.sin_family = AF_INET;
        to.sin_port = htons(9);
        inet_pton(AF_INET, "192.0.2.1", &to.sin_addr);
        sockaddr_in me{};
        int len = sizeof(me);
        if (connect(u, reinterpret_cast<sockaddr*>(&to), sizeof(to)) == 0 && getsockname(u, reinterpret_cast<sockaddr*>(&me), &len) == 0)
            addAddress(me.sin_addr.s_addr);
        closesocket(u);
    }
    char name[256] = {};
    addrinfo hints{}, *list = nullptr;
    hints.ai_family = AF_INET;
    if (gethostname(name, sizeof(name) - 1) == 0 && getaddrinfo(name, nullptr, &hints, &list) == 0) {
        for (addrinfo* a = list; a; a = a->ai_next) addAddress(reinterpret_cast<sockaddr_in*>(a->ai_addr)->sin_addr.s_addr);
        freeaddrinfo(list);
    }
}

std::string newKey() {
    static const char kAlphabet[] = "abcdefghijkmnpqrstuvwxyz23456789";  // 32 symbols
    unsigned char r[24];
    if (BCryptGenRandom(nullptr, r, sizeof(r), BCRYPT_USE_SYSTEM_PREFERRED_RNG) != 0) return "";
    std::string k;
    for (unsigned char b : r) k += kAlphabet[b & 31];
    return k;
}

void makeQr(const std::string& text) {
    g_qr.clear();
    const qrcodegen::QrCode qr = qrcodegen::QrCode::encodeText(text.c_str(), qrcodegen::QrCode::Ecc::MEDIUM);
    g_qr.assign(size_t(qr.getSize()), std::vector<bool>(size_t(qr.getSize())));
    for (int y = 0; y < qr.getSize(); ++y)
        for (int x = 0; x < qr.getSize(); ++x) g_qr[size_t(y)][size_t(x)] = qr.getModule(x, y);
}

// fromDllMain: the module is being unloaded. The thread must be out of our code before we return, and Winsock
// must not be torn down under the loader lock.
void stopServer(bool fromDllMain = false) {
    if (g_thread) {
        if (fromDllMain) SetThreadPriority(g_thread, THREAD_PRIORITY_ABOVE_NORMAL);
        InterlockedExchange(&g_stop, 1);
        WaitForSingleObject(g_done, 4000);
        if (fromDllMain) Sleep(30);  // let it return out of serverThread
        CloseHandle(g_thread);
        CloseHandle(g_done);
        g_thread = g_done = nullptr;
    }
    if (g_listen != INVALID_SOCKET) {
        closesocket(g_listen);
        g_listen = INVALID_SOCKET;
        if (!fromDllMain) WSACleanup();
    }
    g_queue.clear();
    g_qr.clear();
    g_key.clear();
    g_host.clear();
}

bool startServer() {
    WSADATA wsa;
    if (WSAStartup(MAKEWORD(2, 2), &wsa) != 0) return false;
    findAddresses();
    if (g_addresses.empty()) {
        WSACleanup();
        util::notify("Remote Menu: this PC has no home network address");
        return false;
    }
    g_address = std::max(0, std::min(g_address, int(g_addresses.size()) - 1));
    const std::string ip = g_addresses[size_t(g_address)];
    g_listen = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    sockaddr_in a{};
    a.sin_family = AF_INET;
    inet_pton(AF_INET, ip.c_str(), &a.sin_addr);  // that one address, never 0.0.0.0
    int port = 0;
    BOOL yes = TRUE;
    setsockopt(g_listen, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, reinterpret_cast<const char*>(&yes), sizeof(yes));
    for (int p = 8765; p < 8775 && !port; ++p) {
        a.sin_port = htons(u_short(p));
        if (bind(g_listen, reinterpret_cast<sockaddr*>(&a), sizeof(a)) == 0) port = p;
    }
    g_key = newKey();
    u_long nonblocking = 1;
    if (g_listen == INVALID_SOCKET || !port || g_key.empty() || listen(g_listen, 8) != 0 ||
        ioctlsocket(g_listen, FIONBIO, &nonblocking) != 0) {
        util::log("phone remote: could not listen on %s (error %d)", ip.c_str(), WSAGetLastError());
        stopServer();
        util::notify("Remote Menu could not start");
        return false;
    }
    g_host = util::fmt("%s:%d", ip.c_str(), port);
    makeQr("http://" + g_host + "/#" + g_key);
    g_stop = 0;
    g_seen = 0;
    g_done = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    g_thread = g_done ? CreateThread(nullptr, 0, serverThread, nullptr, 0, nullptr) : nullptr;
    if (!g_thread) {
        stopServer();
        return false;
    }
    SetThreadPriority(g_thread, THREAD_PRIORITY_BELOW_NORMAL);
    util::log("phone remote: listening on %s", g_host.c_str());  // never the key
    return true;
}

ui::Item* row(const char* menu, const char* label) {
    for (int id = 0; id < ui::menuCount(); ++id) {
        if (ui::get(id).title != menu) continue;
        for (ui::Item& it : ui::get(id).items)
            if (it.key == label || it.label == i18n::tr(label)) return &it;  // labels are translated; key is English
    }
    return nullptr;
}

void press(const char* menu, const char* label, int value = -1) {
    ui::Item* it = row(menu, label);
    if (!it) return util::log("phone remote: no row %s > %s", menu, label);
    if (it->type == ui::Type::Toggle && it->b) *it->b = !*it->b;
    else if (value >= 0 && it->i) *it->i = value;
    if (it->fn) it->fn();
}

bool flag(const char* menu, const char* label) {
    const ui::Item* it = row(menu, label);
    return it && it->b && *it->b;
}

void run(const remotecore::Command& c) {
    using remotecore::Cmd;
    switch (c.cmd) {
    case Cmd::God: press("Player", "God Mode"); break;
    case Cmd::NeverWanted: press("Wanted Level", "Never Wanted"); break;
    case Cmd::ClearWanted: press("Wanted Level", "Clear Wanted Level"); break;
    case Cmd::Heal: press("Player", "Heal & Restore Vitals"); break;
    case Cmd::Repair: press("Vehicle", "Instant Repair"); break;
    case Cmd::Hour: press("Time & Weather", "Time of Day", c.arg); break;
    case Cmd::Weather: {
        // The page's list, in its order (remote_page.inc).
        static const char* const kPage[] = {"am_sunny", "am_clear", "am_highpressure", "am_mixed", "am_fog", "am_veryfoggy",
                                            "am_heavyrain", "am_thunder_storm", "am_thunder_lightning", "am_thunder_storm", "am_hurricane"};
        if (c.arg >= 0 && c.arg < 11) weather::applyName(kPage[c.arg]);
        break;
    }
    case Cmd::Slow: press("Time & Weather", "Slow Motion Preset", c.arg); break;
    case Cmd::SceneApply: scenes::apply(c.arg); break;
    case Cmd::SceneSave: scenes::save(c.arg); break;
    case Cmd::Freecam: press("Cinema Camera", "Detached Freecam"); break;
    case Cmd::CamAdd: cinema::addPoint(); break;
    case Cmd::CamPlay: cinema::play(); break;
    case Cmd::CamStop: cinema::stop(); break;
    case Cmd::CamClear: cinema::clear(); break;
    }
}
}  // namespace

// Only inside the VIctory-AMD (Bogdy) engine, which exports this.
bool available() {
    const HMODULE host = GetModuleHandleW(nullptr);
    return host && GetProcAddress(host, "bogdy_engine_menu_open");
}

std::string url() { return g_on ? "http://" + g_host + "/#" + g_key : std::string(); }

bool set(bool on) {
    stopServer();
    g_on = on && available() && startServer();
    if (g_on) g_showQr = true;
    g_autoHidden = false;
    return g_on;
}

void shutdown(bool fromDllMain) {
    g_on = false;
    stopServer(fromDllMain);
}

void tick(double now) {
    if (now - g_since >= 1.0) {
        const int frames = world::frameCount();
        g_fps = g_since > 0 && frames >= g_frames ? float((frames - g_frames) / (now - g_since)) : 0.f;
        g_frames = frames;
        g_since = now;
        if (g_on) {
            const std::string s = util::fmt("{\"fps\":%.1f,\"lang\":\"%s\",\"god\":%s,\"neverwanted\":%s,\"freecam\":%s,\"playing\":%s,\"points\":%d}",
                                            g_fps, i18n::language().rfind("es", 0) == 0 ? "es" : "en", flag("Player", "God Mode") ? "true" : "false",
                                            flag("Wanted Level", "Never Wanted") ? "true" : "false",
                                            flag("Cinema Camera", "Detached Freecam") ? "true" : "false",
                                            cinema::playing() ? "true" : "false", cinema::points());
            AcquireSRWLockExclusive(&g_lock);
            g_state = s;
            ReleaseSRWLockExclusive(&g_lock);
        }
    }
    if (!g_on) return;
    if (InterlockedExchange(&g_seen, 0) && !g_autoHidden) {
        g_autoHidden = true;  // once: Show QR Code can bring it back for another phone
        g_showQr = false;  // a phone is in: get the code off the screen (and off any stream)
        util::notify("Phone connected");
    }
    std::vector<remotecore::Command> todo;
    AcquireSRWLockExclusive(&g_lock);
    todo.swap(g_queue);
    ReleaseSRWLockExclusive(&g_lock);
    for (const remotecore::Command& c : todo) run(c);
}

void draw() {
    if (!g_on || !g_showQr || ui::hidden() || g_qr.empty()) return;
    const int n = int(g_qr.size()), quiet = 4;
    const float my = ui::PY(7), mx = my / ui::winAspect();
    const float w = mx * float(n + 2 * quiet), h = my * float(n + 2 * quiet);
    const float x = 0.97f - w, y = 0.5f - h * 0.5f;
    ui::rect(x, y, w, h, 0xFFFFFFFF);
    for (int r = 0; r < n; ++r)
        for (int c = 0; c < n;) {
            if (!g_qr[size_t(r)][size_t(c)]) { ++c; continue; }
            int e = c;
            while (e < n && g_qr[size_t(r)][size_t(e)]) ++e;  // one rectangle per run
            ui::rect(x + mx * float(quiet + c), y + my * float(quiet + r), mx * float(e - c), my, 0x000000FF);
            c = e;
        }
    ui::rect(x, y + h, w, ui::PY(44), 0x0D0D10F0);
    ui::text(i18n::tr("Scan with your phone (same Wi-Fi)"), x + w * 0.5f, y + h + ui::PY(13), 0.0125f, 0xFF2D95FF, 1);
    ui::text("http://" + g_host, x + w * 0.5f, y + h + ui::PY(31), 0.0115f, 0xECE9E2FF, 1);
}

int buildMenu() {
    g_menu = ui::create("Remote Menu", "remote");
    ui::get(g_menu).rebuild = [](ui::Menu& m) {
        m.toggle("Remote Menu On", &g_on,
                 "A control page for your phone on your home Wi-Fi: no app, no internet. If Windows asks, allow it (private network recommended).",
                 [] { set(g_on); ui::refresh(); });
        m.noSave();  // a server never starts by itself
        m.toggle("Show QR Code", &g_showQr, "Hides by itself when a phone connects. Anyone who scans it can control the game.");
        if (g_on && g_addresses.size() > 1)
            m.list("Network Address", &g_address, g_addresses, "Change it if the phone can't connect (VPN or virtual adapters).",
                   [] { set(true); ui::refresh(); });
        m.info("Address", "Turning the remote off and on makes a new key: old links stop working.",
               [] { return g_on ? g_host : std::string("-"); });
        m.info("Safety", "Not encrypted: use it at home, not on public Wi-Fi.");
    };
    return g_menu;
}
#endif
}  // namespace remote
