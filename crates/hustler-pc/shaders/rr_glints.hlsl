// Single glaring points of the picture, held to the light around them before DLSS Ray Reconstruction (src/render/rr/guides.rs).
//
//   dxc -T cs_6_0 -E main -O3 -HV 2021 -Fo rr_glints.dxil rr_glints.hlsl
//
// From Nerr (hustler-pc's rr_guides.hlsl, GPL-3.0-or-later), as a program of its own that reads our normals' guide.
//
// On a surface that goes on around the point (five neighbours or more at its depth) the measure is the third brightest of them, so that one and two
// points that glare go. At an edge it is the second brightest of all eight: wires, window frames and lamps far away stay. The colour stays the same.

// (The first pass's words, and one more.)
cbuffer Constants : register(b0) {
    uint2 size : packoffset(c0.x);
    uint flags : packoffset(c0.z);
    float2 planes : packoffset(c1.z);
    uint strength : packoffset(c13.w); // 1, or 2: closer
};
#define DEPTH_INVERTED 4u

Texture2D<float> depth_in : register(t3);
Texture2D<float4> picture : register(t19);
Texture2D<float4> normals : register(t20); // roughness in alpha
RWTexture2D<float4> calm : register(u10);

static const float FAR = 200.0; // Metres. What is farther away stays as it is.

// (Asked of the bits: a compiler may take isfinite for true.)
float light(float x) {
    return (asuint(x) & 0x7f800000u) != 0x7f800000u && x > 0.0 ? min(x, 65504.0) : 0.0;
}

float3 at(int2 p) {
    float3 c = picture[p].rgb;
    return float3(light(c.r), light(c.g), light(c.b));
}

float away(int2 p) {
    float z = depth_in[p];
    float rz = (flags & DEPTH_INVERTED) != 0u ? z : 1.0 - z;
    return planes.x * planes.y / (planes.x + saturate(rz) * (planes.y - planes.x));
}

[numthreads(16, 16, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (any(id.xy >= size)) {
        return;
    }
    int2 p = int2(id.xy);
    float3 c = at(p);
    float most = max(c.r, max(c.g, c.b));
    float here = away(p);
    if (here < FAR && most > 0.0004) {
        float near_by = max(0.05, 0.02 * here);
        float2 all = 0.0;  // the brightest two
        float3 same = 0.0; // the brightest three at this depth
        uint count = 0;
        for (int y = -1; y <= 1; ++y) {
            for (int x = -1; x <= 1; ++x) {
                int2 q = p + int2(x, y);
                if ((x == 0 && y == 0) || any(q < 0) || any(q >= int2(size))) {
                    continue;
                }
                float3 n = at(q);
                float m = max(n.r, max(n.g, n.b));
                all = m > all.x ? float2(m, all.x) : float2(all.x, max(all.y, m));
                if (abs(away(q) - here) <= near_by) {
                    ++count;
                    same = m > same.x ? float3(m, same.xy) : m > same.y ? float3(same.x, m, same.y) : float3(same.xy, max(same.z, m));
                }
            }
        }
        float around = count >= 5 ? same.z : all.y;
        float rough = saturate((normals[p].a - 0.1) / 0.3);
        float times = strength > 1 ? lerp(1.8, 1.25, rough) : lerp(2.5, 1.5, rough);
        float least = strength > 1 ? lerp(0.005, 0.0006, rough) : lerp(0.008, 0.0012, rough);
        c *= min(1.0, max(around * times, least) / most);
    }
    calm[p] = float4(c, 1.0);
}
