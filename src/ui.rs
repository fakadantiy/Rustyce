use crate::scene::*;
use egui::{DragValue, Slider};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Object, Sky, Water, Render }

pub enum Action { New, Save, Open, ExportPng, Undo, Redo }

pub struct UiState {
    pub tab: Tab,
    pub selected: Option<usize>,
    pub viewport: egui::Rect,
    pub status: String,
    pub array_n: u32,
}

impl UiState {
    pub fn new() -> Self {
        UiState {
            tab: Tab::Object,
            selected: None,
            viewport: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0)),
            status: String::from("ready"),
            array_n: 6,
        }
    }
}

const PATTERNS: [&str; 5] = ["None", "Checker", "Stripes", "Noise", "Marble"];

fn v3(ui: &mut egui::Ui, label: &str, v: &mut [f32; 3], speed: f32) {
    ui.horizontal(|ui| {
        ui.label(label);
        for x in v.iter_mut() {
            ui.add(DragValue::new(x).speed(speed));
        }
    });
}

fn col3(ui: &mut egui::Ui, label: &str, c: &mut [f32; 3]) {
    ui.horizontal(|ui| {
        ui.color_edit_button_rgb(c);
        ui.label(label);
    });
}

fn sl(ui: &mut egui::Ui, v: &mut f32, r: std::ops::RangeInclusive<f32>, t: &str) {
    ui.add(Slider::new(v, r).text(t));
}

fn pattern_combo(ui: &mut egui::Ui, id: &str, p: &mut u32) {
    egui::ComboBox::from_id_source(id)
        .selected_text(PATTERNS[(*p as usize).min(4)])
        .show_ui(ui, |ui| {
            for (i, n) in PATTERNS.iter().enumerate() {
                ui.selectable_value(p, i as u32, *n);
            }
        });
}

