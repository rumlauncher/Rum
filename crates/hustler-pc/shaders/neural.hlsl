// What NVIDIA's neural model is shown of the finished picture, and what becomes of its answer (src/render/neural.rs).
//
//   dxc -T cs_6_6 -E main -Fo neural.dxil neural.hlsl
//
// The model works on a picture of 8 bits as a display shows it, of the size it works at: encode makes that from the engine's. Resolve lays the model's
// change on the engine's picture in linear light: a ratio where it is bright, the change itself near black. Where nothing changed the picture stays exactly.
//
// From Tequila's `neural.hlsl` (GPL-3.0-or-later), which is after Darner's. Without the part for HDR10: there the model rests.

cbuffer Params : register(b0) {
    uint g_mode;   // 0 encode, 1 resolve
    uint g_first;  // where this pass's four views begin
    uint2 g_size;  // the picture's
    uint2 g_work;  // the model's
};

static Texture2D<float4> g_src = ResourceDescriptorHeap[g_first];
static Texture2D<float4> g_shown = ResourceDescriptorHeap[g_first + 1];
static Texture2D<float4> g_given = ResourceDescriptorHeap[g_first + 2];
static RWTexture2D<float4> g_dst = ResourceDescriptorHeap[g_first + 3];
SamplerState g_linear : register(s0);

static const float K = 0.05;

float3 to_linear(float3 v) {
    v = saturate(v);
    return lerp(v / 12.92, pow((v + 0.055) / 1.055, 2.4), step(0.04045, v));
}

float3 to_srgb(float3 v) {
    v = saturate(v);
    return lerp(v * 12.92, 1.055 * pow(max(v, 1e-8), 1.0 / 2.4) - 0.055, step(0.0031308, v));
}

void encode(uint2 at) {
    if (any(at >= g_work)) return;
    if (all(g_size == g_work)) {
        g_dst[at] = float4(g_src.Load(int3(at, 0)).rgb, 1.0);
        return;
    }
    // Four texels of what the pixel covers.
    float2 span = float2(g_size) / float2(g_work);
    float2 centre = (float2(at) + 0.5) * span;
    float3 sum = 0.0;
    [unroll] for (int i = 0; i < 4; ++i) {
        float2 aside = float2((i & 1) ? 0.25 : -0.25, (i & 2) ? 0.25 : -0.25) * span;
        int2 p = clamp(int2(floor(centre + aside)), 0, int2(g_size) - 1);
        sum += to_linear(g_src.Load(int3(p, 0)).rgb);
    }
    g_dst[at] = float4(to_srgb(sum * 0.25), 1.0);
}

void resolve(uint2 at) {
    if (any(at >= g_size)) return;
    float4 source = g_src.Load(int3(at, 0));
    float2 uv = (float2(at) + 0.5) / float2(g_size);
    float3 shown = to_linear(g_shown.SampleLevel(g_linear, uv, 0).rgb);
    float3 given = to_linear(g_given.SampleLevel(g_linear, uv, 0).rgb);
    float3 before = to_linear(source.rgb);
    float3 result = before + (before + K) * (given - shown) / (shown + K);
    // (What the way there and back loses is not the model's change.)
    float3 lost = source.rgb - to_srgb(before);
    g_dst[at] = float4(to_srgb(all(isfinite(result)) ? result : before) + lost, source.a);
}

[numthreads(8, 8, 1)]
void main(uint3 at : SV_DispatchThreadID) {
    if (g_mode == 0) encode(at.xy); else resolve(at.xy);
}
