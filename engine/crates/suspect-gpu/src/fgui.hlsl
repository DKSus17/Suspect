// The pieces of the title's interface plane that moved between two of its frames, for the frames generated between
// them (`fgui.rs` says what for and by which rules). Each PASS is one compute shader.
//
// The plane is cut into cells of a few texels. A piece is a set of cells with something in them that touch, or nearly
// do: a word, a line of text, a marker with its distance. Pieces are told apart in every plane (CELLS to GATHER); then
// each of this plane is looked for among the pieces of the plane before (MATCH), and what is not beyond doubt is left
// where it is (SETTLE to GATE).

#define MOST 256            // pieces told apart; with more in a plane nothing moves
#define NONE 0xffffffffu
#define PIECE 16            // values of a piece
#define MINX 0
#define MINY 1
#define MAXX 2
#define MAXY 3
#define SUM 4               // red, green, blue and alpha, each cell's mean in 1023 steps
#define AT 8                // the places of its cells, by their weight; and the weights
#define WEIGHT 10
#define CELLS 11
#define SCALE 1023.0

// Written as in `fgui.rs` (`MOVE`): a piece's box in cells, its way back to the plane before, and what became of it.
struct Move {
    uint4 box;
    float2 back;
    uint state;             // 0 left as it is, 1 moved, 2 unmoved in the plane before, 3 left: two could be it
    uint veto;
    uint twin;              // the piece of the plane before; and the other that could be it
    float cost;
    uint other;
    uint pad;
};

cbuffer C : register(b0) {
    uint2 size;             // texels of the plane
    uint2 grid;             // cells
    uint cell;              // texels of a cell's side, even
    uint steps;             // frames generated between the two planes
    uint has_before;
    uint pad0;
    float4 far0;            // a far point's place in the frame before, from its place in this one: rows of a 3x3
    float4 far1;
    float4 far2;            // (w: 1 if the camera of both frames is known)
};

Texture2D<float4> plane : register(t0);
SamplerState lin : register(s0);
StructuredBuffer<uint2> cells_before : register(t1);
StructuredBuffer<uint> pieces_before : register(t2);
RWStructuredBuffer<uint2> cells : register(u0);
globallycoherent RWStructuredBuffer<uint> label : register(u1);
RWStructuredBuffer<uint> map : register(u2);           // a cell's piece, from 1; 0: nothing there
RWStructuredBuffer<uint> pieces : register(u3);        // [0] how many; the pieces from [PIECE]
RWStructuredBuffer<Move> moves : register(u4);         // [MOST]: state 1 if anything is drawn moved

// ("&&" and "?:" read both their sides here, so every index is held to what there is, whether it is asked for or not)
uint last() { return grid.x * grid.y - 1; }
uint at(int2 c) { c = clamp(c, 0, int2(grid) - 1); return uint(c.y) * grid.x + uint(c.x); }
bool inside(int2 c) { return all(c >= 0) && all(c < int2(grid)); }
uint nth(uint n) { return min(n, MOST) * PIECE; }
uint2 pack(float4 v) { uint4 q = uint4(saturate(v) * 65535.0 + 0.5); return uint2(q.x | q.y << 16, q.z | q.w << 16); }
float4 unpack(uint2 p) { return float4(p.x & 0xffff, p.x >> 16, p.y & 0xffff, p.y >> 16) / 65535.0; }
bool some(float4 v) { return dot(v, 1.0) > 0.016; }

// Of a plane covered to this share or more nothing is told apart: a menu.
bool menu() { return float(pieces[1]) > 0.4 * float(grid.x * grid.y); }

#if PASS == 0 // CELLS: each cell's mean, and how many have something in them
groupshared uint g_some;
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID, uint t : SV_GroupIndex) {
    if (t == 0) g_some = 0;
    GroupMemoryBarrierWithGroupSync();
    float4 mean = 0.0;
    int taps = int(cell) / 2;
    float4 sum = 0.0;
    for (int y = 0; y < taps; ++y)
        for (int x = 0; x < taps; ++x) {
            float2 p = float2(id.xy * cell) + float2(x, y) * 2.0 + 1.0;
            if (all(p < float2(size))) sum += plane.SampleLevel(lin, p / float2(size), 0.0);
        }
    mean = sum / float(taps * taps);
    if (all(id.xy < grid)) {
        cells[at(id.xy)] = pack(mean);
        if (some(mean)) InterlockedAdd(g_some, 1);
    }
    GroupMemoryBarrierWithGroupSync();
    if (t == 0 && g_some > 0) InterlockedAdd(pieces[1], g_some);
}

