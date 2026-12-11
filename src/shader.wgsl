struct Params {
    pos: vec4<f32>, fwd: vec4<f32>, right: vec4<f32>, up: vec4<f32>,
    sun: vec4<f32>,      // dir xyz, intensity
    sun2: vec4<f32>,     // disk size, glow, halo, stars
    zenith: vec4<f32>, horizon: vec4<f32>,
    haze: vec4<f32>,     // haze, fog, -, time
    fogc: vec4<f32>,
    cloud: vec4<f32>,    // cover, scale, softness, seed
    cloudc: vec4<f32>,   // rgb, enabled
    water: vec4<f32>,    // level, wave height, wave scale, foam
    waterc: vec4<f32>,   // rgb, clarity
    water2: vec4<f32>,   // ior, enabled, ground enabled, ground level
    groundc: vec4<f32>,  // rgb, pattern scale
    groundc2: vec4<f32>, // rgb, pattern kind
    ints: vec4<u32>,     // res.x, res.y, frame, mode
    ints2: vec4<u32>,    // bounces, nobj, selected, -
    ints3: vec4<u32>,    // tile origin x, y
    vp: vec4<f32>,       // viewport px x, y, w, h
    post: vec4<f32>,     // exposure, saturation, vignette
};

struct Obj {
    inv: mat4x4<f32>,
    size: vec4<f32>,
    col1: vec4<f32>,
    col2: vec4<f32>,
    m1: vec4<f32>,   // reflect, transparency, ior, roughness
    m2: vec4<f32>,   // emissive, specular, metallic, -
    info: vec4<u32>, // kind, op
};

@group(0) @binding(0) var<uniform> P: Params;
@group(0) @binding(1) var<storage, read_write> accum_rw: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> accum_ro: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> objs: array<Obj>;

struct Light { pos: vec4<f32>, color: vec4<f32> };  // pos.w = radius, color = rgb * intensity
@group(0) @binding(4) var<storage, read> lights: array<Light>;

var<private> seed: u32;

fn hash(x: u32) -> u32 {
    let s = x * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}
fn rnd() -> f32 {
    seed = hash(seed);
    return f32(seed >> 8u) / 16777216.0;
}
fn rnd_unit() -> vec3<f32> {
    let z = rnd() * 2.0 - 1.0;
    let a = rnd() * 6.2831853;
    let r = sqrt(max(1.0 - z * z, 0.0));
    return vec3<f32>(r * cos(a), z, r * sin(a));
}

fn h21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}
fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(h21(i), h21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(h21(i + vec2<f32>(0.0, 1.0)), h21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y);
}
fn fbm(p: vec2<f32>) -> f32 {
    var a = 0.5;
    var s = 0.0;
    var q = p;
    for (var i = 0; i < 5; i++) {
        s += a * vnoise(q);
        q = q * 2.03 + vec2<f32>(17.0, 5.0);
        a *= 0.5;
    }
    return s;
}

// ---------------- sky ----------------
fn sun_dir() -> vec3<f32> { return normalize(P.sun.xyz); }
fn day_factor() -> f32 { return clamp(sun_dir().y * 3.0 + 0.35, 0.03, 1.0); }
fn sun_color() -> vec3<f32> {
    let sy = sun_dir().y;
    return mix(vec3<f32>(1.0, 0.42, 0.18), vec3<f32>(1.0, 0.94, 0.85), clamp(sy * 3.0, 0.0, 1.0)) * P.sun.w;
}

fn sky_core(d: vec3<f32>, disk: bool) -> vec3<f32> {
    let sd = sun_dir();
    let hgt = clamp(d.y, 0.0, 1.0);
    var c = mix(P.horizon.rgb, P.zenith.rgb, pow(hgt, 0.5)) * day_factor();
    let sunamt = max(dot(d, sd), 0.0);
    let low = 1.0 - clamp(sd.y * 3.0, 0.0, 1.0);
    let sc = sun_color();
    c += vec3<f32>(1.0, 0.5, 0.2) * pow(sunamt, 5.0) * low * 0.6 * P.sun.w * (1.0 - 0.6 * hgt);
    let e = mix(500.0, 6.0, clamp(P.sun2.y, 0.0, 1.0));
    c += sc * pow(sunamt, e) * 0.35;
    if (disk) {
        let ang = acos(clamp(dot(d, sd), -1.0, 1.0));
        let r = 0.0046 * P.sun2.x;
        c += sc * (1.0 - smoothstep(r * 0.92, r * 1.04, ang)) * 40.0;
        c += sc * exp(-pow((ang - 0.384) / 0.012, 2.0)) * P.sun2.z * 0.12;
    }
    return c;
}

fn sky(d: vec3<f32>, disk: bool) -> vec3<f32> {
    var c = sky_core(d, disk);
    let sd = sun_dir();
    let night = 1.0 - clamp(sd.y * 4.0 + 0.6, 0.0, 1.0);
    if (night > 0.0 && d.y > 0.0 && P.sun2.w > 0.0) {
        let sp = floor(d * 240.0);
        let hs = fract(sin(dot(sp, vec3<f32>(12.9898, 78.233, 37.719))) * 43758.5453);
        c += vec3<f32>(1.0) * smoothstep(0.996, 1.0, hs) * night * P.sun2.w * 1.5;
    }
    if (P.cloudc.w > 0.5 && d.y > 0.02) {
        let uv = d.xz / (d.y + 0.12) * P.cloud.y + vec2<f32>(P.cloud.w * 13.7, P.cloud.w * 5.1);
        let n = fbm(uv);
        let cov = clamp(P.cloud.x, 0.0, 1.0);
        let dens = smoothstep(1.0 - cov, 1.0 - cov + max(P.cloud.z, 0.02), n) * smoothstep(0.02, 0.22, d.y);
        let n2 = fbm(uv + sd.xz * 0.12);
        let lit = clamp(0.65 + (n - n2) * 4.0, 0.0, 1.0);
        let low = 1.0 - clamp(sd.y * 3.0, 0.0, 1.0);
        var cc = P.cloudc.rgb * (0.35 + 0.65 * lit) * day_factor();
        cc = mix(cc, cc * vec3<f32>(1.2, 0.7, 0.5), low * pow(max(dot(d, sd), 0.0), 2.0));
        c = mix(c, cc + sun_color() * 0.1 * lit, dens * 0.92);
    }
    return c;
}

