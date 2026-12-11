use serde::{Deserialize, Serialize};

pub const MAX_OBJS: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Kind {
    Cube, Sphere, Cylinder, Cone, Torus, Disc,
    Pyramid, Lattice, SymLattice, Capsule, Octahedron, RoundedBox,
    HexPrism, TriPrism, Cross, Menger, Mandelbulb, Gyroid,
    Rock, ChainLink, DeathStar, Egg, Tube, Arch,
    Stairs, Saturn, Twisted, Pumpkin, Blobs, Heart,
    Star, Spring, Crystal, Dome, Ramp, Arc,
    Bowl, Vase, Column, Barrel, Dumbbell, Gear,
    RibbonTorus, Cloud, Mandelbox, Frame, Lens, WaveSlab,
    Hyperboloid,
}

impl Kind {
    pub const ALL: [Kind; 49] = [
        Kind::Cube, Kind::Sphere, Kind::Cylinder, Kind::Cone, Kind::Torus,
        Kind::Disc, Kind::Pyramid, Kind::Lattice, Kind::SymLattice, Kind::Capsule,
        Kind::Octahedron, Kind::RoundedBox, Kind::HexPrism, Kind::TriPrism, Kind::Cross,
        Kind::Menger, Kind::Mandelbulb, Kind::Gyroid, Kind::Rock, Kind::ChainLink,
        Kind::DeathStar, Kind::Egg, Kind::Tube, Kind::Arch, Kind::Stairs,
        Kind::Saturn, Kind::Twisted, Kind::Pumpkin, Kind::Blobs, Kind::Heart,
        Kind::Star, Kind::Spring, Kind::Crystal, Kind::Dome, Kind::Ramp,
        Kind::Arc, Kind::Bowl, Kind::Vase, Kind::Column, Kind::Barrel,
        Kind::Dumbbell, Kind::Gear, Kind::RibbonTorus, Kind::Cloud, Kind::Mandelbox,
        Kind::Frame, Kind::Lens, Kind::WaveSlab, Kind::Hyperboloid,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Cube => "Cube",
            Kind::Sphere => "Sphere",
            Kind::Cylinder => "Cylinder",
            Kind::Cone => "Cone",
            Kind::Torus => "Torus",
            Kind::Disc => "Disc",
            Kind::Pyramid => "Pyramid",
            Kind::Lattice => "Lattice",
            Kind::SymLattice => "Sym. Lattice",
            Kind::Capsule => "Capsule",
            Kind::Octahedron => "Octahedron",
            Kind::RoundedBox => "Rounded Box",
            Kind::HexPrism => "Hex Prism",
            Kind::TriPrism => "Tri Prism",
            Kind::Cross => "Cross",
            Kind::Menger => "Menger Sponge",
            Kind::Mandelbulb => "Mandelbulb",
            Kind::Gyroid => "Gyroid",
            Kind::Rock => "Rock",
            Kind::ChainLink => "Chain Link",
            Kind::DeathStar => "Death Star",
            Kind::Egg => "Egg",
            Kind::Tube => "Tube",
            Kind::Arch => "Arch",
            Kind::Stairs => "Stairs",
            Kind::Saturn => "Saturn",
            Kind::Twisted => "Twisted Box",
            Kind::Pumpkin => "Pumpkin",
            Kind::Blobs => "Metaballs",
            Kind::Heart => "Heart",
            Kind::Star => "Star",
            Kind::Spring => "Spring",
            Kind::Crystal => "Crystal",
            Kind::Dome => "Dome",
            Kind::Ramp => "Ramp",
            Kind::Arc => "Arc",
            Kind::Bowl => "Bowl",
            Kind::Vase => "Vase",
            Kind::Column => "Column",
            Kind::Barrel => "Barrel",
            Kind::Dumbbell => "Dumbbell",
            Kind::Gear => "Gear",
            Kind::RibbonTorus => "Ribbon Torus",
            Kind::Cloud => "Cloud",
            Kind::Mandelbox => "Mandelbox",
            Kind::Frame => "Frame",
            Kind::Lens => "Lens",
            Kind::WaveSlab => "Wave Slab",
            Kind::Hyperboloid => "Cooling Tower",
        }
    }
    pub fn id(self) -> u32 {
        match self {
            Kind::Cube => 0,
            Kind::Sphere => 1,
            Kind::Cylinder => 2,
            Kind::Cone => 3,
            Kind::Torus => 4,
            Kind::Disc => 5,
            Kind::Pyramid => 6,
            Kind::Lattice => 7,
            Kind::SymLattice => 8,
            Kind::Capsule => 9,
            Kind::Octahedron => 10,
            Kind::RoundedBox => 11,
            Kind::HexPrism => 12,
            Kind::TriPrism => 13,
            Kind::Cross => 14,
            Kind::Menger => 15,
            Kind::Mandelbulb => 16,
            Kind::Gyroid => 17,
            Kind::Rock => 18,
            Kind::ChainLink => 19,
            Kind::DeathStar => 20,
            Kind::Egg => 21,
            Kind::Tube => 22,
            Kind::Arch => 23,
            Kind::Stairs => 24,
            Kind::Saturn => 25,
            Kind::Twisted => 26,
            Kind::Pumpkin => 27,
            Kind::Blobs => 28,
            Kind::Heart => 29,
            Kind::Star => 30,
            Kind::Spring => 31,
            Kind::Crystal => 32,
            Kind::Dome => 33,
            Kind::Ramp => 34,
            Kind::Arc => 35,
            Kind::Bowl => 36,
            Kind::Vase => 37,
            Kind::Column => 38,
            Kind::Barrel => 39,
            Kind::Dumbbell => 40,
            Kind::Gear => 41,
            Kind::RibbonTorus => 42,
            Kind::Cloud => 43,
            Kind::Mandelbox => 44,
            Kind::Frame => 45,
            Kind::Lens => 46,
            Kind::WaveSlab => 47,
            Kind::Hyperboloid => 48,
        }
    }
    pub fn default_size(self) -> [f32; 3] {
        match self {
            Kind::Torus => [1.0, 0.3, 1.0],
            Kind::Disc => [1.5, 0.05, 1.5],
            Kind::Lattice => [2.0, 2.0, 2.0],
            Kind::SymLattice => [2.0, 2.0, 2.0],
            Kind::Gyroid => [2.0, 2.0, 2.0],
            Kind::Capsule => [0.5, 0.8, 0.5],
            Kind::Cross => [1.4, 1.0, 1.0],
            Kind::Mandelbulb => [1.3, 1.3, 1.3],
            Kind::ChainLink => [0.6, 0.9, 0.5],
            Kind::DeathStar => [1.3, 1.3, 1.3],
            Kind::Egg => [0.8, 1.1, 0.8],
            Kind::Arch => [1.6, 1.5, 0.5],
            Kind::Stairs => [1.0, 1.0, 1.5],
            Kind::Twisted => [0.7, 1.5, 0.7],
            Kind::Heart => [1.0, 1.0, 0.6],
            Kind::Star => [1.0, 1.0, 0.4],
            Kind::Spring => [1.0, 1.5, 1.0],
            Kind::Crystal => [0.6, 1.4, 0.6],
            Kind::Ramp => [1.5, 0.8, 1.5],
            Kind::Arc => [1.0, 0.25, 1.0],
            Kind::Vase => [1.0, 1.4, 1.0],
            Kind::Column => [0.5, 1.8, 0.5],
            Kind::Barrel => [0.8, 1.0, 0.8],
            Kind::Dumbbell => [0.5, 0.8, 0.5],
            Kind::Gear => [1.0, 0.25, 1.0],
            Kind::RibbonTorus => [1.0, 0.3, 1.0],
            Kind::Mandelbox => [1.5, 1.5, 1.5],
            Kind::Frame => [1.2, 1.2, 0.15],
            Kind::Lens => [1.0, 1.0, 0.35],
            Kind::WaveSlab => [2.0, 0.6, 2.0],
            Kind::Hyperboloid => [1.0, 1.6, 1.0],
            _ => [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Op { Union, Subtract, Intersect }

#[derive(Clone, Serialize, Deserialize)]
pub struct Material {
    pub color: [f32; 3],
    pub color2: [f32; 3],
    pub pattern: u32, // 0 none, 1 checker, 2 stripes, 3 noise, 4 marble
    pub pattern_scale: f32,
    pub reflect: f32,
    pub transparency: f32,
    pub ior: f32,
    pub roughness: f32,
    pub specular: f32,
    pub emissive: f32,
    pub metallic: f32,
}

impl Default for Material {
    fn default() -> Self {
        Material {
            color: [0.8, 0.8, 0.8], color2: [0.2, 0.2, 0.2], pattern: 0, pattern_scale: 1.0,
            reflect: 0.0, transparency: 0.0, ior: 1.5, roughness: 0.0, specular: 0.3,
            emissive: 0.0, metallic: 0.0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Object {
    pub name: String,
    pub kind: Kind,
    pub visible: bool,
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub size: [f32; 3],
    pub extra: f32, // lattice cell size
    pub op: Op,
    pub mat: Material,
    #[serde(default)]
    pub light: f32,
}

impl Object {
    pub fn new(kind: Kind, pos: [f32; 3], n: usize) -> Self {
        let mut o = Object {
            name: format!("{} {}", kind.name(), n), kind, visible: true, pos, rot: [0.0; 3],
            size: kind.default_size(), extra: 1.2, op: Op::Union, mat: Material::default(), light: 0.0,
        };
        if kind == Kind::Saturn { o.rot = [18.0, 0.0, 12.0]; }
        o
    }
    pub fn radius(&self) -> f32 {
        let s = self.size;
        match self.kind {
            Kind::Torus => s[0] + s[1],
            Kind::Saturn => s[0] * 2.2,
            _ => (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt(),
        }
    }
    fn gpu(&self) -> GpuObj {
        let r = rot_matrix(self.rot);
        let mut inv = [[0.0f32; 4]; 4];
        for i in 0..3 {
            let mut t = 0.0;
            for j in 0..3 {
                inv[j][i] = r[j][i];
                t -= r[j][i] * self.pos[j];
            }
            inv[3][i] = t;
        }
        inv[3][3] = 1.0;
        let m = &self.mat;
        GpuObj {
            inv,
            size: [self.size[0], self.size[1], self.size[2], self.extra],
            col1: [m.color[0], m.color[1], m.color[2], m.pattern_scale],
            col2: [m.color2[0], m.color2[1], m.color2[2], m.pattern as f32],
            m1: [m.reflect, m.transparency, m.ior, m.roughness],
            m2: [m.emissive, m.specular, m.metallic, self.light],
            info: [
                self.kind.id(),
                match self.op { Op::Union => 0, Op::Subtract => 1, Op::Intersect => 2 },
                0, 0,
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuObj {
    inv: [[f32; 4]; 4],
    size: [f32; 4],
    col1: [f32; 4],
    col2: [f32; 4],
    m1: [f32; 4],
    m2: [f32; 4],
    info: [u32; 4],
}

fn mm(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0f32; 3]; 3];
    for i in 0..3 { for j in 0..3 { for k in 0..3 { o[i][j] += a[i][k] * b[k][j]; } } }
    o
}

pub fn rot_matrix(deg: [f32; 3]) -> [[f32; 3]; 3] {
    let (sx, cx) = deg[0].to_radians().sin_cos();
    let (sy, cy) = deg[1].to_radians().sin_cos();
    let (sz, cz) = deg[2].to_radians().sin_cos();
    let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    mm(&rz, &mm(&ry, &rx))
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Sky {
    pub sun_az: f32,
    pub sun_el: f32,
    pub sun_intensity: f32,
    pub sun_size: f32,
    pub sun_glow: f32,
    pub halo: f32,
    pub stars: f32,
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub haze: f32,
    pub fog: f32,
    pub fog_color: [f32; 3],
    pub clouds: bool,
    pub cloud_cover: f32,
    pub cloud_scale: f32,
    pub cloud_soft: f32,
    pub cloud_seed: f32,
    pub cloud_color: [f32; 3],
}

impl Sky {
    pub fn day() -> Self {
        Sky {
            sun_az: 140.0, sun_el: 38.0, sun_intensity: 1.0, sun_size: 1.0, sun_glow: 0.35, halo: 0.0, stars: 0.0,
            zenith: [0.14, 0.34, 0.80], horizon: [0.78, 0.86, 0.96],
            haze: 0.006, fog: 0.0, fog_color: [0.8, 0.85, 0.9],
            clouds: true, cloud_cover: 0.45, cloud_scale: 0.9, cloud_soft: 0.35, cloud_seed: 1.0,
            cloud_color: [1.0, 1.0, 1.0],
        }
    }
    pub fn sunset() -> Self {
        Sky {
            sun_az: 140.0, sun_el: 3.0, sun_intensity: 1.0, sun_size: 1.6, sun_glow: 0.6, halo: 0.6, stars: 0.0,
            zenith: [0.18, 0.22, 0.55], horizon: [1.0, 0.52, 0.28],
            haze: 0.015, fog: 0.0, fog_color: [1.0, 0.6, 0.4],
            clouds: true, cloud_cover: 0.6, cloud_scale: 0.9, cloud_soft: 0.4, cloud_seed: 3.0,
            cloud_color: [1.0, 0.8, 0.7],
        }
    }
    pub fn night() -> Self {
        Sky {
            sun_az: 140.0, sun_el: -25.0, sun_intensity: 1.0, sun_size: 1.0, sun_glow: 0.2, halo: 0.0, stars: 1.0,
            zenith: [0.02, 0.04, 0.12], horizon: [0.08, 0.1, 0.2],
            haze: 0.004, fog: 0.0, fog_color: [0.1, 0.12, 0.2],
            clouds: false, cloud_cover: 0.3, cloud_scale: 0.9, cloud_soft: 0.4, cloud_seed: 1.0,
            cloud_color: [0.5, 0.55, 0.7],
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Water {
    pub enabled: bool,
    pub level: f32,
    pub wave_height: f32,
    pub wave_scale: f32,
    pub foam: f32,
    pub color: [f32; 3],
    pub clarity: f32,
    pub ior: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Ground {
    pub enabled: bool,
    pub level: f32,
    pub color: [f32; 3],
    pub color2: [f32; 3],
    pub pattern: u32,
    pub scale: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: [f32; 3],
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RenderSettings {
    pub mode: u32, // 0 preview, 1 path tracing
    pub scale: f32,
    pub bounces: u32,
    pub fov: f32,
    pub export_w: u32,
    pub export_h: u32,
    pub export_spp: u32,
    #[serde(default)]
    pub aperture: f32,
    #[serde(default = "d_focus")]
    pub focus: f32,
    #[serde(default = "d_one")]
    pub exposure: f32,
    #[serde(default = "d_one")]
    pub saturation: f32,
    #[serde(default)]
    pub vignette: f32,
}

fn d_focus() -> f32 { 14.0 }
fn d_one() -> f32 { 1.0 }

#[derive(Clone, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub sky: Sky,
    pub water: Water,
    pub ground: Ground,
    pub cam: Cam,
    pub render: RenderSettings,
}

impl Default for Scene {
    fn default() -> Self {
        let mut lat = Object::new(Kind::SymLattice, [0.0, 2.8, 0.0], 1);
        lat.size = [2.5, 2.5, 2.5];
        lat.extra = 1.25;
        lat.mat.color = [1.0, 0.78, 0.34];
        lat.mat.reflect = 0.8;
        lat.mat.metallic = 1.0;
        lat.mat.roughness = 0.1;

        let mut sph = Object::new(Kind::Sphere, [4.5, 0.6, 0.5], 1);
        sph.mat.color = [0.75, 0.15, 0.12];

        let mut cube = Object::new(Kind::Cube, [-4.5, 0.8, -1.0], 1);
        cube.size = [0.8, 0.8, 0.8];
        cube.rot = [0.0, 25.0, 0.0];
        cube.mat.color = [0.9, 0.9, 0.95];
        cube.mat.reflect = 0.9;
        cube.mat.metallic = 1.0;
        cube.mat.roughness = 0.02;

        Scene {
            objects: vec![lat, sph, cube],
            sky: Sky::day(),
            water: Water {
                enabled: true, level: 0.0, wave_height: 0.25, wave_scale: 1.0, foam: 0.15,
                color: [0.04, 0.30, 0.36], clarity: 5.0, ior: 1.33,
            },
            ground: Ground {
                enabled: true, level: -4.0, color: [0.75, 0.65, 0.45], color2: [0.45, 0.38, 0.25],
                pattern: 3, scale: 0.6,
            },
            cam: Cam { yaw: 0.6, pitch: 0.28, dist: 16.0, target: [0.0, 1.5, 0.0] },
            render: RenderSettings {
                mode: 0, scale: 1.0, bounces: 6, fov: 60.0,
                export_w: 1920, export_h: 1080, export_spp: 256,
                aperture: 0.0, focus: 14.0, exposure: 1.0, saturation: 1.0, vignette: 0.0,
            },
        }
    }
}

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-8);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Scene {
    // (pos, fwd, right, up)
    pub fn cam_vectors(&self) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
        let c = &self.cam;
        let (sy, cy) = c.yaw.sin_cos();
        let (sp, cp) = c.pitch.sin_cos();
        let pos = [
            c.target[0] + c.dist * cp * sy,
            c.target[1] + c.dist * sp,
            c.target[2] + c.dist * cp * cy,
        ];
        let f = norm([c.target[0] - pos[0], c.target[1] - pos[1], c.target[2] - pos[2]]);
        let r = norm(cross(f, [0.0, 1.0, 0.0]));
        let u = cross(r, f);
        (pos, f, r, u)
    }

    pub fn pack_objects(&self, sel: Option<usize>) -> (Vec<GpuObj>, u32) {
        let mut v = Vec::new();
        let mut selp = u32::MAX;
        for (i, o) in self.objects.iter().enumerate() {
            if !o.visible || v.len() >= MAX_OBJS { continue; }
            if Some(i) == sel { selp = v.len() as u32; }
            v.push(o.gpu());
        }
        (v, selp)
    }
}

// ---------------- random + prefabs ----------------
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345);
        Rng((n ^ 0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / 16777216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

pub fn random_object(r: &mut Rng, at: [f32; 3], n: usize) -> Object {
    let k = Kind::ALL[(r.next() % Kind::ALL.len() as u64) as usize];
    let pos = [at[0] + r.range(-7.0, 7.0), at[1] + r.range(0.5, 4.0), at[2] + r.range(-7.0, 7.0)];
    let mut o = Object::new(k, pos, n);
    let sc = r.range(0.6, 1.6);
    o.size = [o.size[0] * sc, o.size[1] * sc, o.size[2] * sc];
    if k != Kind::Saturn {
        o.rot = [r.range(0.0, 360.0), r.range(0.0, 360.0), r.range(0.0, 360.0)];
    }
    o.mat.color = [r.f(), r.f(), r.f()];
    o.mat.color2 = [r.f(), r.f(), r.f()];
    o.mat.pattern = (r.next() % 5) as u32;
    o.mat.pattern_scale = r.range(1.0, 6.0);
    match r.next() % 4 {
        0 => { o.mat.reflect = 0.8; o.mat.metallic = 1.0; o.mat.roughness = r.range(0.0, 0.25); }
        1 => {
            o.mat.transparency = 0.9;
            o.mat.ior = r.range(1.3, 1.9);
            o.mat.color = [0.6 + 0.4 * o.mat.color[0], 0.6 + 0.4 * o.mat.color[1], 0.6 + 0.4 * o.mat.color[2]];
            o.mat.pattern = 0;
        }
        2 => { if r.f() < 0.4 { o.mat.emissive = r.range(0.8, 2.0); } else { o.mat.reflect = 0.3; } }
        _ => {}
    }
    o
}

pub const PREFABS: [&str; 17] = [
    "Tree", "Snowman", "Mushroom", "Tower", "Gate", "Robot", "Lamp", "Campfire", "Pillars",
    "House", "Lighthouse", "Rocket", "UFO", "Cactus", "Pagoda", "Bridge", "Windmill",
];

pub fn prefab(name: &str, at: [f32; 3]) -> Vec<Object> {
    let mk = |kind: Kind, p: [f32; 3], size: [f32; 3], color: [f32; 3], label: &str| -> Object {
        let mut o = Object::new(kind, [at[0] + p[0], at[1] + p[1], at[2] + p[2]], 0);
        o.size = size;
        o.mat.color = color;
        o.name = format!("{} {}", name, label);
        o
    };
    let mut v: Vec<Object> = Vec::new();
    match name {
        "Tree" => {
            v.push(mk(Kind::Cylinder, [0.0, 1.0, 0.0], [0.25, 1.0, 0.25], [0.4, 0.26, 0.12], "trunk"));
            v.push(mk(Kind::Cone, [0.0, 2.6, 0.0], [1.3, 1.0, 1.3], [0.08, 0.42, 0.14], "leaves a"));
            v.push(mk(Kind::Cone, [0.0, 3.5, 0.0], [1.0, 0.9, 1.0], [0.1, 0.48, 0.16], "leaves b"));
            v.push(mk(Kind::Cone, [0.0, 4.3, 0.0], [0.7, 0.8, 0.7], [0.12, 0.55, 0.2], "leaves c"));
        }
        "Snowman" => {
            let w = [0.95, 0.96, 1.0];
            v.push(mk(Kind::Sphere, [0.0, 0.9, 0.0], [0.9; 3], w, "body"));
            v.push(mk(Kind::Sphere, [0.0, 2.3, 0.0], [0.65; 3], w, "torso"));
            v.push(mk(Kind::Sphere, [0.0, 3.3, 0.0], [0.45; 3], w, "head"));
            let mut nose = mk(Kind::Cone, [0.0, 3.3, 0.6], [0.07, 0.25, 0.07], [1.0, 0.45, 0.05], "nose");
            nose.rot = [90.0, 0.0, 0.0];
            v.push(nose);
            for x in [-0.17f32, 0.17] {
                v.push(mk(Kind::Sphere, [x, 3.45, 0.38], [0.06; 3], [0.02, 0.02, 0.02], "eye"));
            }
        }
        "Mushroom" => {
            v.push(mk(Kind::Cylinder, [0.0, 0.8, 0.0], [0.3, 0.8, 0.3], [0.95, 0.9, 0.75], "stem"));
            let mut cap = mk(Kind::Sphere, [0.0, 1.7, 0.0], [1.3, 0.75, 1.3], [0.8, 0.1, 0.08], "cap");
            cap.mat.color2 = [0.98, 0.95, 0.9];
            cap.mat.pattern = 3;
            cap.mat.pattern_scale = 5.0;
            v.push(cap);
        }
        "Tower" => {
            v.push(mk(Kind::Cylinder, [0.0, 2.0, 0.0], [1.0, 2.0, 1.0], [0.6, 0.58, 0.55], "body"));
            v.push(mk(Kind::Torus, [0.0, 4.0, 0.0], [1.1, 0.12, 1.0], [0.5, 0.48, 0.45], "ring"));
            v.push(mk(Kind::Cone, [0.0, 5.3, 0.0], [1.3, 1.3, 1.3], [0.7, 0.12, 0.1], "roof"));
            let mut win = mk(Kind::Sphere, [0.0, 3.0, 0.97], [0.18, 0.28, 0.1], [1.0, 0.85, 0.4], "window");
            win.mat.emissive = 1.5;
            v.push(win);
        }
        "Gate" => {
            let red = [0.75, 0.1, 0.08];
            v.push(mk(Kind::Cylinder, [-1.6, 1.6, 0.0], [0.22, 1.6, 0.22], red, "pillar l"));
            v.push(mk(Kind::Cylinder, [1.6, 1.6, 0.0], [0.22, 1.6, 0.22], red, "pillar r"));
            v.push(mk(Kind::Cube, [0.0, 2.7, 0.0], [2.3, 0.14, 0.2], red, "beam low"));
            v.push(mk(Kind::Cube, [0.0, 3.4, 0.0], [2.8, 0.18, 0.28], [0.1, 0.1, 0.1], "beam top"));
        }
        "Robot" => {
            let m = [0.7, 0.72, 0.78];
            v.push(mk(Kind::RoundedBox, [0.0, 2.0, 0.0], [0.7, 0.8, 0.45], m, "body"));
            v.push(mk(Kind::RoundedBox, [0.0, 3.2, 0.0], [0.45, 0.4, 0.4], m, "head"));
            for x in [-1.0f32, 1.0] {
                v.push(mk(Kind::Capsule, [x, 2.0, 0.0], [0.15, 0.55, 0.15], m, "arm"));
            }
            for x in [-0.4f32, 0.4] {
                v.push(mk(Kind::Capsule, [x, 0.65, 0.0], [0.18, 0.4, 0.18], m, "leg"));
            }
            for o in v.iter_mut() {
                o.mat.reflect = 0.35;
                o.mat.metallic = 0.8;
                o.mat.roughness = 0.2;
            }
            for x in [-0.18f32, 0.18] {
                let mut e = mk(Kind::Sphere, [x, 3.25, 0.4], [0.09; 3], [0.2, 0.9, 1.0], "eye");
                e.mat.emissive = 2.5;
                v.push(e);
            }
        }
        "House" => {
            v.push(mk(Kind::Cube, [0.0, 1.0, 0.0], [1.6, 1.0, 1.2], [0.92, 0.88, 0.78], "walls"));
            v.push(mk(Kind::Pyramid, [0.0, 2.9, 0.0], [1.9, 0.9, 1.9], [0.6, 0.2, 0.15], "roof"));
            v.push(mk(Kind::Cube, [0.0, 0.6, 1.2], [0.3, 0.55, 0.05], [0.3, 0.18, 0.1], "door"));
            let mut w = mk(Kind::Cube, [1.0, 1.2, 1.2], [0.28, 0.28, 0.04], [1.0, 0.85, 0.4], "window");
            w.mat.emissive = 1.2;
            v.push(w);
            v.push(mk(Kind::Cube, [-0.9, 3.1, 0.0], [0.15, 0.45, 0.15], [0.4, 0.35, 0.33], "chimney"));
        }
        "Lighthouse" => {
            v.push(mk(Kind::Cylinder, [0.0, 1.5, 0.0], [1.0, 1.5, 1.0], [0.95, 0.95, 0.95], "tower"));
            v.push(mk(Kind::Cylinder, [0.0, 2.3, 0.0], [1.02, 0.25, 1.02], [0.8, 0.1, 0.1], "band"));
            v.push(mk(Kind::Cylinder, [0.0, 3.1, 0.0], [1.3, 0.1, 1.3], [0.15, 0.15, 0.17], "gallery"));
            let mut lamp = mk(Kind::Sphere, [0.0, 3.6, 0.0], [0.45; 3], [1.0, 0.9, 0.6], "lamp");
            lamp.mat.emissive = 3.0;
            lamp.light = 40.0;
            v.push(lamp);
            v.push(mk(Kind::Cone, [0.0, 4.5, 0.0], [0.7, 0.5, 0.7], [0.8, 0.1, 0.1], "roof"));
        }
        "Rocket" => {
            let mut body = mk(Kind::Capsule, [0.0, 2.2, 0.0], [0.6, 1.2, 0.6], [0.95, 0.95, 0.97], "body");
            body.mat.reflect = 0.3;
            body.mat.metallic = 0.6;
            body.mat.roughness = 0.1;
            v.push(body);
            v.push(mk(Kind::Cone, [0.0, 4.2, 0.0], [0.6, 0.8, 0.6], [0.85, 0.1, 0.08], "nose"));
            for a in [0.0f32, 120.0, 240.0] {
                let r = a.to_radians();
                let mut fin = mk(Kind::Cube, [0.8 * r.cos(), 0.9, -0.8 * r.sin()], [0.45, 0.5, 0.05], [0.85, 0.1, 0.08], "fin");
                fin.rot = [0.0, a, 0.0];
                v.push(fin);
            }
            let mut win = mk(Kind::Sphere, [0.0, 3.0, 0.55], [0.22; 3], [0.3, 0.7, 1.0], "window");
            win.mat.emissive = 1.0;
            v.push(win);
            let mut fl = mk(Kind::Cone, [0.0, 0.2, 0.0], [0.4, 0.5, 0.4], [1.0, 0.55, 0.1], "flame");
            fl.rot = [180.0, 0.0, 0.0];
            fl.mat.emissive = 2.5;
            fl.light = 20.0;
            v.push(fl);
        }
        "UFO" => {
            let mut saucer = mk(Kind::Sphere, [0.0, 3.0, 0.0], [1.8, 0.4, 1.8], [0.7, 0.72, 0.78], "saucer");
            saucer.mat.reflect = 0.6;
            saucer.mat.metallic = 1.0;
            saucer.mat.roughness = 0.08;
            v.push(saucer);
            let mut dome = mk(Kind::Sphere, [0.0, 3.3, 0.0], [0.8, 0.65, 0.8], [0.7, 1.0, 0.9], "dome");
            dome.mat.transparency = 0.9;
            dome.mat.ior = 1.4;
            v.push(dome);
            for k in 0..8 {
                let a = std::f32::consts::TAU * k as f32 / 8.0;
                let mut l = mk(Kind::Sphere, [1.55 * a.cos(), 2.9, 1.55 * a.sin()], [0.09; 3], [1.0, 0.9, 0.3], "lamp");
                l.mat.emissive = 3.0;
                v.push(l);
            }
            let mut beam = mk(Kind::Cone, [0.0, 1.4, 0.0], [1.3, 1.5, 1.3], [0.8, 1.0, 0.7], "beam");
            beam.rot = [180.0, 0.0, 0.0];
            beam.mat.transparency = 0.8;
            beam.mat.emissive = 0.4;
            v.push(beam);
        }
        "Cactus" => {
            let g = [0.2, 0.5, 0.2];
            v.push(mk(Kind::Capsule, [0.0, 1.5, 0.0], [0.35, 1.2, 0.35], g, "trunk"));
            for sx in [-1.0f32, 1.0] {
                let mut arm = mk(Kind::Capsule, [0.6 * sx, 1.5, 0.0], [0.2, 0.35, 0.2], g, "arm h");
                arm.rot = [0.0, 0.0, 90.0];
                v.push(arm);
                v.push(mk(Kind::Capsule, [0.95 * sx, 1.95, 0.0], [0.2, 0.4, 0.2], g, "arm v"));
            }
        }
        "Pagoda" => {
            for i in 0..3 {
                let f = i as f32;
                let w = 1.5 - 0.3 * f;
                v.push(mk(Kind::Cube, [0.0, 0.5 + 1.3 * f, 0.0], [w, 0.5, w], [0.95, 0.9, 0.8], "tier"));
                v.push(mk(Kind::Pyramid, [0.0, 1.3 + 1.3 * f, 0.0], [w + 0.5, 0.3, w + 0.5], [0.55, 0.12, 0.1], "roof"));
            }
            v.push(mk(Kind::Cone, [0.0, 4.8, 0.0], [0.15, 0.6, 0.15], [0.8, 0.65, 0.2], "spire"));
        }
        "Bridge" => {
            for x in [-2.8f32, 0.0, 2.8] {
                v.push(mk(Kind::Arch, [x, 1.0, 0.0], [1.4, 1.0, 0.5], [0.65, 0.62, 0.58], "arch"));
            }
            v.push(mk(Kind::Cube, [0.0, 2.05, 0.0], [4.4, 0.1, 0.6], [0.55, 0.52, 0.5], "deck"));
        }
        "Windmill" => {
            v.push(mk(Kind::Cylinder, [0.0, 1.5, 0.0], [0.8, 1.5, 0.8], [0.93, 0.9, 0.82], "tower"));
            v.push(mk(Kind::Cone, [0.0, 3.5, 0.0], [1.0, 0.7, 1.0], [0.45, 0.28, 0.15], "roof"));
            v.push(mk(Kind::Sphere, [0.0, 3.0, 0.9], [0.15; 3], [0.3, 0.2, 0.1], "hub"));
            for a in [0.0f32, 90.0, 180.0, 270.0] {
                let r = a.to_radians();
                let mut blade = mk(Kind::Cube, [r.sin(), 3.0 + r.cos(), 0.95], [0.2, 0.9, 0.03], [0.9, 0.85, 0.75], "blade");
                blade.rot = [0.0, 0.0, -a];
                v.push(blade);
            }
        }
        "Lamp" => {
            v.push(mk(Kind::Cylinder, [0.0, 1.6, 0.0], [0.07, 1.6, 0.07], [0.12, 0.12, 0.14], "pole"));
            let mut bulb = mk(Kind::Sphere, [0.0, 3.3, 0.0], [0.2; 3], [1.0, 0.85, 0.55], "bulb");
            bulb.mat.emissive = 3.0;
            bulb.light = 30.0;
            v.push(bulb);
        }
        "Campfire" => {
            for a in [0.0f32, 60.0, 120.0] {
                let mut log = mk(Kind::Cylinder, [0.0, 0.18, 0.0], [0.1, 0.6, 0.1], [0.3, 0.18, 0.08], "log");
                log.rot = [75.0, a, 0.0];
                v.push(log);
            }
            let mut fire = mk(Kind::Cone, [0.0, 0.65, 0.0], [0.28, 0.5, 0.28], [1.0, 0.45, 0.08], "flame");
            fire.mat.emissive = 2.5;
            fire.light = 18.0;
            v.push(fire);
        }
        "Pillars" => {
            for k in 0..6 {
                let a = std::f32::consts::TAU * k as f32 / 6.0;
                v.push(mk(Kind::Tube, [3.0 * a.cos(), 1.5, 3.0 * a.sin()], [0.4, 1.5, 0.4], [0.75, 0.73, 0.68], "pillar"));
            }
            v.push(mk(Kind::Disc, [0.0, 0.05, 0.0], [3.8, 0.05, 3.8], [0.6, 0.58, 0.55], "floor"));
        }
        _ => {}
    }
    v
}

// ---------------- lights, presets, camera helpers ----------------
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuLight {
    pos: [f32; 4],
    color: [f32; 4],
}

pub const MATERIAL_PRESETS: [&str; 12] = [
    "Gold", "Chrome", "Copper", "Glass", "Ice", "Rubber", "Marble", "Wood", "Lava", "Neon", "Plastic", "Checker",
];

impl Material {
    pub fn preset(name: &str) -> Material {
        let mut m = Material::default();
        match name {
            "Gold" => { m.color = [1.0, 0.78, 0.34]; m.reflect = 0.8; m.metallic = 1.0; m.roughness = 0.1; }
            "Chrome" => { m.color = [0.9, 0.9, 0.95]; m.reflect = 0.9; m.metallic = 1.0; m.roughness = 0.02; }
            "Copper" => { m.color = [0.95, 0.5, 0.35]; m.reflect = 0.7; m.metallic = 1.0; m.roughness = 0.15; }
            "Glass" => { m.color = [0.95, 1.0, 1.0]; m.transparency = 0.95; m.ior = 1.5; m.specular = 0.8; }
            "Ice" => { m.color = [0.75, 0.9, 1.0]; m.transparency = 0.8; m.ior = 1.31; m.reflect = 0.05; m.specular = 0.6; }
            "Rubber" => { m.color = [0.1, 0.1, 0.12]; m.specular = 0.1; }
            "Marble" => {
                m.color = [0.92, 0.92, 0.9]; m.color2 = [0.35, 0.37, 0.4];
                m.pattern = 4; m.pattern_scale = 2.0; m.specular = 0.5; m.reflect = 0.08;
            }
            "Wood" => {
                m.color = [0.55, 0.33, 0.15]; m.color2 = [0.3, 0.17, 0.07];
                m.pattern = 4; m.pattern_scale = 6.0; m.specular = 0.15;
            }
            "Lava" => {
                m.color = [1.0, 0.35, 0.05]; m.color2 = [0.25, 0.02, 0.0];
                m.pattern = 3; m.pattern_scale = 3.0; m.emissive = 1.2;
            }
            "Neon" => { m.color = [0.2, 1.0, 0.8]; m.emissive = 3.0; }
            "Plastic" => { m.color = [0.8, 0.1, 0.1]; m.reflect = 0.12; m.specular = 0.8; m.roughness = 0.05; }
            "Checker" => { m.color = [0.95, 0.95, 0.95]; m.color2 = [0.05, 0.05, 0.05]; m.pattern = 1; m.pattern_scale = 2.0; }
            _ => {}
        }
        m
    }
}

impl Sky {
    pub fn overcast() -> Self {
        Sky {
            sun_az: 140.0, sun_el: 35.0, sun_intensity: 0.35, sun_size: 1.0, sun_glow: 0.2, halo: 0.0, stars: 0.0,
            zenith: [0.45, 0.5, 0.58], horizon: [0.72, 0.74, 0.78],
            haze: 0.012, fog: 0.0, fog_color: [0.7, 0.72, 0.76],
            clouds: true, cloud_cover: 0.9, cloud_scale: 0.9, cloud_soft: 0.6, cloud_seed: 7.0,
            cloud_color: [0.75, 0.77, 0.8],
        }
    }
    pub fn foggy() -> Self {
        Sky {
            sun_az: 140.0, sun_el: 20.0, sun_intensity: 0.6, sun_size: 1.0, sun_glow: 0.4, halo: 0.0, stars: 0.0,
            zenith: [0.55, 0.62, 0.7], horizon: [0.8, 0.82, 0.84],
            haze: 0.02, fog: 0.03, fog_color: [0.8, 0.82, 0.85],
            clouds: true, cloud_cover: 0.3, cloud_scale: 0.9, cloud_soft: 0.5, cloud_seed: 2.0,
            cloud_color: [0.9, 0.9, 0.92],
        }
    }
    pub fn alien() -> Self {
        Sky {
            sun_az: 140.0, sun_el: 25.0, sun_intensity: 1.0, sun_size: 2.5, sun_glow: 0.7, halo: 0.5, stars: 0.5,
            zenith: [0.25, 0.05, 0.35], horizon: [0.2, 0.7, 0.5],
            haze: 0.01, fog: 0.0, fog_color: [0.3, 0.8, 0.6],
            clouds: true, cloud_cover: 0.5, cloud_scale: 1.2, cloud_soft: 0.4, cloud_seed: 11.0,
            cloud_color: [0.9, 0.5, 1.0],
        }
    }
}

impl Scene {
    pub fn pack_lights(&self) -> Vec<GpuLight> {
        self.objects
            .iter()
            .filter(|o| o.visible && o.light > 0.0)
            .take(8)
            .map(|o| GpuLight {
                pos: [o.pos[0], o.pos[1], o.pos[2], o.size[0].max(0.02)],
                color: [o.mat.color[0] * o.light, o.mat.color[1] * o.light, o.mat.color[2] * o.light, 0.0],
            })
            .collect()
    }
    pub fn light_count(&self) -> u32 { self.pack_lights().len() as u32 }

    pub fn view_preset(&mut self, name: &str) {
        match name {
            "top" => { self.cam.pitch = 1.5; self.cam.yaw = 0.0; }
            "front" => { self.cam.pitch = 0.05; self.cam.yaw = 0.0; }
            "right" => { self.cam.pitch = 0.05; self.cam.yaw = 1.5708; }
            _ => { self.cam.pitch = 0.28; self.cam.yaw = 0.6; self.cam.dist = 16.0; self.cam.target = [0.0, 1.5, 0.0]; }
        }
    }

    pub fn frame_all(&mut self) {
        let vis: Vec<&Object> = self.objects.iter().filter(|o| o.visible).collect();
        if vis.is_empty() { return; }
        let mut mn = [f32::MAX; 3];
        let mut mx = [f32::MIN; 3];
        for o in &vis {
            let r = o.radius();
            for k in 0..3 {
                mn[k] = mn[k].min(o.pos[k] - r);
                mx[k] = mx[k].max(o.pos[k] + r);
            }
        }
        let c = [(mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5];
        let ext = ((mx[0] - mn[0]).powi(2) + (mx[1] - mn[1]).powi(2) + (mx[2] - mn[2]).powi(2)).sqrt() * 0.5;
        self.cam.target = c;
        self.cam.dist = (ext * 2.2).clamp(3.0, 120.0);
    }
}

// ---------------- demo scenes ----------------
pub const DEMOS: [&str; 5] = ["Island", "Space", "Night camp", "Fractal garden", "Glass gallery"];

fn mo(kind: Kind, pos: [f32; 3], size: [f32; 3], mat: Material) -> Object {
    let mut o = Object::new(kind, pos, 0);
    o.name = kind.name().to_string();
    o.size = size;
    o.mat = mat;
    o
}

fn col_mat(c: [f32; 3]) -> Material {
    let mut m = Material::default();
    m.color = c;
    m
}

fn light_obj(pos: [f32; 3], color: [f32; 3], intensity: f32, r: f32) -> Object {
    let mut o = Object::new(Kind::Sphere, pos, 0);
    o.name = "Light".into();
    o.size = [r; 3];
    o.mat.color = color;
    o.mat.emissive = 3.0;
    o.light = intensity;
    o
}

pub fn demo(name: &str) -> Scene {
    let mut sc = Scene::default();
    sc.objects.clear();
    match name {
        "Island" => {
            sc.sky = Sky::day();
            sc.water.enabled = true;
            sc.water.level = 0.0;
            sc.ground = Ground { enabled: true, level: -3.0, color: [0.8, 0.72, 0.5], color2: [0.6, 0.5, 0.35], pattern: 3, scale: 0.5 };
            let mut sand = col_mat([0.85, 0.77, 0.55]);
            sand.color2 = [0.65, 0.55, 0.38];
            sand.pattern = 3;
            sand.pattern_scale = 2.0;
            sc.objects.push(mo(Kind::Sphere, [0.0, -0.2, 0.0], [6.0, 1.7, 6.0], sand));
            for (x, z) in [(-1.5f32, 0.5f32), (1.2, -1.5), (2.0, 1.8)] {
                sc.objects.extend(prefab("Tree", [x, 1.25, z]));
            }
            sc.objects.extend(prefab("Lighthouse", [-3.0, 1.1, -2.0]));
            sc.objects.push(mo(Kind::Cloud, [-5.0, 9.0, -6.0], [2.0; 3], col_mat([1.0, 1.0, 1.0])));
            sc.cam = Cam { yaw: 0.7, pitch: 0.25, dist: 22.0, target: [0.0, 2.0, 0.0] };
        }
        "Space" => {
            sc.sky = Sky::night();
            sc.sky.haze = 0.0;
            sc.sky.stars = 1.0;
            sc.water.enabled = false;
            sc.ground.enabled = false;
            let mut blue = Material::preset("Marble");
            blue.color = [0.2, 0.45, 0.9];
            blue.color2 = [0.9, 0.95, 1.0];
            blue.pattern_scale = 1.5;
            sc.objects.push(mo(Kind::Sphere, [-7.0, 3.0, -5.0], [3.0; 3], blue));
            let mut gas = col_mat([0.9, 0.75, 0.5]);
            gas.color2 = [0.7, 0.5, 0.3];
            gas.pattern = 2;
            gas.pattern_scale = 4.0;
            sc.objects.push(mo(Kind::Saturn, [7.0, 4.5, -9.0], [1.6; 3], gas));
            sc.objects.push(mo(Kind::Sphere, [-2.0, 6.0, -3.0], [0.8; 3], col_mat([0.75, 0.75, 0.78])));
            sc.objects.extend(prefab("Rocket", [0.0, 0.0, 0.0]));
            sc.objects.extend(prefab("UFO", [-5.0, 1.5, 3.0]));
            sc.objects.push(light_obj([12.0, 12.0, 9.0], [1.0, 0.95, 0.85], 600.0, 0.5));
            sc.objects.push(light_obj([-12.0, 4.0, 10.0], [0.5, 0.6, 1.0], 200.0, 0.5));
            sc.cam = Cam { yaw: 0.4, pitch: 0.1, dist: 22.0, target: [0.0, 3.0, -2.0] };
        }
        "Night camp" => {
            sc.sky = Sky::night();
            sc.water.enabled = false;
            sc.ground = Ground { enabled: true, level: 0.0, color: [0.1, 0.18, 0.08], color2: [0.05, 0.1, 0.04], pattern: 3, scale: 1.5 };
            sc.objects.extend(prefab("Campfire", [0.0, 0.0, 0.0]));
            for k in 0..7 {
                let a = std::f32::consts::TAU * k as f32 / 7.0 + 0.3;
                let r = 6.5 + (k % 3) as f32 * 1.5;
                sc.objects.extend(prefab("Tree", [r * a.cos(), 0.0, r * a.sin()]));
            }
            let mut tent = mo(Kind::Pyramid, [2.8, 0.8, 1.5], [1.1, 0.8, 1.1], col_mat([0.75, 0.55, 0.3]));
            tent.rot = [0.0, 20.0, 0.0];
            sc.objects.push(tent);
            sc.objects.extend(prefab("Lamp", [-3.0, 0.0, 2.0]));
            sc.cam = Cam { yaw: 0.5, pitch: 0.2, dist: 14.0, target: [0.0, 1.5, 0.0] };
        }
        "Fractal garden" => {
            sc.sky = Sky::sunset();
            sc.water.enabled = false;
            sc.ground = Ground { enabled: true, level: 0.0, color: [0.85, 0.85, 0.85], color2: [0.2, 0.2, 0.22], pattern: 1, scale: 1.0 };
            sc.objects.push(mo(Kind::Mandelbulb, [0.0, 1.6, 0.0], [1.6; 3], Material::preset("Copper")));
            sc.objects.push(mo(Kind::Menger, [-5.0, 1.3, 0.0], [1.3; 3], Material::preset("Plastic")));
            sc.objects.push(mo(Kind::Mandelbox, [5.0, 1.6, 0.0], [1.6; 3], Material::preset("Gold")));
            let mut gy = mo(Kind::Gyroid, [0.0, 1.4, -6.0], [1.4; 3], col_mat([0.9, 0.9, 0.95]));
            gy.extra = 1.0;
            sc.objects.push(gy);
            sc.cam = Cam { yaw: 0.3, pitch: 0.22, dist: 16.0, target: [0.0, 1.5, -1.0] };
        }
        "Glass gallery" => {
            sc.sky = Sky::day();
            sc.water.enabled = false;
            sc.ground = Ground { enabled: true, level: 0.0, color: [0.9, 0.9, 0.9], color2: [0.08, 0.08, 0.1], pattern: 1, scale: 0.8 };
            let list = [
                (Kind::Sphere, 1.0f32, [1.0f32, 1.0, 1.0], "Glass"),
                (Kind::Torus, 0.35, [0.9, 0.3, 0.9], "Ice"),
                (Kind::Lens, 1.1, [1.0, 1.0, 0.4], "Glass"),
                (Kind::Crystal, 1.4, [0.6, 1.4, 0.6], "Ice"),
                (Kind::Heart, 1.0, [1.0, 1.0, 0.6], "Plastic"),
                (Kind::Star, 1.0, [1.0, 1.0, 0.4], "Gold"),
                (Kind::Vase, 1.3, [0.8, 1.3, 0.8], "Glass"),
            ];
            for (i, (k, y, sz, pm)) in list.iter().enumerate() {
                sc.objects.push(mo(*k, [-8.1 + 2.7 * i as f32, *y, 0.0], *sz, Material::preset(pm)));
            }
            sc.cam = Cam { yaw: 0.0, pitch: 0.18, dist: 18.0, target: [0.0, 1.0, 0.0] };
        }
        _ => {}
    }
    sc
}