#elif PASS == 1 // MARK: the cells with something in or beside them; those of a group that touch are one piece already
groupshared uint g_name[64];
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID, uint t : SV_GroupIndex) {
    int2 c = int2(id.xy);
    bool here = all(id.xy < grid);
    bool near = false;
    if (here && !menu())
    for (int y = -1; y <= 1; ++y)
        for (int x = -2; x <= 2; ++x) {
            int2 q = c + int2(x, y);
            if (inside(q) && some(unpack(cells[at(q)]))) near = true;
        }
    g_name[t] = near ? at(c) : NONE;
    GroupMemoryBarrierWithGroupSync();
    int2 own = int2(t % 8, t / 8);
    [loop] for (int k = 0; k < 8; ++k) {
        uint least = g_name[t];
        if (least != NONE)
            for (int j = 0; j < 9; ++j) {
                int2 q = own + int2(j % 3 - 1, j / 3 - 1);
                uint name = g_name[uint(clamp(q.y, 0, 7) * 8 + clamp(q.x, 0, 7))];
                if (all(q == clamp(q, 0, 7))) least = min(least, name);
            }
        GroupMemoryBarrierWithGroupSync();
        g_name[t] = least;
        GroupMemoryBarrierWithGroupSync();
    }
    if (here) {
        label[at(c)] = g_name[t];
        map[at(c)] = 0;
    }
}

#elif PASS == 2 // JOIN: cells that touch, of one piece (union-find: the least index of a piece is its name)
uint root(uint a) {
    [loop] for (uint k = 0; k < 4096; ++k) {
        uint up = min(label[a], last());
        if (up == a) break;
        a = up;
    }
    return a;
}
void join(uint a, uint b) {
    [loop] for (uint k = 0; k < 256; ++k) {
        a = root(a);
        b = root(b);
        if (a == b) break;
        uint low = min(a, b), high = max(a, b), was;
        InterlockedMin(label[high], low, was);
        if (was == high) break;
        a = min(was, last());
        b = low;
    }
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= grid)) return;
    int2 c = int2(id.xy);
    uint own = at(c);
    if (label[own] == NONE) return;
    static const int2 beside[4] = { int2(-1, 0), int2(0, -1), int2(-1, -1), int2(1, -1) };
    [loop] for (int k = 0; k < 4; ++k) {
        int2 q = c + beside[k];
        uint name = label[at(q)];
        if (inside(q) && name != NONE && name != label[own]) join(own, at(q));
    }
}

#elif PASS == 3 // NAME: each cell knows its piece's name; the counts are cleared
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= grid)) return;
    uint own = at(id.xy);
    uint a = label[own];
    if (a == NONE) return;
    [loop] for (uint k = 0; k < 4096; ++k) {
        uint up = min(label[a], last());
        if (up == a) break;
        a = up;
    }
    label[own] = a;
}

#elif PASS == 4 // CLEAR
[numthreads(64, 1, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (id.x > MOST) return;
    uint base = id.x * PIECE;
    for (uint k = 0; k < PIECE; ++k) pieces[base + k] = 0;
    if (id.x > 0) { pieces[base + MINX] = NONE; pieces[base + MINY] = NONE; }
    moves[id.x] = (Move)0;
}

#elif PASS == 5 // NUMBER: the pieces, in any order
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= grid)) return;
    uint own = at(id.xy);
    if (label[own] != own) return;
    uint n;
    InterlockedAdd(pieces[0], 1, n);
    map[own] = min(n + 1, MOST + 1);
}

