mod scene;
mod ui;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use scene::*;
use winit::{
    dpi::LogicalSize,
    event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{Window, WindowBuilder},
};

const MAX_LIVE_SAMPLES: u32 = 2048;
const TILE: u32 = 256;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    pos: [f32; 4], fwd: [f32; 4], right: [f32; 4], up: [f32; 4],
    sun: [f32; 4], sun2: [f32; 4], zenith: [f32; 4], horizon: [f32; 4],
    haze: [f32; 4], fogc: [f32; 4], cloud: [f32; 4], cloudc: [f32; 4],
    water: [f32; 4], waterc: [f32; 4], water2: [f32; 4],
    groundc: [f32; 4], groundc2: [f32; 4],
    ints: [u32; 4], ints2: [u32; 4], ints3: [u32; 4],
    vp: [f32; 4],
    post: [f32; 4],
}

fn build_params(
    sc: &Scene, res: (u32, u32), frame: u32, mode: u32, bounces: u32,
    nobj: u32, sel: u32, origin: (u32, u32), time: f32, vp: [f32; 4],
) -> Params {
    let (pos, fwd, right, up) = sc.cam_vectors();
    let s = &sc.sky;
    let w = &sc.water;
    let g = &sc.ground;
    let (se, ce) = s.sun_el.to_radians().sin_cos();
    let (sa, ca) = s.sun_az.to_radians().sin_cos();
    let tf = (sc.render.fov.to_radians() * 0.5).tan();
    Params {
        pos: [pos[0], pos[1], pos[2], 0.0],
        fwd: [fwd[0], fwd[1], fwd[2], tf],
        right: [right[0], right[1], right[2], sc.render.focus],
        up: [up[0], up[1], up[2], sc.render.aperture],
        sun: [ce * sa, se, ce * ca, s.sun_intensity],
        sun2: [s.sun_size, s.sun_glow, s.halo, s.stars],
        zenith: [s.zenith[0], s.zenith[1], s.zenith[2], 0.0],
        horizon: [s.horizon[0], s.horizon[1], s.horizon[2], 0.0],
        haze: [s.haze, s.fog, 0.0, time],
        fogc: [s.fog_color[0], s.fog_color[1], s.fog_color[2], 0.0],
        cloud: [s.cloud_cover, s.cloud_scale, s.cloud_soft, s.cloud_seed],
        cloudc: [s.cloud_color[0], s.cloud_color[1], s.cloud_color[2], if s.clouds { 1.0 } else { 0.0 }],
        water: [w.level, w.wave_height, w.wave_scale, w.foam],
        waterc: [w.color[0], w.color[1], w.color[2], w.clarity],
        water2: [w.ior, if w.enabled { 1.0 } else { 0.0 }, if g.enabled { 1.0 } else { 0.0 }, g.level],
        groundc: [g.color[0], g.color[1], g.color[2], g.scale],
        groundc2: [g.color2[0], g.color2[1], g.color2[2], g.pattern as f32],
        ints: [res.0, res.1, frame, mode],
        ints2: [bounces, nobj, sel, 0],
        ints3: [origin.0, origin.1, sc.light_count(), 0],
        vp,
        post: [sc.render.exposure, sc.render.saturation, sc.render.vignette, 0.0],
    }
}

struct Export {
    scene: Scene,
    nobj: u32,
    w: u32,
    h: u32,
    spp: u32,
    done: u32,
    tile: u32,
    tiles_x: u32,
    tiles_y: u32,
    abuf: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    cbind: wgpu::BindGroup,
    path: PathBuf,
}

struct App {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    cpipe: wgpu::ComputePipeline,
    rpipe: wgpu::RenderPipeline,
    clayout: wgpu::BindGroupLayout,
    rlayout: wgpu::BindGroupLayout,
    ubuf: wgpu::Buffer,
    abuf: wgpu::Buffer,
    obuf: wgpu::Buffer,
    lbuf: wgpu::Buffer,
    cbind: wgpu::BindGroup,
    rbind: wgpu::BindGroup,
    res: (u32, u32),
    vp_px: [f32; 4],

    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_rend: egui_wgpu::Renderer,

