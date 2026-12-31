// Shader maskot. Setelah mengubahnya, jalankan `cargo test rebuild_shaders -- --ignored`.
cbuffer Draw : register(b0) {
    row_major float4x4 clip;
    row_major float4x4 world;
    float4 color;    // kepekatan di w
    float4 emissive; // ayunan syal di w
    float4 tip;      // ujung bulu
    float4 extra;    // dua ukuran bahan, kekasaran, kelogaman
    float4 flags;    // bahan, dipetakan nadanya, bergambar
    float4 place;    // titik tengah bentuk dan jangkauannya
    float4 cell;     // geseran dan lebar potongan gambar
};
Texture2D picture : register(t0);
SamplerState smooth : register(s0);

static const float PLAIN = 0, TOON = 1, STANDARD = 2, OUTLINE = 3, FUR = 4, SCARF = 5;
static const float SHELLS = 11.0;
static const float3 EYE = float3(0, 1.38, 5.6);

struct In {
    float4 pos : P;
    float4 nor : N;
    float2 uv : U;
    float4 patch : C;
    uint shell : SV_InstanceID;
};
struct Out {
    float4 pos : SV_Position;
    float3 nor : N;
    float2 uv : U;
    float3 root : R;
    float4 patch : C; // tinggi lapisan bulu di w
    float3 at : W;
};

Out vs(In i) {
    Out o;
    float3 root = i.pos.xyz * place.w + place.xyz;
    float3 p = root, n = normalize(i.nor.xyz);
    // Lapisan terluar digambar lebih dulu, supaya yang tertutup langsung dilewati.
    float h = flags.x == FUR ? (SHELLS - i.shell) / SHELLS : 0;
    if (flags.x == OUTLINE) p += n * extra.x;
    if (flags.x == FUR) {
        p += n * extra.x * h;
        p.y -= extra.x * h * h * 0.45;
    }
    if (flags.x == SCARF) {
        float along = -root.y / 0.62, turn = emissive.w - along * 5 + extra.x;
        float wave = sin(turn) * along * 0.09;
        float slope = (sin(turn) * 0.09 - cos(turn) * along * 0.45) / -0.62;
        p += float3(wave, 0, wave);
        n = normalize(float3(0, -slope, 1));
    }
    o.pos = mul(float4(p, 1), clip);
    o.nor = mul(float4(n, 0), world).xyz;
    o.at = mul(float4(p, 1), world).xyz;
    o.uv = float2(cell.x + i.uv.x * cell.y, i.uv.y);
    o.root = root;
    o.patch = float4(i.patch.rgb, h);
    return o;
}

float3 strand(float3 c) {
    c = frac(c * float3(0.1031, 0.1030, 0.0973));
    c += dot(c, c.yxz + 33.33);
    return frac((c.xxy + c.yxx) * c.zyx);
}
float3 lin(float3 c) { return c <= 0.04045 ? c / 12.92 : pow(abs((c + 0.055) / 1.055), 2.4); }
float3 shown(float3 c) {
    c = saturate(c);
    return c <= 0.0031308 ? c * 12.92 : 1.055 * pow(c, 1 / 2.4) - 0.055;
}
// Pemetaan nada "Neutral" dari Khronos, seperti yang dipakai Three.js.
float3 neutral(float3 c) {
    float x = min(c.r, min(c.g, c.b));
    c -= x < 0.08 ? x - 6.25 * x * x : 0.04;
    float peak = max(c.r, max(c.g, c.b));
    if (peak < 0.76) return c;
    float d = 0.24, top = 1 - d * d / (peak + d - 0.76);
    c *= top / peak;
    return lerp(c, top.xxx, 1 - 1 / (0.15 * (peak - top) + 1));
}

static const float3 FROM[3] = {
    normalize(float3(2, 3.5, 4)), normalize(float3(-3, 2.5, -3)), normalize(float3(3, 2, -3))
};