#elif PASS == 6 // GATHER: what each piece has
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= grid)) return;
    uint own = at(id.xy);
    uint name = label[own];
    if (name == NONE) return;
    uint n = map[min(name, last())];
    if (name != own) map[own] = n;
    if (n > MOST) return;
    uint b = nth(n);
    InterlockedMin(pieces[b + MINX], id.x);
    InterlockedMin(pieces[b + MINY], id.y);
    InterlockedMax(pieces[b + MAXX], id.x);
    InterlockedMax(pieces[b + MAXY], id.y);
    float4 v = unpack(cells[own]);
    if (!some(v)) return;
    uint4 q = uint4(v * SCALE + 0.5);
    uint w = uint(dot(v, 0.25) * SCALE + 0.5);
    [unroll] for (uint k = 0; k < 4; ++k) InterlockedAdd(pieces[b + SUM + k], q[k]);
    InterlockedAdd(pieces[b + AT], w * id.x);
    InterlockedAdd(pieces[b + AT + 1], w * id.y);
    InterlockedAdd(pieces[b + WEIGHT], w);
    InterlockedAdd(pieces[b + CELLS], 1);
}

#elif PASS == 7 // MATCH: one group a piece: the one it was in the plane before, and how far off
struct Piece { uint4 box; float4 sum; float2 mid; float weight; float cells; };
Piece take(uint4 box, uint4 sum, uint4 rest) {
    Piece p;
    p.box = box;
    p.sum = float4(sum);
    p.mid = float2(rest.xy) / max(float(rest.z), 1.0);
    p.weight = float(rest.z);
    p.cells = float(rest.w);
    return p;
}
#define TAKE(from, n) take(uint4(from[nth(n)], from[nth(n) + 1], from[nth(n) + 2], from[nth(n) + 3]), \
    uint4(from[nth(n) + 4], from[nth(n) + 5], from[nth(n) + 6], from[nth(n) + 7]), \
    uint4(from[nth(n) + 8], from[nth(n) + 9], from[nth(n) + 10], from[nth(n) + 11]))
float4 old(int2 c) { return inside(c) ? unpack(cells_before[at(c)]) : 0.0; }
float4 old_at(float2 p) {
    int2 c = int2(floor(p));
    float2 f = p - float2(c);
    return lerp(lerp(old(c), old(c + int2(1, 0)), f.x), lerp(old(c + int2(0, 1)), old(c + int2(1, 1)), f.x), f.y);
}
float4 new_at(float2 p) {
    int2 c = int2(floor(p));
    float2 f = p - float2(c);
    float4 a = inside(c) ? unpack(cells[at(c)]) : 0.0, b = inside(c + int2(1, 0)) ? unpack(cells[at(c + int2(1, 0))]) : 0.0;
    float4 d = inside(c + int2(0, 1)) ? unpack(cells[at(c + int2(0, 1))]) : 0.0, e = inside(c + 1) ? unpack(cells[at(c + 1)]) : 0.0;
    return lerp(lerp(a, b, f.x), lerp(d, e, f.x), f.y);
}
bool alike(Piece a, Piece b) {
    float2 da = float2(a.box.zw - a.box.xy + 1), db = float2(b.box.zw - b.box.xy + 1);
    if (any(abs(da - db) > 2.0 + 0.06 * da)) return false;
    return dot(abs(a.sum - b.sum), 1.0) < 0.12 * dot(a.sum, 1.0);
}
// Where a far point at cell `c` was, less where it is.
float2 camera(float2 c) {
    if (far2.w < 0.5) return 0.0;
    float2 p = (c + 0.5) / float2(grid) * float2(2.0, -2.0) + float2(-1.0, 1.0);
    float3 q = p.x * far0.xyz + p.y * far1.xyz + far2.xyz;
    if (q.z < 1e-6) return 0.0;
    float2 was = (q.xy / q.z - float2(-1.0, 1.0)) * float2(0.5, -0.5) * float2(grid) - 0.5;
    return clamp(was - c, -float2(grid), float2(grid));
}
groupshared uint g_best;
groupshared uint g_next;
groupshared uint g_off[9];
groupshared float2 g_way;
#define FAR 0xffffffffu
uint key(float cost, uint n) { return uint(min(cost, 8000.0) * 256.0) << 9 | n; }
float cost_of(uint k) { return float(k >> 9) / 256.0; }