fn sky_amb(n: vec3<f32>) -> vec3<f32> {
    return mix(P.horizon.rgb, P.zenith.rgb, clamp(n.y * 0.5 + 0.5, 0.0, 1.0)) * day_factor();
}

fn haze_col(rd: vec3<f32>) -> vec3<f32> {
    return sky_core(normalize(vec3<f32>(rd.x, 0.05, rd.z)), false);
}

// ---------------- sdf scene ----------------
fn sd_box(p: vec3<f32>, b: vec3<f32>) -> f32 {
    let q = abs(p) - b;
    return length(max(q, vec3<f32>(0.0))) + min(max(q.x, max(q.y, q.z)), 0.0);
}
fn dot2(v: vec2<f32>) -> f32 { return dot(v, v); }

fn sd_capped_cone(p: vec3<f32>, h: f32, r1: f32, r2: f32) -> f32 {
    let q = vec2<f32>(length(p.xz), p.y);
    let k1 = vec2<f32>(r2, h);
    let k2 = vec2<f32>(r2 - r1, 2.0 * h);
    let ca = vec2<f32>(q.x - min(q.x, select(r2, r1, q.y < 0.0)), abs(q.y) - h);
    let cb = q - k1 + k2 * clamp(dot(k1 - q, k2) / dot2(k2), 0.0, 1.0);
    let s = select(1.0, -1.0, cb.x < 0.0 && ca.y < 0.0);
    return s * sqrt(min(dot2(ca), dot2(cb)));
}

fn sd_pyramid(pin: vec3<f32>, h: f32) -> f32 {
    let m2 = h * h + 0.25;
    var p = pin;
    p = vec3<f32>(abs(p.x), p.y, abs(p.z));
    if (p.z > p.x) { p = vec3<f32>(p.z, p.y, p.x); }
    p = vec3<f32>(p.x - 0.5, p.y, p.z - 0.5);
    let q = vec3<f32>(p.z, h * p.y - 0.5 * p.x, h * p.x + 0.5 * p.y);
    let s = max(-q.x, 0.0);
    let t = clamp((q.y - 0.5 * p.z) / (m2 + 0.25), 0.0, 1.0);
    let a = m2 * (q.x + s) * (q.x + s) + q.y * q.y;
    let b = m2 * (q.x + 0.5 * t) * (q.x + 0.5 * t) + (q.y - m2 * t) * (q.y - m2 * t);
    var d2 = 0.0;
    if (!(min(q.y, -q.x * m2 - q.y * 0.5) > 0.0)) { d2 = min(a, b); }
    return sqrt((d2 + q.z * q.z) / m2) * sign(max(q.z, -p.y));
}

