#ifndef LARP_RT_FACE_INCLUDED
#define LARP_RT_FACE_INCLUDED

// Fidelity's own renderer keeps the face vector of every triangle rays can hit. This one keeps the triangle's three
// corners (shaders/rays.hlsl), and the vector is worked out here, in the same steps
// (Fidelity's crates/larp-gpu/src/rt.rs, TRIANGLES).
//
// A copy begins with the number of its geometries G, then for each its first triangle, then the number of all
// triangles; from byte 4 (G + 2) on 36 bytes a triangle: its corners in index order. Read only.
// Or it begins with a nought, then the same words, and then come 4 bytes a triangle: its normal (`normals` in rays.hlsl). A place among
// those has bit 0 set.
// Root views have no bounds, so each place is tested first.
RWByteAddressBuffer rt_pool : register(u254, space1);
#define RT_NONE 4294967295u

uint rt_triangle(uint copy, uint geometry, uint primitive)
{
    if (copy == RT_NONE)
        return RT_NONE;
    uint geometries = rt_pool.Load(copy);
    bool normals = geometries == 0u;
    if (normals)
    {
        copy += 4u;
        geometries = rt_pool.Load(copy);
    }
    if (geometry >= geometries)
        return RT_NONE;
    uint2 first = rt_pool.Load2(copy + 4u + 4u * geometry);
    if (primitive >= first.y - first.x)
        return RT_NONE;
    return copy + 4u * (geometries + 2u) + (normals ? 4u : 36u) * (first.x + primitive) + (normals ? 1u : 0u);
}

float3 rt_unit_edge(float3 delta)
{
    precise float l2 = delta.z * delta.z + (delta.x * delta.x + delta.y * delta.y);
    precise float3 unit = delta * rsqrt(l2);
    return unit;
}

// Only for a valid rt_triangle result.
// (Every program here makes it one long first, so a normal does as well.)
float3 rt_face(uint at)
{
    if ((at & 1u) != 0u)
    {
        uint w = rt_pool.Load(at - 1u);
        if (w == 0x80008000u)
            return 0.0f;
        float2 o = float2(int(w << 16) >> 16, int(w) >> 16) / 32767.0f;
        float3 f = float3(o, 1.0f - abs(o.x) - abs(o.y));
        float t = saturate(-f.z);
        f.xy += select(f.xy >= 0.0f, -t, t);
        return f;
    }
    float3 p0 = asfloat(rt_pool.Load3(at));
    float3 p1 = asfloat(rt_pool.Load3(at + 12u));
    float3 p2 = asfloat(rt_pool.Load3(at + 24u));
    precise float3 a = rt_unit_edge(p1 - p0);
    precise float3 b = rt_unit_edge(p2 - p0);
    precise float3 neg = (-0.0f) - a.zxy * b.yzx;
    precise float3 n = a.yzx * b.zxy + neg;
    return n;
}

#endif