// The cells of piece `n` that this thread looks at: what they differ by from the plane before at nine ways round
// `way`, or at none.
void look(uint n, uint4 box, uint t, float2 way, float reach) {
    float own[9] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };
    uint2 s = box.zw - box.xy + 1;
    [loop] for (uint i = t; i < min(s.x * s.y, 8192); i += 64) {
        int2 c = int2(box.xy) + int2(i % s.x, i / s.x);
        if (map[at(c)] != n) continue;
        [loop] for (int k = 0; k < 9; ++k) {
            // What a way has over whole cells is shared by the two, so that both are as soft and only a change counts.
            float2 w = way + reach * float2(k % 3 - 1, k / 3 - 1);
            float2 half_ = 0.5 * (w - round(w));
            own[k] += dot(abs(old_at(float2(c) + round(w) + half_) - new_at(float2(c) - half_)), 1.0);
        }
    }
    [unroll] for (int k = 0; k < 9; ++k) InterlockedAdd(g_off[k], uint(own[k] * SCALE + 0.5));
}

[numthreads(64, 1, 1)] void main(uint3 group : SV_GroupID, uint t : SV_GroupIndex) {
    uint n = group.x + 1;
    if (t == 0) {
        g_best = FAR;
        g_next = FAR;
        g_way = 0.0;
        for (uint k = 0; k < 9; ++k) g_off[k] = 0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint count = pieces[0], count_before = has_before != 0 ? pieces_before[0] : 0;
    bool run = has_before != 0 && n <= count && count <= MOST && count_before <= MOST;
    Piece a = TAKE(pieces, run ? n : 1);
    uint2 s = run ? a.box.zw - a.box.xy + 1 : uint2(1, 1);
    // Too large for a marker, or a closed box of some size (a map, a menu): left as it is.
    bool fits = run && a.weight > 0.0 && all(float2(s) < float2(grid) * 0.16) && !(a.sum.w > 0.8 * SCALE * float(s.x * s.y) && s.x * s.y > 600);
    float2 seen = camera(a.mid);
    float reach = float(grid.x) * 0.1;
    if (fits) {
        // The nearest alike piece to where it is, or to where the camera's own movement had it.
        [loop] for (uint m = t + 1; m <= count_before; m += 64) {
            Piece b = TAKE(pieces_before, m);
            if (!alike(a, b)) continue;
            float2 e = b.mid - a.mid;
            float cost = min(length(e), length(e - seen));
            if (cost < reach) InterlockedMin(g_best, key(cost, m));
        }
    }
    GroupMemoryBarrierWithGroupSync();
    uint best = g_best;
    if (fits && best != FAR) {
        [loop] for (uint m = t + 1; m <= count_before; m += 64) {
            if (m == (best & 511)) continue;
            Piece b = TAKE(pieces_before, m);
            if (!alike(a, b)) continue;
            float2 e = b.mid - a.mid;
            InterlockedMin(g_next, key(min(length(e), length(e - seen)), m));
        }
    }
    // What it differs by with no movement; the same place and look is no movement at all.
    if (fits) look(n, a.box, t, 0.0, 0.0);
    GroupMemoryBarrierWithGroupSync();
    float still = float(g_off[0]) / SCALE;
    float mass = dot(a.sum, 1.0) / SCALE;
    bool unmoved = fits && still < 0.03 * mass + 0.01;
    bool sure = fits && !unmoved && best != FAR && (g_next == FAR || cost_of(g_next) > 2.0 * cost_of(best) + 2.0);
    float2 way = 0.0;
    if (sure) {
        Piece b = TAKE(pieces_before, best & 511);
        way = b.mid - a.mid;
    }
    // The middles of a piece whose look did not change say best how far it went, finer than a cell; where its look did
    // (a digit), the way with the least left over.
    float2 middle = way;
    float left = 1e30, first = 1e30;
    [unroll] for (int round = 0; round < 3; ++round) {
        float step = round == 0 ? 0.5 : round == 1 ? 0.25 : 0.125;
        GroupMemoryBarrierWithGroupSync();
        if (t < 9) g_off[t] = 0;
        GroupMemoryBarrierWithGroupSync();
        if (sure) look(n, a.box, t, way, step);
        GroupMemoryBarrierWithGroupSync();
        uint pick = 4;
        for (uint k = 0; k < 9; ++k) if (g_off[k] < g_off[pick]) pick = k;
        left = float(g_off[pick]) / SCALE;
        if (round == 0) first = float(g_off[4]) / SCALE;
        way += step * float2(int(pick % 3) - 1, int(pick / 3) - 1);
    }
    if (t != 0) return;
    if (first <= 1.25 * left + 0.02 * mass) { way = middle; left = first; }
    Move o = (Move)0;
    o.box = a.box;
    if (unmoved) {
        o.state = 2;
        // It keeps its twin: no other piece came from there.
        uint near = best != FAR && cost_of(best) < 1.0 ? best & 511 : 0;
        o.twin = near;
    } else if (sure && left < 0.35 * mass && left < 0.5 * still && length(way) > 0.2) {
        o.state = 1;
        o.back = way;
        o.twin = best & 511;
        o.cost = left / mass;
    } else if (fits && !sure && best != FAR && g_next != FAR) {
        o.state = 3;
        o.twin = best & 511;
        o.other = g_next & 511;
    }
    if (n <= min(count, MOST)) moves[min(n - 1, MOST)] = o;
}

#elif PASS == 8 // SETTLE: two pieces that would come from the same one stay
[numthreads(64, 1, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= min(pieces[0], MOST) || moves[id.x].state != 1) return;
    uint twin = moves[id.x].twin;
    [loop] for (uint k = 0; k < min(pieces[0], MOST); ++k) {
        Move o = moves[k];
        if (k != id.x && o.state != 0 && (o.twin == twin || (o.state == 3 && o.other == twin))) { moves[id.x].veto = 1; return; }
    }
}

#elif PASS == 9 // COMPANY: beside a piece that changed and is not moved, a piece stays: a marker goes with its text
[numthreads(64, 1, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (id.x >= min(pieces[0], MOST) || moves[id.x].state != 1 || moves[id.x].veto != 0) return;
    uint4 a = moves[id.x].box;
    [loop] for (uint k = 0; k < min(pieces[0], MOST); ++k) {
        Move o = moves[k];
        if (k == id.x || o.state == 2 || (o.state == 1 && o.veto == 0)) continue;
        if (all(int2(o.box.xy) <= int2(a.zw) + 3) && all(int2(a.xy) <= int2(o.box.zw) + 3)) { moves[id.x].veto = 1; return; }
    }
}

#elif PASS == 10 // LAND: a piece stays that would be drawn over another that stays
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= grid)) return;
    uint n = map[at(id.xy)];
    if (n == 0 || n > MOST) return;
    Move o = moves[min(n - 1, MOST)];
    if (o.state != 1 || o.veto != 0 || !some(unpack(cells[at(id.xy)]))) return;
    [loop] for (uint k = 1; k <= min(steps, 5); ++k) {
        int2 q = int2(round(float2(id.xy) + o.back * (1.0 - float(k) / float(steps + 1))));
        if (!inside(q)) continue;
        uint there = map[at(q)];
        if (there == 0 || there == n || !some(unpack(cells[at(q)]))) continue;
        Move other = moves[min(there - 1, MOST)];
        if (there <= MOST && other.state == 1 && other.veto == 0) continue;
        InterlockedOr(moves[min(n - 1, MOST)].veto, 1);
        return;
    }
}

#elif PASS == 11 // GATE: a plane that is a menu, or moves as a whole, is left as it is
[numthreads(1, 1, 1)] void main() {
    uint count = pieces[0];
    float full = float(pieces[1]), area = 0.0;
    uint moving = 0;
    [loop] for (uint k = 0; k < min(count, MOST); ++k) {
        if (moves[k].state != 1 || moves[k].veto != 0) moves[k].state = 0;
        if (moves[k].state == 1) {
            uint4 b = moves[k].box;
            area += float((b.z - b.x + 1) * (b.w - b.y + 1));
            ++moving;
        }
    }
    float all_ = float(grid.x * grid.y);
    bool on = has_before != 0 && count <= MOST && moving > 0 && moving <= 32 && area < 0.12 * all_;
    if (!on) [loop] for (uint j = 0; j < min(count, MOST); ++j) moves[j].state = 0;
    Move o = (Move)0;
    o.state = on ? 1 : 0;
    o.twin = moving;
    o.cost = full / all_;
    o.other = count;
    o.pad = uint(area);
    moves[MOST] = o;
}
#endif
