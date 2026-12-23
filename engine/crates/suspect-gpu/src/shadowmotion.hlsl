// SPDX-License-Identifier: GPL-3.0-or-later
// The passes of `shadowmotion.rs`, which says what they are for and whose work they are: LarpCity's
// `fg_shadow_motion` in the form Amelo32's larp gave it (d3b3ea8c3f), with the changes listed there.
// `PASS` picks one. The numbers in capitals are set by `shadowmotion.rs`.
#define RS "RootConstants(num32BitConstants=10, b0), DescriptorTable(SRV(t0, numDescriptors=4), UAV(u0, numDescriptors=1)), StaticSampler(s0, filter=FILTER_MIN_MAG_MIP_LINEAR, addressU=TEXTURE_ADDRESS_CLAMP, addressV=TEXTURE_ADDRESS_CLAMP, addressW=TEXTURE_ADDRESS_CLAMP)"
cbuffer Constants : register(b0) {
    int2 size;       // the part of the textures this frame uses: the render size
    float2 texel;    // one over the size of our textures
    float2 mv_scale; // a vector times it is the move, in render pixels, from a pixel to its place in the last frame
    float reach;     // the rings' radii times this
    uint pad;
    float2 offset;   // the last picture's offset less this one's, in render pixels
};

// What stands where nothing is picked: the largest half, no vector of the title's.
static const float NOTHING = 65504.0;

#if PASS == 0
// The colour's luminance, 5x5 box, as log2: a change of light counts by its ratio, and the noise of ray-traced light
// before Ray Reconstruction denoises it mostly averages out.
Texture2D<float4> color : register(t0);
RWTexture2D<float> luma_out : register(u0);

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    if (any(p >= size)) {
        return;
    }
    float sum = 0.0;
    [unroll] for (int dy = -2; dy <= 2; ++dy) {
        [unroll] for (int dx = -2; dx <= 2; ++dx) {
            float3 c = color.Load(int3(clamp(p + int2(dx, dy), int2(0, 0), size - 1), 0)).rgb;
            // Not `isfinite`, which FXC folds away: a NaN fails every comparison.
            c = (c.x >= 0.0 && c.x < 65504.0 && c.y >= 0.0 && c.y < 65504.0 && c.z >= 0.0 && c.z < 65504.0) ? c : float3(0.0, 0.0, 0.0);
            sum += dot(c, float3(0.2126, 0.7152, 0.0722));
        }
    }
    luma_out[p] = log2(sum / 25.0 + 1e-4);
}

#elif PASS == 1 || PASS == 2
// 1 tries the title's vectors of the pixels around. 2 tries what the pass before it picked there, where that picked nothing:
// a long shadow's far end goes with its near one.
Texture2D<float> luma_now : register(t0);
Texture2D<float> luma_last : register(t1);
Texture2D<float2> vectors : register(t2);
Texture2D<float2> picks : register(t3);
RWTexture2D<float2> picked_out : register(u0);
SamplerState linear_clamp : register(s0);

static const float2 DIRS[16] = {
    float2(1.0, 0.0), float2(0.7071, 0.7071), float2(0.0, 1.0), float2(-0.7071, 0.7071),
    float2(-1.0, 0.0), float2(-0.7071, -0.7071), float2(0.0, -1.0), float2(0.7071, -0.7071),
    float2(0.9239, 0.3827), float2(0.3827, 0.9239), float2(-0.3827, 0.9239), float2(-0.9239, 0.3827),
    float2(-0.9239, -0.3827), float2(-0.3827, -0.9239), float2(0.3827, -0.9239), float2(0.9239, -0.3827)
};
static const float RADII[RADII_COUNT] = RADII_LIST;

// The 3x3 patch, 3 pixels apart: its middle first and its corners last, so that a poor match ends early.
static const int2 PATCH[9] = {
    int2(0, 0), int2(-3, 0), int2(3, 0), int2(0, -3), int2(0, 3), int2(-3, -3), int2(3, -3), int2(-3, 3), int2(3, 3)
};

bool inside(float2 at) {
    return all(at >= 0.0) && all(at < float2(size));
}

float then_at(int2 q, float2 move) {
    float2 at = clamp(float2(q) + 0.5 + move + offset, 0.5, float2(size) - 0.5);
    return luma_last.SampleLevel(linear_clamp, at * texel, 0.0);
}

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    if (any(p >= size)) {
        return;
    }