    scene: Scene,
    ui_state: ui::UiState,
    last_sig: String,
    samples: u32,
    drag: Option<MouseButton>,
    last_mouse: (f64, f64),
    moved: f64,
    start: Instant,
    export: Option<Export>,
    mods: ModifiersState,
    undo: Vec<String>,
    redo: Vec<String>,
    cur_snap: String,
    move_obj: bool,
    key_r: bool,
    key_s: bool,
    last_autosave: Instant,
    saved_snap: String,
}

fn make_accum(device: &wgpu::Device, w: u32, h: u32, copy_src: bool) -> wgpu::Buffer {
    let mut usage = wgpu::BufferUsages::STORAGE;
    if copy_src { usage |= wgpu::BufferUsages::COPY_SRC; }
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("accum"),
        size: (w as u64) * (h as u64) * 16,
        usage,
        mapped_at_creation: false,
    })
}

fn buf_entry(binding: u32, vis: wgpu::ShaderStages, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }
}

fn make_cbind(
    device: &wgpu::Device, cl: &wgpu::BindGroupLayout,
    ubuf: &wgpu::Buffer, abuf: &wgpu::Buffer, obuf: &wgpu::Buffer, lbuf: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: cl,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: abuf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: obuf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: lbuf.as_entire_binding() },
        ],
    })
}

fn make_rbind(
    device: &wgpu::Device, rl: &wgpu::BindGroupLayout, ubuf: &wgpu::Buffer, abuf: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: rl,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: abuf.as_entire_binding() },
        ],
    })
}

fn snap_of(sc: &Scene) -> String {
    serde_json::to_string(&(&sc.objects, &sc.sky, &sc.water, &sc.ground)).unwrap_or_default()
}

fn aces(x: f32) -> f32 {
    let v = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
    v.clamp(0.0, 1.0).powf(1.0 / 2.2)
}

impl App {
    async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let (w, h) = (size.width.max(1), size.height.max(1));

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("no gpu adapter");
        println!("gpu: {} ({:?})", adapter.get_info().name, adapter.get_info().backend);

