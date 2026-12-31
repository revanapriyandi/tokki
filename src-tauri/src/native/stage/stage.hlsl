// Panggung layar penuh. Setelah mengubahnya, jalankan `cargo test rebuild_shaders -- --ignored`.
cbuffer Backdrop : register(b0) {
    float2 size;
    float2 mouse;
    float time;
    float reveal;  // 0 tertutup, 1 memenuhi layar
    float close;   // 0 terbuka, 1 menutup lagi
    float scale;
    float work;    // titiknya mengalir ke tengah selama memasang
    float3 pad;
    float4 rings[8]; // letak, waktu mulai, dan kekuatannya
};
cbuffer Sprite : register(b1) {
    float2 screen;
    float2 at;
    float2 reach;
    float2 turn;
    float4 color;
    float textured;
    float round;
    float2 pad2;
};
Texture2D picture : register(t0);
SamplerState smooth : register(s0);

static const float3 GROUND = float3(0.043, 0.043, 0.047);
static const float3 ORANGE = float3(0.906, 0.40, 0.141);
static const float3 BLUE = float3(0.416, 0.647, 1.0);
static const float3 GREEN = float3(0.18, 0.76, 0.47);

float4 whole(uint id : SV_VertexID) : SV_Position {
    float2 corner = float2(id == 2 ? 3 : -1, id == 1 ? 3 : -1);
    return float4(corner, 0, 1);
}

float eased(float at) {
    float back = 1 - saturate(at);
    return 1 - back * back * back;
}

float4 backdrop(float4 pos : SV_Position) : SV_Target {
    float2 p = pos.xy, middle = size * 0.5;
    float far = length(size) * 0.56, away = length(p - middle);
    float open = eased(reveal) * far, shut = (1 - eased(close)) * far;
    float edge = close > 0 ? shut : open;
    float inside = saturate((edge - away) / 1.5 + 0.5);
    if (inside <= 0) return 0;

    // Dua cahaya lembut yang berkeliling pelan.
    float2 a = middle + float2(cos(time * 0.21), sin(time * 0.27)) * size * 0.34;
    float2 b = middle - float2(cos(time * 0.17 + 1), sin(time * 0.23)) * size * 0.38;
    float wide = size.y * 0.62;
    float3 shade = GROUND;
    shade += ORANGE * 0.085 * exp(-dot(p - a, p - a) / (wide * wide));
    shade += BLUE * 0.075 * exp(-dot(p - b, p - b) / (wide * wide));

    float gap = 27 * scale;
    float2 cell = (floor(p / gap) + 0.5) * gap;
    // Titik terbesar hanya mengisi seperempat selnya, jadi sisa layarnya tidak perlu dihitung.
    float spot = length(p - cell);
    [branch] if (spot < gap * 0.42) {
        float height = sin(cell.x * 0.0042 / scale + time * 0.9) + sin(cell.y * 0.0061 / scale - time * 0.7)
            + sin((cell.x + cell.y) * 0.0032 / scale + time * 0.5);
        float lift = saturate(height / 6 + 0.5);
        float ring = 0;
        [loop] for (int index = 0; index < 8; index++) {
            float age = time - rings[index].z;
            [branch] if (age > 0 && age < 4) {
                float front = (length(cell - rings[index].xy) - age * 980 * scale) / (120 * scale);
                ring += rings[index].w * exp(-front * front) * exp(-age * 1.5);
            }
        }
        float2 near = (cell - mouse) / (190 * scale);
        float touch = exp(-dot(near, near));
        float stream = work * pow(saturate(0.5 + 0.5 * sin(length(cell - middle) * 0.018 / scale + time * 5)), 4);
        float bright = saturate(lift * lift * 0.34 + ring * 1.3 + touch * 0.75 + stream * 0.6);
        float radius = gap * (0.036 + 0.05 * lift + 0.17 * saturate(ring) + 0.09 * touch + 0.08 * stream);
        float dot_ = saturate(radius - spot + 0.5);
        float hue = 0.5 + 0.5 * sin(cell.x * 0.0027 / scale - cell.y * 0.0019 / scale + time * 0.35);
        float3 tint = lerp(lerp(ORANGE, GREEN, saturate(hue * 2 - 1) * 0.6), BLUE, saturate(hue * 1.4 - 0.2));
        // Di tengah layar lebih tenang, supaya tulisannya mudah dibaca.
        float2 calm = (p - float2(middle.x, size.y * 0.36)) / float2(size.y * 0.46, size.y * 0.3);
        float quiet = 1 - 0.9 * exp(-dot(calm, calm));
        shade = lerp(shade, lerp(float3(0.30, 0.30, 0.32), tint, saturate(bright * 1.6)), dot_ * bright * quiet);
    }

    // Tepi yang menyala saat layarnya membuka dan menutup.
    float rim = exp(-pow((away - edge) / (16 * scale), 2)) * (reveal < 1 || close > 0 ? 1 : 0);
    shade += ORANGE * rim;
    float veil = lerp(0.96, 1, rim) * inside;
    return float4(saturate(shade) * veil, veil);
}

struct Out {
    float4 pos : SV_Position;
    float2 uv : U;
};

Out card(uint id : SV_VertexID) {
    Out o;
    o.uv = float2(id & 1, id >> 1);
    float2 corner = (o.uv * 2 - 1) * reach;
    float2 spun = float2(corner.x * turn.x - corner.y * turn.y, corner.x * turn.y + corner.y * turn.x);
    float2 place = (at + spun) / screen * 2 - 1;
    o.pos = float4(place.x, -place.y, 0, 1);
    return o;
}

float4 paint(Out i) : SV_Target {
    if (textured > 0) return picture.Sample(smooth, i.uv) * color.a;
    float2 from = abs(i.uv * 2 - 1) * reach - reach + round;
    float cover = saturate(round - length(max(from, 0)) + 0.5);
    return float4(color.rgb, 1) * color.a * cover;
}
