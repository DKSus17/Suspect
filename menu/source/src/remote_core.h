// Bogdy Menu - Phone Remote, the part with no sockets and no game: HTTP parsing, the key check, the command
// allow-list and the answers. tests/unit/unit.cpp exercises it.
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <string>

namespace remotecore {

constexpr size_t kMaxRequest = 4096;
constexpr size_t kMaxBody = 64;

struct Request {
    std::string method, path, host, key, body;
};

enum class Parse { Incomplete, Bad, Ok };

inline std::string lowerAscii(std::string s) {
    for (char& c : s)
        if (c >= 'A' && c <= 'Z') c = char(c - 'A' + 'a');
    return s;
}

inline Parse parse(const std::string& in, Request* out) {
    if (in.size() > kMaxRequest) return Parse::Bad;
    const size_t end = in.find("\r\n\r\n");
    if (end == std::string::npos) return Parse::Incomplete;
    *out = Request{};
    const size_t line = in.find("\r\n");
    const std::string first = in.substr(0, line);
    const size_t a = first.find(' '), b = first.rfind(' ');
    if (a == std::string::npos || b == a) return Parse::Bad;
    out->method = first.substr(0, a);
    out->path = first.substr(a + 1, b - a - 1);
    if (first.compare(b + 1, 7, "HTTP/1.") != 0) return Parse::Bad;
    if (out->method != "GET" && out->method != "POST") return Parse::Bad;

    size_t length = 0;
    bool haveLength = false, haveHost = false, haveKey = false;
    for (size_t p = line + 2; p < end;) {
        const size_t e = in.find("\r\n", p);
        const std::string h = in.substr(p, e - p);
        p = e + 2;
        const size_t colon = h.find(':');
        if (colon == std::string::npos || colon == 0) return Parse::Bad;
        const std::string name = lowerAscii(h.substr(0, colon));
        size_t v = colon + 1;
        while (v < h.size() && (h[v] == ' ' || h[v] == '\t')) ++v;
        std::string value = h.substr(v);
        while (!value.empty() && (value.back() == ' ' || value.back() == '\t')) value.pop_back();
        if (name == "host") {
            if (haveHost) return Parse::Bad;
            haveHost = true;
            out->host = value;
        } else if (name == "x-bogdy-key") {
            if (haveKey) return Parse::Bad;
            haveKey = true;
            out->key = value;
        } else if (name == "content-length") {
            if (haveLength || value.empty() || value.size() > 4) return Parse::Bad;
            for (char c : value)
                if (c < '0' || c > '9') return Parse::Bad;
            haveLength = true;
            length = size_t(std::atoi(value.c_str()));
        } else if (name == "transfer-encoding") {
            return Parse::Bad;
        }
    }
    if (length > kMaxBody) return Parse::Bad;
    if (in.size() < end + 4 + length) return Parse::Incomplete;
    out->body = in.substr(end + 4, length);
    return Parse::Ok;
}

// Same time whatever the first wrong character is.
inline bool sameKey(const std::string& a, const std::string& b) {
    if (b.empty() || a.size() != b.size()) return false;
    unsigned diff = 0;
    for (size_t i = 0; i < a.size(); ++i) diff |= unsigned(static_cast<unsigned char>(a[i]) ^ static_cast<unsigned char>(b[i]));
    return diff == 0;
}

// Home and loopback addresses only (host byte order).
inline bool privateIPv4(uint32_t ip) {
    return (ip >> 24) == 10 || (ip >> 24) == 127 || (ip >> 20) == 0xAC1 /* 172.16/12 */ || (ip >> 16) == 0xC0A8 /* 192.168/16 */ ||
           (ip >> 16) == 0xA9FE /* 169.254/16 */;
}

// The only things a phone can ask for, each with its argument's range.
enum class Cmd { God, NeverWanted, ClearWanted, Heal, Repair, Hour, Weather, Slow, SceneApply, SceneSave, Freecam, CamAdd, CamPlay, CamStop, CamClear };
struct CmdInfo {
    const char* name;
    Cmd cmd;
    int min, max;
};
constexpr CmdInfo kCommands[] = {
    {"god", Cmd::God, 0, 0},           {"neverwanted", Cmd::NeverWanted, 0, 0}, {"clearwanted", Cmd::ClearWanted, 0, 0},
    {"heal", Cmd::Heal, 0, 0},         {"repair", Cmd::Repair, 0, 0},           {"hour", Cmd::Hour, 0, 23},
    {"weather", Cmd::Weather, 0, 10},  {"slow", Cmd::Slow, 0, 3},               {"scene", Cmd::SceneApply, 0, 7},
    {"savescene", Cmd::SceneSave, 4, 7}, {"freecam", Cmd::Freecam, 0, 0},       {"camadd", Cmd::CamAdd, 0, 0},
    {"camplay", Cmd::CamPlay, 0, 0},   {"camstop", Cmd::CamStop, 0, 0},         {"camclear", Cmd::CamClear, 0, 0},
};

struct Command {
    Cmd cmd;
    int arg;
};

// "name" or "name N".
inline bool parseCommand(const std::string& body, Command* out) {
    const size_t sp = body.find(' ');
    const std::string name = body.substr(0, sp);
    int arg = 0;
    if (sp != std::string::npos) {
        const std::string n = body.substr(sp + 1);
        if (n.empty() || n.size() > 3) return false;
        for (char c : n)
            if (c < '0' || c > '9') return false;
        arg = std::atoi(n.c_str());
    }
    for (const CmdInfo& c : kCommands)
        if (name == c.name) {
            if (arg < c.min || arg > c.max) return false;
            *out = Command{c.cmd, arg};
            return true;
        }
    return false;
}

inline std::string response(int status, const char* type, const std::string& body) {
    const char* text = status == 200 ? "OK" : status == 204 ? "No Content" : status == 403 ? "Forbidden" : status == 404 ? "Not Found" : "Bad Request";
    std::string r = "HTTP/1.1 " + std::to_string(status) + " " + text + "\r\n";
    if (!body.empty()) r += std::string("Content-Type: ") + type + "\r\n";
    r += "Content-Length: " + std::to_string(body.size()) +
         "\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n"
         "Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; "
         "frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n";
    return r + body;
}

struct Result {
    std::string reply;
    bool authorised = false;
    bool hasCommand = false;
    Command command{Cmd::Heal, 0};
};

// host: "ip:port" as the QR code gave it (a page on another name pointing here is refused). The page itself
// carries no secret: the key stays in the URL fragment, which browsers never send.
inline Result handle(const Request& q, const std::string& host, const std::string& key, const std::string& page,
                     const std::string& stateJson) {
    Result r;
    if (q.host != host) {
        r.reply = response(403, "text/plain", "wrong host");
        return r;
    }
    if (q.method == "GET" && q.path == "/") {
        r.reply = response(200, "text/html; charset=utf-8", page);
        return r;
    }
    const bool state = q.method == "GET" && q.path == "/state";
    const bool cmd = q.method == "POST" && q.path == "/cmd";
    if (!state && !cmd) {
        r.reply = response(404, "text/plain", "not found");
        return r;
    }
    if (!sameKey(q.key, key)) {
        r.reply = response(403, "text/plain", "wrong key");
        return r;
    }
    r.authorised = true;
    if (state) {
        r.reply = response(200, "application/json", stateJson);
    } else if (parseCommand(q.body, &r.command)) {
        r.hasCommand = true;
        r.reply = response(204, "text/plain", "");
    } else {
        r.reply = response(400, "text/plain", "unknown command");
    }
    return r;
}

inline std::string jsonString(const std::string& s) {
    std::string o = "\"";
    for (char c : s) {
        if (c == '"' || c == '\\') o += '\\', o += c;
        else if (static_cast<unsigned char>(c) < 0x20) o += ' ';
        else o += c;
    }
    return o + "\"";
}

}  // namespace remotecore