        let al = adapter.limits();
        let mut limits = wgpu::Limits::default();
        limits.max_storage_buffer_binding_size = al.max_storage_buffer_binding_size;
        limits.max_buffer_size = al.max_buffer_size;
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::empty(),
                    required_limits: limits,
                },
                None,
            )
            .await
            .unwrap();

        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: w,
            height: h,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let clayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                buf_entry(0, wgpu::ShaderStages::COMPUTE, wgpu::BufferBindingType::Uniform),
                buf_entry(1, wgpu::ShaderStages::COMPUTE, wgpu::BufferBindingType::Storage { read_only: false }),
                buf_entry(3, wgpu::ShaderStages::COMPUTE, wgpu::BufferBindingType::Storage { read_only: true }),
                buf_entry(4, wgpu::ShaderStages::COMPUTE, wgpu::BufferBindingType::Storage { read_only: true }),
            ],
        });
        let rlayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                buf_entry(0, wgpu::ShaderStages::FRAGMENT, wgpu::BufferBindingType::Uniform),
                buf_entry(2, wgpu::ShaderStages::FRAGMENT, wgpu::BufferBindingType::Storage { read_only: true }),
            ],
        });
        let cpl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None, bind_group_layouts: &[&clayout], push_constant_ranges: &[],
        });
        let rpl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None, bind_group_layouts: &[&rlayout], push_constant_ranges: &[],
        });
        let cpipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("trace"), layout: Some(&cpl), module: &shader, entry_point: "cs",
        });
        let rpipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("blit"),
            layout: Some(&rpl),
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs", buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs",
                targets: &[Some(format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let obuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("objects"),
            size: (MAX_OBJS * std::mem::size_of::<GpuObj>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let res = (w.max(16), h.max(16));
        let abuf = make_accum(&device, res.0, res.1, false);
        let lbuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lights"),
            size: 8 * std::mem::size_of::<GpuLight>() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let cbind = make_cbind(&device, &clayout, &ubuf, &abuf, &obuf, &lbuf);
        let rbind = make_rbind(&device, &rlayout, &ubuf, &abuf);

        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(egui_ctx.clone(), egui::ViewportId::ROOT, &*window, None, None);
        let egui_rend = egui_wgpu::Renderer::new(&device, format, None, 1);

        let scene0 = Scene::default();
        let cur_snap = snap_of(&scene0);
        Self {
            window, surface, device, queue, config, cpipe, rpipe, clayout, rlayout,
            ubuf, abuf, obuf, lbuf, cbind, rbind, res, vp_px: [0.0, 0.0, w as f32, h as f32],
            egui_ctx, egui_state, egui_rend,
            scene: scene0,
            cur_snap,
            undo: Vec::new(),
            redo: Vec::new(),
            mods: ModifiersState::default(),
            move_obj: false,
            key_r: false,
            key_s: false,
            last_autosave: Instant::now(),
            saved_snap: String::new(),
            ui_state: ui::UiState::new(),
            last_sig: String::new(),
            samples: 0,
            drag: None,
            last_mouse: (0.0, 0.0),
            moved: 0.0,
            start: Instant::now(),
            export: None,
        }
    }

    // ---------- actions ----------
    fn do_action(&mut self, a: ui::Action) {
        match a {
            ui::Action::Undo => self.undo_step(),
            ui::Action::Redo => self.redo_step(),
            ui::Action::New => {
                self.scene = Scene::default();
                self.ui_state.selected = None;
                self.ui_state.status = "new scene".into();
            }
            ui::Action::Save => {
                if let Some(p) = rfd::FileDialog::new().add_filter("scene", &["json"]).set_file_name("scene.json").save_file() {
                    match serde_json::to_string_pretty(&self.scene) {
                        Ok(s) => {
                            self.ui_state.status = match std::fs::write(&p, s) {
                                Ok(_) => format!("saved {}", p.display()),
                                Err(e) => format!("save error: {e}"),
                            };
                        }
                        Err(e) => self.ui_state.status = format!("save error: {e}"),
                    }
                }
            }
            ui::Action::Open => {
                if let Some(p) = rfd::FileDialog::new().add_filter("scene", &["json"]).pick_file() {
                    match std::fs::read_to_string(&p).map_err(|e| e.to_string())
                        .and_then(|s| serde_json::from_str::<Scene>(&s).map_err(|e| e.to_string()))
                    {
                        Ok(sc) => {
                            self.scene = sc;
                            self.ui_state.selected = None;
                            self.ui_state.status = format!("opened {}", p.display());
                        }
                        Err(e) => self.ui_state.status = format!("open error: {e}"),
                    }
                }
            }
            ui::Action::ExportPng => {
                if self.export.is_none() {
                    if let Some(p) = rfd::FileDialog::new().add_filter("png", &["png"]).set_file_name("render.png").save_file() {
                        self.start_export(p);
                    }
                }
            }
        }
    }

    fn start_export(&mut self, path: PathBuf) {
        let sc = self.scene.clone();
        let (w, h) = (sc.render.export_w.max(16), sc.render.export_h.max(16));
        let abuf = make_accum(&self.device, w, h, true);
        let ubuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("exp_params"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let obuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("exp_objects"),
            size: (MAX_OBJS * std::mem::size_of::<GpuObj>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (objs, _) = sc.pack_objects(None);
        if !objs.is_empty() {
            self.queue.write_buffer(&obuf, 0, bytemuck::cast_slice(&objs));
        }
        let lbuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("exp_lights"),
            size: 8 * std::mem::size_of::<GpuLight>() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let lights = sc.pack_lights();
        if !lights.is_empty() {
            self.queue.write_buffer(&lbuf, 0, bytemuck::cast_slice(&lights));
        }
        let cbind = make_cbind(&self.device, &self.clayout, &ubuf, &abuf, &obuf, &lbuf);
        self.export = Some(Export {
            nobj: objs.len() as u32,
            spp: sc.render.export_spp.max(1),
            scene: sc,
            w, h, done: 0, tile: 0,
            tiles_x: (w + TILE - 1) / TILE,
            tiles_y: (h + TILE - 1) / TILE,
            abuf, ubuf, cbind, path,
        });
        // obuf is kept alive by the bind group
    }

    fn step_export(&mut self) {
        let Some(mut ex) = self.export.take() else { return };
        for _ in 0..4 {
            if ex.done >= ex.spp { break; }
            let ox = (ex.tile % ex.tiles_x) * TILE;
            let oy = (ex.tile / ex.tiles_x) * TILE;
            let p = build_params(
                &ex.scene, (ex.w, ex.h), ex.done + 1, 1, ex.scene.render.bounces,
                ex.nobj, u32::MAX, (ox, oy), 0.0, [0.0; 4],
            );
            self.queue.write_buffer(&ex.ubuf, 0, bytemuck::bytes_of(&p));
            let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            {
                let mut cp = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: None });
                cp.set_pipeline(&self.cpipe);
                cp.set_bind_group(0, &ex.cbind, &[]);
                cp.dispatch_workgroups(TILE / 8, TILE / 8, 1);
            }
            self.queue.submit(Some(enc.finish()));
            self.device.poll(wgpu::Maintain::Wait);
            ex.tile += 1;
            if ex.tile >= ex.tiles_x * ex.tiles_y {
                ex.tile = 0;
                ex.done += 1;
            }
        }
        if ex.done >= ex.spp {
            self.finish_export(ex);
        } else {
            self.export = Some(ex);
        }
    }

    fn finish_export(&mut self, ex: Export) {
        let size = (ex.w as u64) * (ex.h as u64) * 16;
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("staging"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        enc.copy_buffer_to_buffer(&ex.abuf, 0, &staging, 0, size);
        self.queue.submit(Some(enc.finish()));
        let slice = staging.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::Maintain::Wait);
        let data = slice.get_mapped_range();
        let f: &[f32] = bytemuck::cast_slice(&data);
        let mut rgba = Vec::with_capacity((ex.w * ex.h * 4) as usize);
        let rs = &ex.scene.render;
        for (idx, px) in f.chunks_exact(4).enumerate() {
            let wgt = px[3].max(1.0);
            let x = (idx as u32 % ex.w) as f32;
            let y = (idx as u32 / ex.w) as f32;
            let nx = (x + 0.5) / ex.w as f32 * 2.0 - 1.0;
            let ny = (y + 0.5) / ex.h as f32 * 2.0 - 1.0;
            let vf = 1.0 - rs.vignette * 0.5 * (nx * nx + ny * ny);
            let c = [px[0] / wgt * rs.exposure, px[1] / wgt * rs.exposure, px[2] / wgt * rs.exposure];
            let lum = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
            for k in 0..3 {
                let v = (lum + (c[k] - lum) * rs.saturation).max(0.0) * vf;
                rgba.push((aces(v) * 255.0 + 0.5) as u8);
            }
            rgba.push(255);
        }
        drop(data);
        staging.unmap();
        self.ui_state.status = match image::save_buffer(&ex.path, &rgba, ex.w, ex.h, image::ColorType::Rgba8) {
            Ok(_) => format!("render saved: {}", ex.path.display()),
            Err(e) => format!("png error: {e}"),
        };
    }

    // ---------- input ----------
    fn pick(&mut self) {
        let vp = self.vp_px;
        let (mx, my) = (self.last_mouse.0 as f32, self.last_mouse.1 as f32);
        if mx < vp[0] || my < vp[1] || mx > vp[0] + vp[2] || my > vp[1] + vp[3] { return; }
        let u = (mx - vp[0]) / vp[2] * 2.0 - 1.0;
        let v = 1.0 - (my - vp[1]) / vp[3] * 2.0;
        let aspect = vp[2] / vp[3];
        let tf = (self.scene.render.fov.to_radians() * 0.5).tan();
        let (pos, f, r, up) = self.scene.cam_vectors();
        let d = norm([
            f[0] + r[0] * u * aspect * tf + up[0] * v * tf,
            f[1] + r[1] * u * aspect * tf + up[1] * v * tf,
            f[2] + r[2] * u * aspect * tf + up[2] * v * tf,
        ]);
        let mut best: Option<(f32, usize)> = None;
        for (i, o) in self.scene.objects.iter().enumerate() {
            if !o.visible { continue; }
            let oc = [pos[0] - o.pos[0], pos[1] - o.pos[1], pos[2] - o.pos[2]];
            let b = oc[0] * d[0] + oc[1] * d[1] + oc[2] * d[2];
            let c = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - o.radius() * o.radius();
            let disc = b * b - c;
            if disc < 0.0 { continue; }
            let t = -b - disc.sqrt();
            if t > 0.0 && best.map_or(true, |(bt, _)| t < bt) { best = Some((t, i)); }
        }
        self.ui_state.selected = best.map(|(_, i)| i);
    }

    fn input(&mut self, ev: &WindowEvent, consumed: bool) -> bool {
        match ev {
            WindowEvent::CloseRequested => return true,
            WindowEvent::Resized(s) => {
                if s.width > 0 && s.height > 0 {
                    self.config.width = s.width;
                    self.config.height = s.height;
                    self.surface.configure(&self.device, &self.config);
                }
            }
            WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            WindowEvent::KeyboardInput { event: ke, .. } => {
                if let PhysicalKey::Code(code) = ke.physical_key {
                    let down = ke.state == ElementState::Pressed;
                    match code {
                        KeyCode::KeyR => self.key_r = down,
                        KeyCode::KeyS => self.key_s = down,
                        _ => {}
                    }
                }
                if !consumed && !self.egui_ctx.wants_keyboard_input() && ke.state == ElementState::Pressed {
                    if let PhysicalKey::Code(code) = ke.physical_key {
                        let ctrl = self.mods.control_key();
                        let shift = self.mods.shift_key();
                        match code {
                            KeyCode::KeyZ if ctrl => {
                                if shift { self.redo_step(); } else { self.undo_step(); }
                            }
                            KeyCode::KeyY if ctrl => self.redo_step(),
                            KeyCode::KeyD if ctrl => self.duplicate_selected(),
                            KeyCode::Delete => {
                                if let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) {
                                    self.scene.objects.remove(i);
                                    self.ui_state.selected = None;
                                }
                            }
                            KeyCode::KeyF => {
                                if let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) {
                                    self.scene.cam.target = self.scene.objects[i].pos;
                                }
                            }
                            KeyCode::Escape => self.ui_state.selected = None,
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if *state == ElementState::Pressed {
                    if !consumed {
                        self.drag = Some(*button);
                        self.moved = 0.0;
                        self.move_obj = *button == MouseButton::Left
                            && (self.hit_selected() || ((self.key_r || self.key_s) && self.ui_state.selected.is_some()));
                    }
                } else if let Some(b) = self.drag.take() {
                    if b == MouseButton::Left && self.moved < 4.0 && !self.move_obj {
                        self.pick();
                    }
                    self.move_obj = false;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(b) = self.drag {
                    let dx = (position.x - self.last_mouse.0) as f32;
                    let dy = (position.y - self.last_mouse.1) as f32;
                    self.moved += (dx.abs() + dy.abs()) as f64;
                    if b == MouseButton::Left && self.move_obj {
                        self.transform_selected(
                            (self.last_mouse.0 as f32, self.last_mouse.1 as f32),
                            (position.x as f32, position.y as f32),
                        );
                        self.last_mouse = (position.x, position.y);
                        return false;
                    }
                    let cam = &mut self.scene.cam;
                    match b {
                        MouseButton::Left => {
                            cam.yaw -= dx * 0.005;
                            cam.pitch = (cam.pitch + dy * 0.005).clamp(-0.3, 1.5);
                        }
                        MouseButton::Right | MouseButton::Middle => {
                            let (_, _, r, u) = self.scene.cam_vectors();
                            let k = self.scene.cam.dist * 0.0015;
                            for i in 0..3 {
                                self.scene.cam.target[i] += (-r[i] * dx + u[i] * dy) * k;
                            }
                        }
                        _ => {}
                    }
                }
                self.last_mouse = (position.x, position.y);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if !consumed {
                    let y = match delta {
                        MouseScrollDelta::LineDelta(_, y) => *y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                    };
                    self.scene.cam.dist = (self.scene.cam.dist * 0.9f32.powf(y)).clamp(1.0, 120.0);
                }
            }
            _ => {}
        }
        false
    }

    // ---------- undo / move ----------
    fn restore(&mut self, s: &str) {
        if let Ok((o, sk, w, g)) = serde_json::from_str::<(Vec<Object>, Sky, Water, Ground)>(s) {
            self.scene.objects = o;
            self.scene.sky = sk;
            self.scene.water = w;
            self.scene.ground = g;
            self.cur_snap = s.to_string();
            if self.ui_state.selected.map_or(false, |i| i >= self.scene.objects.len()) {
                self.ui_state.selected = None;
            }
        }
    }
    fn undo_step(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.redo.push(self.cur_snap.clone());
            self.restore(&prev);
        }
    }
    fn redo_step(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(self.cur_snap.clone());
            self.restore(&next);
        }
    }
    fn track_undo(&mut self, pointer_down: bool) {
        if pointer_down { return; }
        let s = snap_of(&self.scene);
        if s != self.cur_snap {
            let old = std::mem::replace(&mut self.cur_snap, s);
            self.undo.push(old);
            self.redo.clear();
            if self.undo.len() > 200 { self.undo.remove(0); }
        }
    }
    fn duplicate_selected(&mut self) {
        if let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) {
            let mut o = self.scene.objects[i].clone();
            o.name = format!("{} copy", o.name);
            o.pos[0] += 1.0;
            self.scene.objects.push(o);
            self.ui_state.selected = Some(self.scene.objects.len() - 1);
        }
    }
    fn view_ray(&self, mx: f32, my: f32) -> ([f32; 3], [f32; 3]) {
        let vp = self.vp_px;
        let u = (mx - vp[0]) / vp[2] * 2.0 - 1.0;
        let v = 1.0 - (my - vp[1]) / vp[3] * 2.0;
        let aspect = vp[2] / vp[3];
        let tf = (self.scene.render.fov.to_radians() * 0.5).tan();
        let (pos, f, r, up) = self.scene.cam_vectors();
        let d = norm([
            f[0] + r[0] * u * aspect * tf + up[0] * v * tf,
            f[1] + r[1] * u * aspect * tf + up[1] * v * tf,
            f[2] + r[2] * u * aspect * tf + up[2] * v * tf,
        ]);
        (pos, d)
    }
    fn hit_selected(&self) -> bool {
        let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) else { return false };
        let o = &self.scene.objects[i];
        let (pos, d) = self.view_ray(self.last_mouse.0 as f32, self.last_mouse.1 as f32);
        let oc = [pos[0] - o.pos[0], pos[1] - o.pos[1], pos[2] - o.pos[2]];
        let b = oc[0] * d[0] + oc[1] * d[1] + oc[2] * d[2];
        let c = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - o.radius() * o.radius();
        let disc = b * b - c;
        disc >= 0.0 && (-b + disc.sqrt()) > 0.0
    }
    fn transform_selected(&mut self, from: (f32, f32), to: (f32, f32)) {
        let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) else { return };
        let typing = self.egui_ctx.wants_keyboard_input();
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        if self.key_r && !typing {
            let o = &mut self.scene.objects[i];
            o.rot[1] += dx * 0.5;
            o.rot[0] += dy * 0.5;
        } else if self.key_s && !typing {
            let k = (1.0 - dy * 0.005).max(0.1);
            let o = &mut self.scene.objects[i];
            for v in o.size.iter_mut() {
                *v *= k;
            }
        } else {
            self.move_selected(from, to);
        }
    }
    fn move_selected(&mut self, from: (f32, f32), to: (f32, f32)) {
        let Some(i) = self.ui_state.selected.filter(|&i| i < self.scene.objects.len()) else { return };
        let c = self.scene.objects[i].pos;
        let n = if self.mods.shift_key() {
            [0.0, 1.0, 0.0]
        } else {
            let (_, f, _, _) = self.scene.cam_vectors();
            f
        };
        let (o1, d1) = self.view_ray(from.0, from.1);
        let (o2, d2) = self.view_ray(to.0, to.1);
        let hit = |o: [f32; 3], d: [f32; 3]| -> Option<[f32; 3]> {
            let den = n[0] * d[0] + n[1] * d[1] + n[2] * d[2];
            if den.abs() < 1e-4 { return None; }
            let t = (n[0] * (c[0] - o[0]) + n[1] * (c[1] - o[1]) + n[2] * (c[2] - o[2])) / den;
            if t < 0.0 || t > 1000.0 { return None; }
            Some([o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t])
        };
        if let (Some(a), Some(b)) = (hit(o1, d1), hit(o2, d2)) {
            for k in 0..3 {
                self.scene.objects[i].pos[k] += b[k] - a[k];
            }
        }
    }

    // ---------- frame ----------
    fn redraw(&mut self) {
        // ui
        let raw = self.egui_state.take_egui_input(&self.window);
        let ctx = self.egui_ctx.clone();
        let mut actions: Vec<ui::Action> = Vec::new();
        let prog = self.export.as_ref().map(|e| {
            (e.done as f32 + e.tile as f32 / (e.tiles_x * e.tiles_y) as f32) / e.spp as f32
        });
        let out = ctx.run(raw, |c| {
            ui::draw(c, &mut self.scene, &mut self.ui_state, &mut actions, prog);
        });
        self.egui_state.handle_platform_output(&self.window, out.platform_output);
        let ppp = out.pixels_per_point;
        for a in actions { self.do_action(a); }
        let pointer_down = ctx.input(|i| i.pointer.any_down());
        self.track_undo(pointer_down);
        if self.last_autosave.elapsed().as_secs() >= 30 {
            self.last_autosave = Instant::now();
            if self.cur_snap != self.saved_snap {
                if let Ok(s) = serde_json::to_string(&self.scene) {
                    let _ = std::fs::write("rustbryce_autosave.json", s);
                    self.saved_snap = self.cur_snap.clone();
                }
            }
        }
        self.step_export();

        // viewport rect in pixels
        let (fw, fh) = (self.config.width as f32, self.config.height as f32);
        let r = self.ui_state.viewport;
        let vx = (r.min.x * ppp).clamp(0.0, fw - 16.0).round();
        let vy = (r.min.y * ppp).clamp(0.0, fh - 16.0).round();
        let vw = (r.width() * ppp).clamp(16.0, fw - vx).round();
        let vh = (r.height() * ppp).clamp(16.0, fh - vy).round();
        self.vp_px = [vx, vy, vw, vh];

        let sc_scale = self.scene.render.scale.clamp(0.25, 1.0);
        let res = (((vw * sc_scale) as u32).max(16), ((vh * sc_scale) as u32).max(16));
        if res != self.res {
            self.res = res;
            self.abuf = make_accum(&self.device, res.0, res.1, false);
            self.cbind = make_cbind(&self.device, &self.clayout, &self.ubuf, &self.abuf, &self.obuf, &self.lbuf);
            self.rbind = make_rbind(&self.device, &self.rlayout, &self.ubuf, &self.abuf);
            self.samples = 0;
        }

        let sig = format!(
            "{}|{:?}|{:?}",
            serde_json::to_string(&self.scene).unwrap_or_default(),
            self.ui_state.selected,
            res
        );
        if sig != self.last_sig {
            self.last_sig = sig;
            self.samples = 0;
        }

        let mode = self.scene.render.mode;
        let mut run = false;
        if mode == 0 {
            self.samples = 1;
            run = true;
        } else if self.samples < MAX_LIVE_SAMPLES {
            self.samples += 1;
            run = true;
        }

        let (objs, selp) = self.scene.pack_objects(self.ui_state.selected);
        if !objs.is_empty() {
            self.queue.write_buffer(&self.obuf, 0, bytemuck::cast_slice(&objs));
        }
        let lights = self.scene.pack_lights();
        if !lights.is_empty() {
            self.queue.write_buffer(&self.lbuf, 0, bytemuck::cast_slice(&lights));
        }
        let time = if mode == 0 { self.start.elapsed().as_secs_f32() } else { 0.0 };
        let bounces = if mode == 0 { 4 } else { self.scene.render.bounces };
        let params = build_params(
            &self.scene, res, self.samples, mode, bounces, objs.len() as u32,
            if mode == 0 { selp } else { u32::MAX }, (0, 0), time, self.vp_px,
        );
        self.queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&params));

        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        if run {
            let mut cp = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: None });
            cp.set_pipeline(&self.cpipe);
            cp.set_bind_group(0, &self.cbind, &[]);
            cp.dispatch_workgroups((res.0 + 7) / 8, (res.1 + 7) / 8, 1);
        }
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.08, g: 0.08, b: 0.09, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rp.set_viewport(self.vp_px[0], self.vp_px[1], self.vp_px[2], self.vp_px[3], 0.0, 1.0);
            rp.set_pipeline(&self.rpipe);
            rp.set_bind_group(0, &self.rbind, &[]);
            rp.draw(0..3, 0..1);
        }

        // egui on top
        let jobs = ctx.tessellate(out.shapes, ppp);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: ppp,
        };
        for (id, delta) in &out.textures_delta.set {
            self.egui_rend.update_texture(&self.device, &self.queue, *id, delta);
        }
        let extra = self.egui_rend.update_buffers(&self.device, &self.queue, &mut enc, &jobs, &screen);
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.egui_rend.render(&mut rp, &jobs, &screen);
        }
        self.queue.submit(extra.into_iter().chain(Some(enc.finish())));
        frame.present();
        for id in &out.textures_delta.free {
            self.egui_rend.free_texture(id);
        }

        let title = if mode == 0 {
            "Rustyce".to_string()
        } else {
            format!("rustyce | path tracing {}/{} spp", self.samples, MAX_LIVE_SAMPLES)
        };
        self.window.set_title(&title);
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let window = Arc::new(
        WindowBuilder::new()
            .with_title("rustbryce")
            .with_inner_size(LogicalSize::new(1500, 900))
            .build(&event_loop)
            .unwrap(),
    );
    let mut app = pollster::block_on(App::new(window));

    event_loop
        .run(move |event, elwt| match event {
            Event::WindowEvent { event, window_id } if window_id == app.window.id() => {
                if let WindowEvent::RedrawRequested = event {
                    app.redraw();
                } else {
                    let resp = app.egui_state.on_window_event(&app.window, &event);
                    if app.input(&event, resp.consumed) {
                        elwt.exit();
                    }
                }
            }
            Event::AboutToWait => app.window.request_redraw(),
            _ => {}
        })
        .unwrap();
}