fn h31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn n3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(h31(i), h31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x), mix(h31(i + vec3<f32>(0.0, 1.0, 0.0)), h31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(h31(i + vec3<f32>(0.0, 0.0, 1.0)), h31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x), mix(h31(i + vec3<f32>(0.0, 1.0, 1.0)), h31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
fn fbm3(p: vec3<f32>) -> f32 {
    var a = 0.5;
    var s = 0.0;
    var q = p;
    for (var i = 0; i < 3; i++) {
        s += a * n3(q);
        q = q * 2.1 + vec3<f32>(5.2, 1.3, 7.7);
        a *= 0.5;
    }
    return s;
}
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}
fn sd_hex(pin: vec3<f32>, h: vec2<f32>) -> f32 {
    let k = vec3<f32>(-0.8660254, 0.5, 0.57735);
    var p = abs(pin);
    let m = 2.0 * min(dot(k.xy, p.xy), 0.0);
    p = vec3<f32>(p.x - m * k.x, p.y - m * k.y, p.z);
    let d = vec2<f32>(length(p.xy - vec2<f32>(clamp(p.x, -k.z * h.x, k.z * h.x), h.x)) * sign(p.y - h.x), p.z - h.y);
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}
fn sd_tri(pin: vec3<f32>, hin: vec2<f32>) -> f32 {
    let k = 1.7320508;
    let hx = hin.x * 0.5 * k;
    var p = vec3<f32>(pin.x / hx, pin.y / hx, pin.z);
    p = vec3<f32>(abs(p.x) - 1.0, p.y + 1.0 / k, p.z);
    if (p.x + k * p.y > 0.0) {
        p = vec3<f32>((p.x - k * p.y) * 0.5, (-k * p.x - p.y) * 0.5, p.z);
    }
    p = vec3<f32>(p.x - clamp(p.x, -2.0, 0.0), p.y, p.z);
    let d1 = length(p.xy) * sign(-p.y) * hx;
    let d2 = abs(p.z) - hin.y;
    return length(max(vec2<f32>(d1, d2), vec2<f32>(0.0))) + min(max(d1, d2), 0.0);
}
fn sd_menger(p: vec3<f32>) -> f32 {
    var d = sd_box(p, vec3<f32>(1.0));
    var s = 1.0;
    for (var m = 0; m < 4; m++) {
        let a = p * s - 2.0 * floor(p * s / 2.0) - vec3<f32>(1.0);
        s *= 3.0;
        let r = abs(vec3<f32>(1.0) - 3.0 * abs(a));
        let da = max(r.x, r.y);
        let db = max(r.y, r.z);
        let dc = max(r.z, r.x);
        d = max(d, (min(da, min(db, dc)) - 1.0) / s);
    }
    return d;
}
fn sd_bulb(p: vec3<f32>) -> f32 {
    var w = p;
    var m = dot(w, w);
    var dz = 1.0;
    for (var i = 0; i < 6; i++) {
        dz = 8.0 * pow(m, 3.5) * dz + 1.0;
        let r = max(length(w), 1e-6);
        let b = 8.0 * acos(clamp(w.y / r, -1.0, 1.0));
        let a = 8.0 * atan2(w.x, w.z);
        w = p + pow(r, 8.0) * vec3<f32>(sin(b) * sin(a), cos(b), sin(b) * cos(a));
        m = dot(w, w);
        if (m > 256.0) { break; }
    }
    return 0.25 * log(max(m, 1e-9)) * sqrt(m) / dz;
}
fn sd_egg(pin: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let k = 1.7320508;
    let p = vec2<f32>(abs(pin.x), pin.y);
    let r = ra - rb;
    var d = 0.0;
    if (p.y < 0.0) {
        d = length(p);
    } else if (k * (p.x + r) < p.y) {
        d = length(vec2<f32>(p.x, p.y - k * r));
    } else {
        d = length(vec2<f32>(p.x + r, p.y)) - 2.0 * r;
    }
    return d - rb;
}

fn sd_heart2(pin: vec2<f32>) -> f32 {
    let p = vec2<f32>(abs(pin.x), pin.y);
    if (p.y + p.x > 1.0) {
        return sqrt(dot2(p - vec2<f32>(0.25, 0.75))) - sqrt(2.0) / 4.0;
    }
    return sqrt(min(dot2(p - vec2<f32>(0.0, 1.0)), dot2(p - vec2<f32>(0.5 * max(p.x + p.y, 0.0))))) * sign(p.x - p.y);
}
fn sd_star5(pin: vec2<f32>, r: f32, rf: f32) -> f32 {
    let k1 = vec2<f32>(0.809016994375, -0.587785252292);
    let k2 = vec2<f32>(-k1.x, k1.y);
    var p = vec2<f32>(abs(pin.x), pin.y);
    p = p - 2.0 * max(dot(k1, p), 0.0) * k1;
    p = p - 2.0 * max(dot(k2, p), 0.0) * k2;
    p = vec2<f32>(abs(p.x), p.y - r);
    let ba = rf * vec2<f32>(-k1.y, k1.x) - vec2<f32>(0.0, 1.0);
    let h = clamp(dot(p, ba) / dot(ba, ba), 0.0, r);
    return length(p - ba * h) * sign(p.y * ba.x - p.x * ba.y);
}
fn sd_mbox(p: vec3<f32>) -> f32 {
    var z = p;
    var dr = 1.0;
    for (var i = 0; i < 7; i++) {
        z = clamp(z, vec3<f32>(-1.0), vec3<f32>(1.0)) * 2.0 - z;
        let r2 = dot(z, z);
        if (r2 < 0.25) {
            z = z * 4.0;
            dr = dr * 4.0;
        } else if (r2 < 1.0) {
            let k = 1.0 / r2;
            z = z * k;
            dr = dr * k;
        }
        z = z * 2.0 + p;
        dr = dr * 2.0 + 1.0;
    }
    return length(z) / abs(dr);
}

fn obj_sd(i: u32, p: vec3<f32>) -> f32 {
    let q = (objs[i].inv * vec4<f32>(p, 1.0)).xyz;
    let s = objs[i].size.xyz;
    var d = 1e9;
    switch objs[i].info.x {
        case 0u: { d = sd_box(q, s); }
        case 1u: {
            let k0 = length(q / s);
            let k1 = length(q / (s * s));
            d = k0 * (k0 - 1.0) / max(k1, 1e-6);
        }
        case 2u, 5u: {
            let dd = vec2<f32>(length(q.xz) - s.x, abs(q.y) - s.y);
            d = min(max(dd.x, dd.y), 0.0) + length(max(dd, vec2<f32>(0.0)));
        }
        case 3u: { d = sd_capped_cone(q, s.y, s.x, 0.001); }
        case 4u: { d = length(vec2<f32>(length(q.xz) - s.x, q.y)) - s.y; }
        case 6u: {
            let u = 2.0 * s.x;
            d = sd_pyramid((q + vec3<f32>(0.0, s.y, 0.0)) / u, s.y / s.x) * u;
        }
        case 7u, 8u: {
            let cell = max(objs[i].size.w, 0.05);
            let r = q - cell * round(q / cell);
            let rb = cell * 0.08;
            var dl = min(length(r.yz), min(length(r.xz), length(r.xy))) - rb;
            if (objs[i].info.x == 8u) { dl = min(dl, length(r) - cell * 0.2); }
            d = max(dl, sd_box(q, s));
        }
        case 9u: {
            let c = vec3<f32>(0.0, clamp(q.y, -s.y, s.y), 0.0);
            d = length(q - c) - s.x;
        }
        case 10u: { d = (abs(q.x) + abs(q.y) + abs(q.z) - s.x) * 0.57735027; }
        case 11u: {
            let rr = clamp(objs[i].size.w * 0.2, 0.0, min(s.x, min(s.y, s.z)) * 0.99);
            d = sd_box(q, s - vec3<f32>(rr)) - rr;
        }
        case 12u: { d = sd_hex(vec3<f32>(q.x, q.z, q.y), vec2<f32>(s.x, s.y)); }
        case 13u: { d = sd_tri(q, vec2<f32>(s.x, s.z)); }
        case 14u: {
            let t = 0.3 * s.x;
            d = min(sd_box(q, vec3<f32>(s.x, t, t)), min(sd_box(q, vec3<f32>(t, s.x, t)), sd_box(q, vec3<f32>(t, t, s.x))));
        }
        case 15u: { d = sd_menger(q / s.x) * s.x; }
        case 16u: {
            let u = s.x / 1.2;
            d = sd_bulb(q / u) * u;
        }
        case 17u: {
            let k = 6.2831853 / max(objs[i].size.w, 0.2);
            let g = (abs(dot(sin(q * k), cos(q.zxy * k))) - 0.35) / (k * 1.8);
            d = max(g, sd_box(q, s));
        }
        case 18u: { d = (length(q) - s.x - 0.35 * s.x * (fbm3(q * 1.6 / s.x) - 0.5)) * 0.6; }
        case 19u: {
            let qq = vec3<f32>(q.x, max(abs(q.y) - s.y, 0.0), q.z);
            d = length(vec2<f32>(length(qq.xy) - s.x, qq.z)) - s.z * 0.25;
        }
        case 20u: {
            d = max(length(q) - s.x, -(length(q - vec3<f32>(s.x * 0.55, s.x * 0.35, s.x * 0.7)) - s.x * 0.38));
            d = max(d, -max(abs(q.y) - 0.04 * s.x, 0.93 * s.x - length(q)));
        }
        case 21u: {
            let pe = vec2<f32>(length(q.xz), q.y * s.x / max(s.y, 0.01));
            d = sd_egg(pe, s.x, s.x * 0.35) * min(1.0, s.y / s.x);
        }
        case 22u: { d = max(max(length(q.xz) - s.x, abs(q.y) - s.y), -(length(q.xz) - s.x * 0.8)); }
        case 23u: {
            let hole = min(length(q.xy - vec2<f32>(0.0, -s.y * 0.3)) - s.x * 0.55,
                sd_box(q - vec3<f32>(0.0, -s.y * 0.65, 0.0), vec3<f32>(s.x * 0.55, s.y * 0.35, 20.0)));
            d = max(sd_box(q, s), -hole);
        }
        case 24u: {
            d = 1e9;
            let dz = 2.0 * s.z / 6.0;
            let dh = 2.0 * s.y / 6.0;
            for (var k = 0; k < 6; k++) {
                let fk = f32(k);
                let hh = dh * (fk + 1.0);
                let zc = fk * dz * 0.5;
                let hz = s.z - fk * dz * 0.5;
                d = min(d, sd_box(q - vec3<f32>(0.0, -s.y + hh * 0.5, zc), vec3<f32>(s.x, hh * 0.5, hz)));
            }
        }
        case 25u: {
            let rr = length(q.xz);
            let ring = max(max(rr - s.x * 2.2, s.x * 1.4 - rr), abs(q.y) - 0.03 * s.x);
            d = min(length(q) - s.x, ring);
        }
        case 26u: {
            let a = q.y * 1.2 / max(s.y, 0.1);
            let ca = cos(a);
            let sa = sin(a);
            let qq = vec3<f32>(ca * q.x - sa * q.z, q.y, sa * q.x + ca * q.z);
            d = sd_box(qq, s) * 0.6;
        }
        case 27u: {
            let ang = atan2(q.z, q.x);
            let r = s.x * (1.0 + 0.09 * cos(ang * 10.0));
            d = (length(vec3<f32>(q.x, q.y * 1.25, q.z)) - r) * 0.75;
        }
        case 28u: {
            let k = s.x * 0.5;
            let rr = s.x * 0.55;
            var b = length(q - vec3<f32>(0.5, 0.0, 0.0) * s.x) - rr;
            b = smin(b, length(q - vec3<f32>(-0.5, 0.3, 0.2) * s.x) - rr, k);
            b = smin(b, length(q - vec3<f32>(0.0, -0.4, 0.5) * s.x) - rr, k);
            b = smin(b, length(q - vec3<f32>(0.1, 0.5, -0.5) * s.x) - rr, k);
            d = b;
        }
        case 29u: {
            let u = s.x * 1.2;
            let d2 = sd_heart2(vec2<f32>(q.x / u, q.y / u + 0.5)) * u;
            let w = vec2<f32>(d2, abs(q.z) - s.z * 0.4);
            d = min(max(w.x, w.y), 0.0) + length(max(w, vec2<f32>(0.0)));
        }
        case 30u: {
            let d2 = sd_star5(q.xy, s.x, 0.4);
            let w = vec2<f32>(d2, abs(q.z) - s.z * 0.4);
            d = min(max(w.x, w.y), 0.0) + length(max(w, vec2<f32>(0.0)));
        }
        case 31u: {
            let R = s.x * 0.8;
            let a = atan2(q.z, q.x);
            let pitch = max(objs[i].size.w, 0.2);
            var yy = q.y - a * pitch / 6.2831853;
            yy = yy - pitch * round(yy / pitch);
            let dd = length(vec2<f32>(length(q.xz) - R, yy)) - s.z * 0.2;
            d = max(dd, abs(q.y) - s.y) * 0.8;
        }
        case 32u: {
            d = (abs(q.x) / s.x + abs(q.y) / s.y + abs(q.z) / s.z - 1.0) / length(vec3<f32>(1.0 / s.x, 1.0 / s.y, 1.0 / s.z));
        }
        case 33u: { d = max(length(q) - s.x, -q.y); }
        case 34u: { d = max(sd_box(q, s), dot(q, normalize(vec3<f32>(0.0, s.z, -s.y)))); }
        case 35u: {
            let pp = vec3<f32>(abs(q.x), q.y, q.z);
            let sc2 = vec2<f32>(0.9463, -0.3233);
            let k = select(length(pp.xy), dot(pp.xy, sc2), sc2.y * pp.x > sc2.x * pp.y);
            d = sqrt(max(dot(pp, pp) + s.x * s.x - 2.0 * s.x * k, 0.0)) - s.y;
        }
        case 36u: { d = max(abs(length(q) - s.x) - 0.08 * s.x, q.y); }
        case 37u: {
            let rr = s.x * (0.55 + 0.35 * sin((q.y / s.y) * 2.2 + 0.8));
            let shell = max(abs(length(q.xz) - rr) - 0.06 * s.x, abs(q.y) - s.y);
            let bottom = max(length(q.xz) - s.x * 0.5, abs(q.y + s.y) - 0.06 * s.x);
            d = min(shell, bottom) * 0.8;
        }
        case 38u: {
            let ang = atan2(q.z, q.x);
            let r = s.x * (1.0 - 0.06 * (0.5 + 0.5 * cos(ang * 12.0)));
            let shaft = max(length(q.xz) - r, abs(q.y) - s.y) * 0.9;
            let ctop = sd_box(q - vec3<f32>(0.0, s.y, 0.0), vec3<f32>(s.x * 1.3, s.x * 0.15, s.x * 1.3));
            let cbot = sd_box(q + vec3<f32>(0.0, s.y, 0.0), vec3<f32>(s.x * 1.3, s.x * 0.15, s.x * 1.3));
            d = min(shaft, min(ctop, cbot));
        }
        case 39u: {
            let t = q.y / s.y;
            let rr = s.x * (1.0 + 0.15 * (1.0 - t * t));
            d = max(length(q.xz) - rr, abs(q.y) - s.y) * 0.85;
        }
        case 40u: {
            d = min(min(length(q - vec3<f32>(0.0, s.y, 0.0)) - s.x, length(q + vec3<f32>(0.0, s.y, 0.0)) - s.x),
                max(length(q.xz) - s.x * 0.3, abs(q.y) - s.y));
        }
        case 41u: {
            let ang = atan2(q.z, q.x);
            let rr = s.x * (1.0 + 0.12 * smoothstep(-0.25, 0.25, sin(ang * 12.0)));
            d = max(max(length(q.xz) - rr, abs(q.y) - s.y), -(length(q.xz) - s.x * 0.3)) * 0.8;
        }
        case 42u: {
            let a = atan2(q.z, q.x);
            let p2 = vec2<f32>(length(q.xz) - s.x, q.y);
            let ca = cos(a * 1.5);
            let sa = sin(a * 1.5);
            let pr = vec2<f32>(ca * p2.x - sa * p2.y, sa * p2.x + ca * p2.y);
            let dd = abs(pr) - vec2<f32>(s.y, s.y * 0.35);
            d = (length(max(dd, vec2<f32>(0.0))) + min(max(dd.x, dd.y), 0.0)) * 0.8;
        }
        case 43u: {
            let r = s.x;
            var b = length((q) * vec3<f32>(1.0, 1.3, 1.0)) - 0.6 * r;
            b = smin(b, length((q - vec3<f32>(0.55, -0.05, 0.1) * r) * vec3<f32>(1.0, 1.4, 1.0)) - 0.45 * r, 0.3 * r);
            b = smin(b, length((q - vec3<f32>(-0.55, -0.05, -0.1) * r) * vec3<f32>(1.0, 1.4, 1.0)) - 0.45 * r, 0.3 * r);
            b = smin(b, length(q - vec3<f32>(0.2, 0.3, 0.1) * r) - 0.4 * r, 0.3 * r);
            b = smin(b, length(q - vec3<f32>(-0.25, 0.25, -0.1) * r) - 0.38 * r, 0.3 * r);
            d = b * 0.7;
        }
        case 44u: {
            let u = s.x / 3.0;
            d = sd_mbox(q / u) * u * 0.7;
        }
        case 45u: { d = max(sd_box(q, s), -sd_box(q, vec3<f32>(s.x * 0.75, s.y * 0.75, s.z + 1.0))); }
        case 46u: {
            let R = (s.x * s.x + s.z * s.z) / (2.0 * s.z);
            let c = R - s.z;
            d = max(length(q - vec3<f32>(0.0, 0.0, c)) - R, length(q + vec3<f32>(0.0, 0.0, c)) - R);
        }
        case 47u: {
            let hgt = 0.4 * s.y * sin(q.x * 3.0 / s.x) * sin(q.z * 3.0 / s.z);
            d = max((abs(q.y - hgt) - s.y * 0.15) * 0.7, max(abs(q.x) - s.x, abs(q.z) - s.z));
        }
        case 48u: {
            let t = q.y / s.y;
            let rr = s.x * sqrt(0.45 + 0.9 * t * t);
            d = max(abs(length(q.xz) - rr) - 0.06 * s.x, abs(q.y) - s.y) * 0.8;
        }
        default: {}
    }
    return d;
}

// returns (distance, object index)
fn map(p: vec3<f32>) -> vec2<f32> {
    var d = 1e9;
    var id = -1.0;
    let n = P.ints2.y;
    for (var i = 0u; i < n; i++) {
        let op = objs[i].info.y;
        let di = obj_sd(i, p);
        if (op == 0u) {
            if (di < d) { d = di; id = f32(i); }
        } else if (op == 1u) {
            if (-di > d) { d = -di; id = f32(i); }
        } else {
            if (di > d) { d = di; id = f32(i); }
        }
    }
    return vec2<f32>(d, id);
}

fn calc_normal(p: vec3<f32>) -> vec3<f32> {
    let e = vec2<f32>(0.001, 0.0);
    return normalize(vec3<f32>(
        map(p + e.xyy).x - map(p - e.xyy).x,
        map(p + e.yxy).x - map(p - e.yxy).x,
        map(p + e.yyx).x - map(p - e.yyx).x));
}

struct Hit { t: f32, kind: u32, id: i32 };  // kind: 0 miss, 1 object, 2 water, 3 ground

fn trace(ro: vec3<f32>, rd: vec3<f32>, sgn: f32) -> Hit {
    let tmax = 200.0;
    var tp = 1.0e6;
    var kp = 0u;
    if (P.water2.y > 0.5 && abs(rd.y) > 1e-5) {
        let t = (P.water.x - ro.y) / rd.y;
        if (t > 1e-4 && t < tp) { tp = t; kp = 2u; }
    }
    if (P.water2.z > 0.5 && abs(rd.y) > 1e-5) {
        let t = (P.water2.w - ro.y) / rd.y;
        if (t > 1e-4 && t < tp) { tp = t; kp = 3u; }
    }
    var t = 0.0;
    for (var i = 0; i < 200; i++) {
        let m = map(ro + rd * t);
        let dd = m.x * sgn;
        if (dd < 0.0006 * t + 0.0004) { return Hit(t, 1u, i32(m.y + 0.5)); }
        t += dd * 0.9;
        if (t >= min(tp, tmax)) { break; }
    }
    if (kp != 0u) { return Hit(tp, kp, -1); }
    return Hit(tmax, 0u, -1);
}

fn sun_vis(p: vec3<f32>, n: vec3<f32>, l: vec3<f32>) -> f32 {
    var t = 0.02;
    for (var i = 0; i < 64; i++) {
        let d = map(p + n * 0.003 + l * t).x;
        if (d < 0.0005) { return 0.0; }
        t += d;
        if (t > 40.0) { break; }
    }
    return 1.0;
}

fn light_vis(p: vec3<f32>, n: vec3<f32>, l: vec3<f32>, maxt: f32) -> f32 {
    var t = 0.02;
    for (var i = 0; i < 64; i++) {
        if (t > maxt) { break; }
        let d = map(p + n * 0.003 + l * t).x;
        if (d < 0.0005) { return 0.0; }
        t += d;
    }
    return 1.0;
}

fn direct(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var c = vec3<f32>(0.0);
    var l = sun_dir();
    if (P.ints.w == 1u) { l = normalize(l + rnd_unit() * 0.015 * P.sun2.x); }
    let ndl = dot(n, l);
    let up_s = smoothstep(-0.03, 0.1, sun_dir().y);
    if (ndl > 0.0 && up_s > 0.0) {
        c += sun_color() * 3.0 * ndl * up_s * sun_vis(p, n, l);
    }
    let nl = min(P.ints3.z, 8u);
    for (var i = 0u; i < nl; i++) {
        let lp = lights[i].pos;
        var tp2 = lp.xyz;
        if (P.ints.w == 1u) { tp2 += rnd_unit() * lp.w * 0.7; }
        let v = tp2 - p;
        let d2 = max(dot(v, v), 0.01);
        let dist = sqrt(d2);
        let ld = v / dist;
        let nd = dot(n, ld);
        if (nd > 0.0) {
            let vis = light_vis(p, n, ld, dist - lp.w * 1.3);
            c += lights[i].color.rgb * nd / d2 * vis;
        }
    }
    return c;
}

fn ao(p: vec3<f32>, n: vec3<f32>) -> f32 {
    var o = 0.0;
    var s = 1.0;
    for (var i = 1; i <= 5; i++) {
        let hh = 0.02 + 0.12 * f32(i);
        let d = map(p + n * hh).x;
        o += (hh - d) * s;
        s *= 0.7;
    }
    return clamp(1.0 - 1.8 * o, 0.0, 1.0);
}

fn pattern(kind: u32, q: vec3<f32>, scale: f32, c1: vec3<f32>, c2: vec3<f32>) -> vec3<f32> {
    var k = 0.0;
    switch kind {
        case 1u: {
            let s = floor(q.x * scale) + floor(q.y * scale) + floor(q.z * scale);
            k = abs(s - 2.0 * floor(s * 0.5));
        }
        case 2u: { k = step(0.5, fract(q.y * scale)); }
        case 3u: { k = fbm((q.xz + q.y * vec2<f32>(0.37, 0.61)) * scale); }
        case 4u: { k = 0.5 + 0.5 * sin(q.x * scale + 6.0 * fbm((q.xz + q.y * vec2<f32>(0.37, 0.61)) * scale * 0.5)); }
        default: {}
    }
    return mix(c1, c2, clamp(k, 0.0, 1.0));
}

// ---------------- water ----------------
fn wave_h(xz: vec2<f32>) -> f32 {
    let s = P.water.z;
    let t = P.haze.w;
    let a = sin(dot(xz, vec2<f32>(0.80, 0.60)) * 1.7 * s + t * 1.2);
    let b = 0.7 * sin(dot(xz, vec2<f32>(-0.50, 0.87)) * 2.9 * s - t * 1.7);
    let c = 0.4 * sin(dot(xz, vec2<f32>(0.95, -0.31)) * 5.3 * s + t * 2.3);
    let d = 0.5 * (vnoise(xz * 4.0 * s + vec2<f32>(t * 0.3, t * 0.2)) - 0.5);
    return (a + b + c) / 2.1 + d;
}
fn water_normal(p: vec3<f32>, dist: f32) -> vec3<f32> {
    let e = 0.04;
    let amp = P.water.y / (1.0 + 0.03 * dist);
    let h0 = wave_h(p.xz);
    let hx = wave_h(p.xz + vec2<f32>(e, 0.0));
    let hz = wave_h(p.xz + vec2<f32>(0.0, e));
    return normalize(vec3<f32>(-(hx - h0) / e * amp, 1.0, -(hz - h0) / e * amp));
}
fn foam_mask(p: vec3<f32>) -> f32 {
    if (P.water.w <= 0.001) { return 0.0; }
    let h = wave_h(p.xz) * 0.5 + 0.5;
    let n = vnoise(p.xz * 9.0 * P.water.z);
    return smoothstep(1.0 - P.water.w * 0.5, 1.0, h * 0.8 + n * 0.35);
}

fn underwater_preview(p: vec3<f32>, rr: vec3<f32>) -> vec3<f32> {
    let a = (vec3<f32>(1.0) - P.waterc.rgb) / max(P.waterc.w, 0.05);
    let amb = sky_amb(vec3<f32>(0.0, 1.0, 0.0));
    var dist = 200.0;
    var gcol = vec3<f32>(0.0);
    if (P.water2.z > 0.5 && P.water2.w < P.water.x && rr.y < -0.001) {
        dist = min((P.water.x - P.water2.w) / (-rr.y), 200.0);
        let gp = p + rr * dist;
        let alb = pattern(u32(P.groundc2.w + 0.5), gp, P.groundc.w, P.groundc.rgb, P.groundc2.rgb);
        let sunl = sun_color() * 3.0 * max(sun_dir().y, 0.0) * smoothstep(-0.03, 0.1, sun_dir().y);
        gcol = alb * (sunl + amb * 0.6);
    }
    let T = exp(-a * dist);
    return gcol * T + P.waterc.rgb * amb * 0.5 * (vec3<f32>(1.0) - T);
}

// ---------------- integrator ----------------
fn radiance(ro0: vec3<f32>, rd0: vec3<f32>) -> vec3<f32> {
    var ro = ro0;
    var rd = rd0;
    var thr = vec3<f32>(1.0);
    var col = vec3<f32>(0.0);
    var spec = true;
    var inside = false;
    let preview = P.ints.w == 0u;
    let water_on = P.water2.y > 0.5;
    let wl = P.water.x;

    for (var b = 0u; b < P.ints2.x; b++) {
        let sgn = select(1.0, -1.0, inside);
        let h = trace(ro, rd, sgn);
        let seg = h.t;

        // medium: water volume or haze/fog
        var under = false;
        if (water_on && !inside) {
            let ym = ro.y + rd.y * seg * 0.5;
            under = ym < wl;
        }
        if (under) {
            let a = (vec3<f32>(1.0) - P.waterc.rgb) / max(P.waterc.w, 0.05);
            let T = exp(-a * seg);
            col += thr * P.waterc.rgb * sky_amb(vec3<f32>(0.0, 1.0, 0.0)) * 0.5 * (vec3<f32>(1.0) - T);
            thr *= T;
        } else if (!inside && h.kind != 0u) {
            let hz = P.haze.x + select(0.0, 0.0012, h.kind >= 2u);
            let ext = hz + P.haze.y;
            if (ext > 0.0) {
                let T = exp(-seg * ext);
                let hc = (hz * haze_col(rd) + P.haze.y * P.fogc.rgb) / ext;
                col += thr * hc * (1.0 - T);
                thr *= T;
            }
        }

        if (h.kind == 0u) {
            col += thr * sky(rd, spec);
            break;
        }
        let p = ro + rd * h.t;

        // ---- water surface ----
        if (h.kind == 2u) {
            var n = water_normal(p, h.t);
            let above = rd.y < 0.0;
            if (!above) { n = -n; }
            let ior = P.water2.x;
            let ratio = select(ior, 1.0 / ior, above);
            let cosi = clamp(dot(-rd, n), 0.0, 1.0);
            let rr = refract(rd, n, ratio);
            let can_refract = dot(rr, rr) > 0.0;
            var F = 1.0;
            if (can_refract) {
                let r0 = pow((1.0 - ior) / (1.0 + ior), 2.0);
                let c = select(clamp(dot(rr, -n), 0.0, 1.0), cosi, above);
                F = r0 + (1.0 - r0) * pow(1.0 - c, 5.0);
            }
            if (above) {
                let foam = foam_mask(p) * clamp(1.0 - h.t / 120.0, 0.0, 1.0);
                if (foam > 0.0) {
                    let fc = vec3<f32>(0.9, 0.95, 1.0) * (direct(p, n) + sky_amb(n) * 0.7);
                    col += thr * foam * fc;
                    thr *= (1.0 - foam);
                }
            }
            var refl_dir = reflect(rd, n);
            if (above && refl_dir.y < 0.0) { refl_dir.y = -refl_dir.y; }
            if (preview) {
                if (above) {
                    if (can_refract) { col += thr * (1.0 - F) * underwater_preview(p, rr); }
                    thr *= F;
                    rd = refl_dir;
                    ro = p + n * 0.003;
                } else if (can_refract) {
                    rd = rr;
                    ro = p - n * 0.003;
                } else {
                    rd = refl_dir;
                    ro = p + n * 0.003;
                }
            } else {
                if (!can_refract || rnd() < F) {
                    rd = refl_dir;
                    ro = p + n * 0.003;
                } else {
                    rd = rr;
                    ro = p - n * 0.003;
                }
            }
            continue;
        }

        // ---- objects / ground ----
        var alb = vec3<f32>(0.8);
        var refl = 0.0;
        var transp = 0.0;
        var oior = 1.5;
        var rough = 0.0;
        var emis = 0.0;
        var spc = 0.0;
        var metal = 0.0;
        var n = vec3<f32>(0.0, 1.0, 0.0);
        var is_obj = false;
        if (h.kind == 1u) {
            let id = u32(max(h.id, 0));
            is_obj = true;
            n = calc_normal(p);
            let q = (objs[id].inv * vec4<f32>(p, 1.0)).xyz;
            alb = pattern(u32(objs[id].col2.w + 0.5), q, objs[id].col1.w, objs[id].col1.rgb, objs[id].col2.rgb);
            refl = objs[id].m1.x;
            transp = objs[id].m1.y;
            oior = objs[id].m1.z;
            rough = objs[id].m1.w;
            emis = objs[id].m2.x;
            spc = objs[id].m2.y;
            metal = objs[id].m2.z;
        } else {
            n = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, -1.0, 0.0), rd.y > 0.0);
            alb = pattern(u32(P.groundc2.w + 0.5), p, P.groundc.w, P.groundc.rgb, P.groundc2.rgb);
            alb = mix(alb, 0.5 * (P.groundc.rgb + P.groundc2.rgb), clamp(h.t / 60.0, 0.0, 1.0));
        }
        if (dot(n, rd) > 0.0) { n = -n; }

        if (preview && b == 0u && is_obj && u32(max(h.id, 0)) == P.ints2.z) {
            col += thr * vec3<f32>(1.0, 0.55, 0.1) * (0.12 + 0.6 * pow(1.0 - clamp(dot(-rd, n), 0.0, 1.0), 3.0));
        }
        let is_light = is_obj && objs[u32(max(h.id, 0))].m2.w > 0.0;
        if (!(is_light && !spec && !preview)) { col += thr * alb * emis * 2.0; }

        if (preview) {
            let wd = (1.0 - refl) * (1.0 - transp);
            if (wd > 0.0) {
                let dl = direct(p, n);
                col += thr * alb * wd * (dl + sky_amb(n) * 0.6 * ao(p, n));
                if (spc > 0.0 && dot(dl, dl) > 0.0) {
                    let hv = normalize(-rd + sun_dir());
                    col += thr * sun_color() * spc * wd * pow(max(dot(n, hv), 0.0), 80.0);
                }
            }
            let wr = refl;
            let wt = (1.0 - refl) * transp;
            if (wr >= wt && wr > 0.02) {
                thr *= wr * mix(vec3<f32>(1.0), alb, metal);
                rd = reflect(rd, n);
                ro = p + n * 0.003;
            } else if (wt > 0.02) {
                thr *= wt * alb;
                ro = p - n * 0.003;
                if (is_obj) { inside = !inside; }
            } else {
                break;
            }
            continue;
        }

        // path tracing lobes
        let u = rnd();
        if (u < refl) {
            var nd = reflect(rd, n);
            if (rough > 0.0) {
                nd = normalize(nd + rough * rnd_unit());
                if (dot(nd, n) < 0.0) { nd = reflect(nd, n); }
            }
            thr *= mix(vec3<f32>(1.0), alb, metal);
            rd = nd;
            ro = p + n * 0.003;
            continue;
        } else if (u < refl + (1.0 - refl) * transp) {
            let cosi = clamp(dot(-rd, n), 0.0, 1.0);
            let ratio = select(oior, 1.0 / oior, !inside);
            let rr = refract(rd, n, ratio);
            let can_refract = dot(rr, rr) > 0.0;
            var F = 1.0;
            if (can_refract) {
                let r0 = pow((1.0 - oior) / (1.0 + oior), 2.0);
                let c = select(clamp(dot(rr, -n), 0.0, 1.0), cosi, !inside);
                F = r0 + (1.0 - r0) * pow(1.0 - c, 5.0);
            }
            if (!can_refract || rnd() < F) {
                rd = reflect(rd, n);
                ro = p + n * 0.003;
            } else {
                rd = normalize(rr);
                ro = p - n * 0.003;
                thr *= alb;
                if (is_obj) { inside = !inside; }
            }
            continue;
        }
        col += thr * alb * direct(p, n);
        spec = false;
        thr *= alb;
        rd = normalize(n + rnd_unit());
        ro = p + n * 0.003;
    }
    return col;
}