pub fn draw(
    ctx: &egui::Context,
    sc: &mut Scene,
    st: &mut UiState,
    actions: &mut Vec<Action>,
    export_prog: Option<f32>,
) {
    egui::TopBottomPanel::top("top").show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.button("New").clicked() { actions.push(Action::New); }
            if ui.button("Open...").clicked() { actions.push(Action::Open); }
            if ui.button("Save...").clicked() { actions.push(Action::Save); }
            if ui.button("Undo").clicked() { actions.push(Action::Undo); }
            if ui.button("Redo").clicked() { actions.push(Action::Redo); }
            ui.separator();
            ui.label("View:");
            ui.selectable_value(&mut sc.render.mode, 0, "Preview");
            ui.selectable_value(&mut sc.render.mode, 1, "Path tracing");
            ui.separator();
            if ui.button("Top").clicked() { sc.view_preset("top"); }
            if ui.button("Front").clicked() { sc.view_preset("front"); }
            if ui.button("Right").clicked() { sc.view_preset("right"); }
            if ui.button("Persp").clicked() { sc.view_preset("persp"); }
            if ui.button("Frame all").clicked() { sc.frame_all(); }
            ui.menu_button("Demos", |ui| {
                for d in DEMOS {
                    if ui.button(d).clicked() {
                        let r = sc.render.clone();
                        *sc = demo(d);
                        sc.render = r;
                        st.selected = None;
                        ui.close_menu();
                    }
                }
            });
            ui.separator();
            ui.label(&st.status);
        });
    });

    egui::SidePanel::left("left").default_width(190.0).show(ctx, |ui| {
        egui::ScrollArea::vertical().id_source("left_scroll").show(ui, |ui| {
        ui.heading("Create");
        egui::CollapsingHeader::new("Primitives").default_open(true).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for k in Kind::ALL {
                    if ui.button(k.name()).clicked() {
                        let n = sc.objects.len() + 1;
                        let t = sc.cam.target;
                        sc.objects.push(Object::new(k, [t[0], t[1] + 1.0, t[2]], n));
                        st.selected = Some(sc.objects.len() - 1);
                        st.tab = Tab::Object;
                    }
                }
            });
        });
        egui::CollapsingHeader::new("Prefabs / random").default_open(true).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let t = sc.cam.target;
                let by = if sc.water.enabled { sc.water.level } else if sc.ground.enabled { sc.ground.level } else { t[1] };
                if ui.button("Point light").clicked() {
                    let n = sc.objects.len() + 1;
                    let mut o = Object::new(Kind::Sphere, [t[0], t[1] + 3.0, t[2]], n);
                    o.name = format!("Light {}", n);
                    o.size = [0.15; 3];
                    o.mat.color = [1.0, 0.85, 0.6];
                    o.mat.emissive = 3.0;
                    o.light = 25.0;
                    sc.objects.push(o);
                    st.selected = Some(sc.objects.len() - 1);
                }
                for name in PREFABS {
                    if ui.button(name).clicked() {
                        sc.objects.extend(prefab(name, [t[0], by, t[2]]));
                    }
                }
                if ui.button("Random object").clicked() {
                    let mut r = Rng::new();
                    let n = sc.objects.len() + 1;
                    sc.objects.push(random_object(&mut r, t, n));
                    st.selected = Some(sc.objects.len() - 1);
                }
                if ui.button("Random scene").clicked() {
                    let mut r = Rng::new();
                    for _ in 0..12 {
                        let n = sc.objects.len() + 1;
                        sc.objects.push(random_object(&mut r, t, n));
                    }
                }
            });
        });
        ui.separator();
        ui.heading("Objects");
        ui.horizontal(|ui| {
            if ui.button("Duplicate").clicked() {
                if let Some(i) = st.selected.filter(|&i| i < sc.objects.len()) {
                    let mut o = sc.objects[i].clone();
                    o.name = format!("{} copy", o.name);
                    o.pos[0] += 1.0;
                    sc.objects.push(o);
                    st.selected = Some(sc.objects.len() - 1);
                }
            }
            if ui.button("Delete").clicked() {
                if let Some(i) = st.selected.filter(|&i| i < sc.objects.len()) {
                    sc.objects.remove(i);
                    st.selected = None;
                }
            }
        });
        if let Some(i) = st.selected.filter(|&i| i < sc.objects.len()) {
            ui.horizontal(|ui| {
                ui.label("array");
                ui.add(DragValue::new(&mut st.array_n).clamp_range(2..=64));
                if ui.small_button("radial").clicked() {
                    let src = sc.objects[i].clone();
                    let c = sc.cam.target;
                    let n = st.array_n;
                    for k in 1..n {
                        let a = std::f32::consts::TAU * k as f32 / n as f32;
                        let (sa, ca) = a.sin_cos();
                        let (dx, dz) = (src.pos[0] - c[0], src.pos[2] - c[2]);
                        let mut o = src.clone();
                        o.name = format!("{} {}", src.name, k);
                        o.pos[0] = c[0] + dx * ca + dz * sa;
                        o.pos[2] = c[2] - dx * sa + dz * ca;
                        o.rot[1] += a.to_degrees();
                        sc.objects.push(o);
                    }
                }
                if ui.small_button("linear").clicked() {
                    let src = sc.objects[i].clone();
                    let step = src.radius() * 2.0 + 0.2;
                    for k in 1..st.array_n {
                        let mut o = src.clone();
                        o.name = format!("{} {}", src.name, k);
                        o.pos[0] += step * k as f32;
                        sc.objects.push(o);
                    }
                }
            });
        }
        egui::ScrollArea::vertical().id_source("objlist").max_height(260.0).show(ui, |ui| {
            for i in 0..sc.objects.len() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut sc.objects[i].visible, "");
                    let name = sc.objects[i].name.clone();
                    if ui.selectable_label(st.selected == Some(i), name).clicked() {
                        st.selected = Some(i);
                        st.tab = Tab::Object;
                    }
                });
            }
        });
    });
    });

    egui::SidePanel::right("right").default_width(310.0).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut st.tab, Tab::Object, "Object");
            ui.selectable_value(&mut st.tab, Tab::Sky, "Sky Lab");
            ui.selectable_value(&mut st.tab, Tab::Water, "Water/Ground");
            ui.selectable_value(&mut st.tab, Tab::Render, "Render");
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match st.tab {
            Tab::Object => {
                let Some(i) = st.selected.filter(|&i| i < sc.objects.len()) else {
                    ui.label("click an object in the viewport or in the list");
                    return;
                };
                let o = &mut sc.objects[i];
                ui.text_edit_singleline(&mut o.name);
                ui.label(format!("type: {}", o.kind.name()));
                v3(ui, "pos ", &mut o.pos, 0.05);
                v3(ui, "rot ", &mut o.rot, 1.0);
                v3(ui, "size", &mut o.size, 0.02);
                match o.kind {
                    Kind::Lattice | Kind::SymLattice | Kind::Gyroid => { sl(ui, &mut o.extra, 0.2..=4.0, "cell / period"); }
                    Kind::RoundedBox => { sl(ui, &mut o.extra, 0.0..=5.0, "rounding"); }
                    Kind::Spring => { sl(ui, &mut o.extra, 0.2..=3.0, "pitch"); }
                    _ => {}
                }
                ui.horizontal(|ui| {
                    ui.label("boolean:");
                    ui.selectable_value(&mut o.op, Op::Union, "union");
                    ui.selectable_value(&mut o.op, Op::Subtract, "subtract");
                    ui.selectable_value(&mut o.op, Op::Intersect, "intersect");
                });
                sl(ui, &mut o.light, 0.0..=200.0, "light intensity (0 = off)");
                ui.separator();
                ui.heading("Material");
                ui.horizontal_wrapped(|ui| {
                    for name in MATERIAL_PRESETS {
                        if ui.small_button(name).clicked() {
                            o.mat = Material::preset(name);
                        }
                    }
                });
                let m = &mut o.mat;
                col3(ui, "color", &mut m.color);
                col3(ui, "color 2", &mut m.color2);
                ui.horizontal(|ui| {
                    ui.label("pattern");
                    pattern_combo(ui, "mpat", &mut m.pattern);
                });
                sl(ui, &mut m.pattern_scale, 0.1..=20.0, "pattern scale");
                sl(ui, &mut m.reflect, 0.0..=1.0, "reflection");
                sl(ui, &mut m.metallic, 0.0..=1.0, "metallic tint");
                sl(ui, &mut m.roughness, 0.0..=1.0, "roughness");
                sl(ui, &mut m.transparency, 0.0..=1.0, "transparency");
                sl(ui, &mut m.ior, 1.0..=2.5, "refraction (ior)");
                sl(ui, &mut m.specular, 0.0..=1.0, "specular");
                sl(ui, &mut m.emissive, 0.0..=5.0, "glow");
            }
            Tab::Sky => {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Day").clicked() { sc.sky = Sky::day(); }
                    if ui.button("Sunset").clicked() { sc.sky = Sky::sunset(); }
                    if ui.button("Night").clicked() { sc.sky = Sky::night(); }
                    if ui.button("Overcast").clicked() { sc.sky = Sky::overcast(); }
                    if ui.button("Foggy").clicked() { sc.sky = Sky::foggy(); }
                    if ui.button("Alien").clicked() { sc.sky = Sky::alien(); }
                });
                let s = &mut sc.sky;
                ui.heading("Sun");
                sl(ui, &mut s.sun_az, 0.0..=360.0, "azimuth");
                sl(ui, &mut s.sun_el, -30.0..=90.0, "elevation");
                sl(ui, &mut s.sun_intensity, 0.0..=3.0, "intensity");
                sl(ui, &mut s.sun_size, 0.2..=5.0, "disk size");
                sl(ui, &mut s.sun_glow, 0.0..=1.0, "glow");
                sl(ui, &mut s.halo, 0.0..=1.0, "halo ring");
                sl(ui, &mut s.stars, 0.0..=1.0, "stars");
                ui.heading("Atmosphere");
                col3(ui, "zenith", &mut s.zenith);
                col3(ui, "horizon", &mut s.horizon);
                sl(ui, &mut s.haze, 0.0..=0.1, "haze");
                sl(ui, &mut s.fog, 0.0..=0.2, "fog");
                col3(ui, "fog color", &mut s.fog_color);
                ui.heading("Clouds");
                ui.checkbox(&mut s.clouds, "cumulus layer");
                sl(ui, &mut s.cloud_cover, 0.0..=1.0, "cover");
                sl(ui, &mut s.cloud_scale, 0.2..=4.0, "scale");
                sl(ui, &mut s.cloud_soft, 0.05..=1.0, "softness");
                sl(ui, &mut s.cloud_seed, 0.0..=50.0, "seed");
                col3(ui, "cloud color", &mut s.cloud_color);
            }
            Tab::Water => {
                let w = &mut sc.water;
                ui.heading("Water plane");
                ui.checkbox(&mut w.enabled, "enabled");
                sl(ui, &mut w.level, -10.0..=10.0, "level");
                sl(ui, &mut w.wave_height, 0.0..=1.5, "wave height");
                sl(ui, &mut w.wave_scale, 0.1..=5.0, "wave scale");
                sl(ui, &mut w.foam, 0.0..=1.0, "foam");
                col3(ui, "water color", &mut w.color);
                sl(ui, &mut w.clarity, 0.2..=40.0, "clarity");
                sl(ui, &mut w.ior, 1.0..=2.0, "refraction");
                ui.separator();
                let g = &mut sc.ground;
                ui.heading("Ground plane");
                ui.checkbox(&mut g.enabled, "enabled");
                sl(ui, &mut g.level, -20.0..=10.0, "level");
                col3(ui, "color", &mut g.color);
                col3(ui, "color 2", &mut g.color2);
                ui.horizontal(|ui| {
                    ui.label("pattern");
                    pattern_combo(ui, "gpat", &mut g.pattern);
                });
                sl(ui, &mut g.scale, 0.05..=10.0, "pattern scale");
            }
            Tab::Render => {
                let r = &mut sc.render;
                ui.heading("Viewport");
                sl(ui, &mut r.scale, 0.25..=1.0, "resolution scale");
                sl(ui, &mut r.fov, 20.0..=110.0, "field of view");
                sl(ui, &mut r.aperture, 0.0..=1.0, "aperture (DOF, path tracing)");
                sl(ui, &mut r.focus, 1.0..=80.0, "focus distance");
                ui.heading("Post");
                sl(ui, &mut r.exposure, 0.2..=4.0, "exposure");
                sl(ui, &mut r.saturation, 0.0..=2.0, "saturation");
                sl(ui, &mut r.vignette, 0.0..=1.0, "vignette");
                let mut b = r.bounces as f32;
                sl(ui, &mut b, 1.0..=16.0, "bounces (path tracing)");
                r.bounces = b.round() as u32;
                ui.separator();
                ui.heading("Render to PNG");
                ui.horizontal(|ui| {
                    ui.label("size");
                    ui.add(DragValue::new(&mut r.export_w).clamp_range(64..=7680));
                    ui.label("x");
                    ui.add(DragValue::new(&mut r.export_h).clamp_range(64..=4320));
                });
                let mut spp = r.export_spp as f32;
                sl(ui, &mut spp, 1.0..=4096.0, "samples");
                r.export_spp = spp.round().max(1.0) as u32;
                if ui.button("Render...").clicked() {
                    actions.push(Action::ExportPng);
                }
                ui.separator();
                ui.label("mouse: LMB orbit, RMB/MMB pan, wheel zoom, click = select");
                ui.label("keys: Del delete, F focus selected, Esc deselect");
            }
        });
    });

    st.viewport = ctx.available_rect();

    if let Some(p) = export_prog {
        egui::Window::new("Rendering to PNG").show(ctx, |ui| {
            ui.add(egui::ProgressBar::new(p.clamp(0.0, 1.0)).show_percentage());
        });
    }
}