float4 ps(Out i, bool front : SV_IsFrontFace) : SV_Target {
    float alpha = color.a;
    if (flags.z > 0) return picture.Sample(smooth, i.uv) * alpha;
    float3 c = color.rgb;
    float h = i.patch.w;
    if (flags.x == FUR) {
        if (h > 0) {
            float3 grid = i.root * extra.y;
            float near = 9, tall = 0;
            // Helai yang lebih jauh dari setengah sel tidak pernah terlihat, jadi cukup delapan sel terdekat.
            float3 first = floor(grid - 0.5);
            for (int k = 0; k < 8; k++) {
                float3 at = first + float3(k & 1, k >> 1 & 1, k >> 2), random = strand(at);
                float d = length(grid - at - random);
                if (d < near) { near = d; tall = 0.55 + 0.45 * random.x; }
            }
            if (h > tall || near > 0.62 * (1 - h / tall)) discard;
        }
        c = lerp(c, tip.rgb, pow(h, 1.5)) * (0.72 + h * 0.34) * i.patch.rgb;
    }
    if (flags.x == PLAIN || flags.x == OUTLINE)
        return float4(shown(flags.y > 0 ? neutral(c) : c) * alpha, alpha);

    float3 n = normalize(i.nor) * (front ? 1 : -1);
    float3 light = lerp(lin(float3(201, 196, 204) / 255), 1, 0.5 * n.y + 0.5) * 2.1;
    float3 power[3] = {
        lin(float3(255, 244, 226) / 255) * 2.6,
        lin(float3(183, 196, 255) / 255) * 3.2,
        lin(float3(255, 207, 224) / 255) * 2.6
    };
    // Kilap GGX dan pembagian energinya sama dengan `MeshStandardMaterial`. Bahan anime tidak berkilap.
    bool shiny = flags.x != TOON;
    float metal = shiny ? extra.w : 0;
    float3 base = c * (1 - metal), mirror = lerp(0.04, c, metal), v = normalize(EYE - i.at);
    float3 bend = max(abs(ddx(i.nor)), abs(ddy(i.nor)));
    float rough = min(max(extra.z, 0.045) + max(bend.x, max(bend.y, bend.z)), 1), a = rough * rough;
    float nv = saturate(dot(n, v));
    // Cahaya yang memantul berkali-kali di permukaan kasar, dengan perkiraan dari Karis.
    float4 fit = rough * float4(-1, -0.0275, -0.572, 0.022) + float4(1, 0.0425, 1.04, -0.04);
    float edge = min(fit.x * fit.x, exp2(-9.28 * nv)) * fit.x + fit.y;
    float kept = max(-1.04 * edge + fit.z + 1.04 * edge + fit.w, 0.05);
    float3 again = 1 + mirror * (1 / kept - 1);
    float3 sum = light * base * (shiny ? 0.96 : 1), shine = 0;
    for (int k = 0; k < 3; k++) {
        float d = dot(n, FROM[k]);
        if (!shiny) {
            float u = d * 0.5 + 0.5;
            sum += power[k] * base * (u < 1 / 3.0 ? 92 / 255.0 : u < 2 / 3.0 ? 168 / 255.0 : 1);
            continue;
        }
        float3 between = normalize(FROM[k] + v);
        float nl = saturate(d), nh = saturate(dot(n, between)), vh = saturate(dot(v, between));
        float grazing = exp2((-5.55473 * vh - 6.98316) * vh);
        float q = nh * nh * (a * a - 1) + 1;
        float sides = nl * sqrt(nv * nv * (1 - a * a) + a * a) + nv * sqrt(nl * nl * (1 - a * a) + a * a);
        shine += power[k] * nl * lerp(mirror, 1, grazing) * again * a * a / (q * q) * 0.5 / max(sides, 1e-6);
        sum += power[k] * nl * base * 0.96 * (1 - grazing);
    }
    return float4(shown(neutral((sum + shine) / 3.14159 + emissive.rgb)) * alpha, alpha);
}

struct Sheet {
    float4 pos : SV_Position;
    float3 nor : N;
    // Dihitung untuk setiap contoh, supaya tepi gambarnya ikut dihaluskan.
    sample float2 uv : U;
};

float4 sticker(Sheet i) : SV_Target {
    float4 t = picture.Sample(smooth, i.uv);
    if (t.a < 0.35) discard;
    return float4(flags.z > 0 ? t.rgb / t.a : shown(neutral(color.rgb)), 1);
}