#if PASS == 2
    float2 before = picks.Load(int3(p, 0));
    picked_out[p] = before;
    if (before.x != NOTHING) {
        return;
    }
#else
    picked_out[p] = float2(NOTHING, NOTHING);
#endif
    float2 own_raw = vectors.Load(int3(p, 0));
    float2 own = own_raw * mv_scale;
    float2 centre = float2(p) + 0.5;
    if (!(abs(own.x) < 16384.0 && abs(own.y) < 16384.0) || !inside(centre + own)) {
        return;
    }
    int2 at[9];
    float now[9];
    float own_sum = 0.0;
    uint i;
    [unroll] for (i = 0; i < 9; ++i) {
        at[i] = clamp(p + PATCH[i], int2(0, 0), size - 1);
        now[i] = luma_now.Load(int3(at[i], 0));
        own_sum += abs(now[i] - then_at(at[i], own));
    }
    if (own_sum < MISMATCH * 9.0) {
        return; // Its own vector explains it.
    }
    float best = min(own_sum * BETTER, MATCH * 9.0);
    float2 best_raw = float2(NOTHING, NOTHING);
    float2 tried = own;
    [loop] for (uint r = 0; r < RADII_COUNT; ++r) {
        float radius = RADII[r] * reach;
        uint directions = RADII[r] >= WIDE ? 16 : 8;
        [loop] for (uint d = 0; d < directions; ++d) {
            int2 q = p + int2(round(DIRS[d] * radius));
            if (any(q < 0) || any(q >= size)) {
                continue;
            }
#if PASS == 2
            float2 raw = picks.Load(int3(q, 0));
            if (raw.x == NOTHING) {
                continue;
            }
#else
            float2 raw = vectors.Load(int3(q, 0));
#endif
            float2 move = raw * mv_scale;
            // Moves with the pixel, or is what the one before it was, or leads out of the picture.
            if (!(abs(move.x) < 16384.0 && abs(move.y) < 16384.0) || distance(move, own) < DIFFERENT
                || all(move == tried) || !inside(centre + move)) {
                continue;
            }
            tried = move;
            float sum = abs(now[0] - then_at(at[0], move));
            if (sum >= best) {
                continue;
            }
            [unroll] for (i = 1; i < 5; ++i) {
                sum += abs(now[i] - then_at(at[i], move));
            }
            if (sum >= best) {
                continue;
            }
            [unroll] for (i = 5; i < 9; ++i) {
                sum += abs(now[i] - then_at(at[i], move));
            }
            if (sum < best) {
                best = sum;
                best_raw = raw;
            }
        }
    }
    if (best_raw.x == NOTHING) {
        return;
    }
    // Ground the caster itself covered in the last frame and that shows again is no shadow: where the pixel was then,
    // the caster was, and a caster there then is, now, one move further. The generators know such places by the depth and
    // take them from this frame; with the caster's vector they would drag the ground behind it.
    float2 caster = centre + own - best_raw * mv_scale;
    [unroll] for (i = 0; i < 5; ++i) {
        int2 q = int2(floor(caster)) + PATCH[i];
        if (all(q >= 0) && all(q < size) && distance(vectors.Load(int3(q, 0)) * mv_scale, best_raw * mv_scale) < DIFFERENT) {
            return;
        }
    }
    picked_out[p] = best_raw;
}

#else
// The picks, kept only where most of the 3x3 around the pixel picked the same move: a lone pick is noise,
// and frame generation would warp it apart from its neighbours.
Texture2D<float2> picked : register(t0);
RWTexture2D<float2> vectors_out : register(u0);

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    if (any(p >= size)) {
        return;
    }
    float2 mine = picked.Load(int3(p, 0));
    if (mine.x == NOTHING) {
        return;
    }
    uint agree = 0;
    [unroll] for (int dy = -1; dy <= 1; ++dy) {
        [unroll] for (int dx = -1; dx <= 1; ++dx) {
            float2 other = picked.Load(int3(clamp(p + int2(dx, dy), int2(0, 0), size - 1), 0));
            if (other.x != NOTHING && distance(other * mv_scale, mine * mv_scale) < DIFFERENT) {
                ++agree;
            }
        }
    }
    if (agree >= AGREE) {
        vectors_out[p] = mine;
    }
}
#endif