@compute @workgroup_size(8, 8, 1)
fn cs(@builtin(global_invocation_id) gid: vec3<u32>) {
    let g = vec2<u32>(gid.x + P.ints3.x, gid.y + P.ints3.y);
    if (g.x >= P.ints.x || g.y >= P.ints.y) { return; }
    let idx = g.y * P.ints.x + g.x;
    seed = hash(idx ^ hash(P.ints.z * 9781u + 1u));

    var jit = vec2<f32>(0.5);
    if (P.ints.w == 1u) { jit = vec2<f32>(rnd(), rnd()); }

    let aspect = f32(P.ints.x) / f32(P.ints.y);
    let uv = vec2<f32>(
        (f32(g.x) + jit.x) / f32(P.ints.x) * 2.0 - 1.0,
        1.0 - (f32(g.y) + jit.y) / f32(P.ints.y) * 2.0);
    let tf = P.fwd.w;
    var rd = normalize(P.fwd.xyz + P.right.xyz * uv.x * aspect * tf + P.up.xyz * uv.y * tf);
    var ro = P.pos.xyz;
    if (P.ints.w == 1u && P.up.w > 0.0) {
        let fp = ro + rd * (P.right.w / max(dot(rd, P.fwd.xyz), 0.1));
        let a = rnd() * 6.2831853;
        let r = sqrt(rnd()) * P.up.w;
        ro = ro + P.right.xyz * (cos(a) * r) + P.up.xyz * (sin(a) * r);
        rd = normalize(fp - ro);
    }

    var c = radiance(ro, rd);
    if (any(c != c)) { c = vec3<f32>(0.0); }
    c = min(c, vec3<f32>(20.0));

    if (P.ints.z <= 1u) {
        accum_rw[idx] = vec4<f32>(c, 1.0);
    } else {
        accum_rw[idx] = accum_rw[idx] + vec4<f32>(c, 1.0);
    }
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, y * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let fx = clamp((pos.x - P.vp.x) / P.vp.z, 0.0, 0.9999);
    let fy = clamp((pos.y - P.vp.y) / P.vp.w, 0.0, 0.9999);
    let ix = u32(fx * f32(P.ints.x));
    let iy = u32(fy * f32(P.ints.y));
    let a = accum_ro[iy * P.ints.x + ix];
    var c = a.rgb / max(a.w, 1.0) * P.post.x;
    let lum = dot(c, vec3<f32>(0.299, 0.587, 0.114));
    c = max(vec3<f32>(lum) + (c - vec3<f32>(lum)) * P.post.y, vec3<f32>(0.0));
    let vx = fx * 2.0 - 1.0;
    let vy = fy * 2.0 - 1.0;
    c = c * (1.0 - P.post.z * 0.5 * (vx * vx + vy * vy));
    c = clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
    c = pow(c, vec3<f32>(1.0 / 2.2));
    return vec4<f32>(c, 1.0);
}
