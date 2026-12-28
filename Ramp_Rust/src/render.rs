//! Il disegno: ombre del sole, modelli con luce a fasce morbide e foschia, pannello 2D.
use crate::hud::Hud;
use crate::image::Image;
use crate::math::*;
use crate::meshkit::{Mesh, MeshKit, Vertex};
use crate::model::{Mat, Model, Shapes, TEXT_PX};
use crate::web::TV;
use fontdue::Font;
use miniquad::*;
use std::collections::HashMap;

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
const HEAD: &str = "#version 300 es\nprecision highp float;\nprecision highp sampler2D;\n";
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
const HEAD: &str = "#version 140\n";
const WEB: bool = cfg!(target_arch = "wasm32");
const MAP: u32 = if WEB || TV { 1024 } else { 2048 };

const VERT: &str = "
in vec3 a_pos; in vec3 a_n; in vec2 a_uv; in vec4 a_col;
uniform mat4 u_vp; uniform mat4 u_sun; uniform mat4 u_model; uniform vec4 u_nx; uniform vec4 u_ny; uniform vec4 u_nz; uniform vec4 u_light;
out vec3 v_ws; out vec3 v_n; out vec2 v_uv; out vec4 v_col; out vec3 v_sh;
void main() {
	vec4 w = u_model * vec4(a_pos, 1.0);
	v_ws = w.xyz;
	v_n = normalize(u_nx.xyz * a_n.x + u_ny.xyz * a_n.y + u_nz.xyz * a_n.z);
	v_uv = a_uv;
	v_col = a_col / 255.0;
	// il punto si stacca un poco dalla superficie: niente righe d'ombra sulle facce illuminate
	vec4 s = u_sun * vec4(w.xyz + v_n * u_light.w, 1.0);
	v_sh = s.xyz * 0.5 + 0.5;
	gl_Position = u_vp * w;
}";
const FRAG: &str = "
in vec3 v_ws; in vec3 v_n; in vec2 v_uv; in vec4 v_col; in vec3 v_sh;
uniform sampler2D t_base; uniform sampler2D t_shadow;
uniform vec4 u_eye; uniform vec4 u_light; uniform vec4 u_tint; uniform vec4 u_params; uniform vec4 u_haze; uniform vec4 u_air;
out vec4 o_col;
#ifdef FAR
float shadow() { return 1.0; }
#else
float shadow() {
	if (v_sh.x <= 0.0 || v_sh.x >= 1.0 || v_sh.y <= 0.0 || v_sh.y >= 1.0 || v_sh.z >= 1.0) return 1.0;
	float size = float(textureSize(t_shadow, 0).x);
	vec2 p = v_sh.xy * size - 0.5;
	vec2 b = floor(p), f = p - b;
	float z = v_sh.z - 0.0006, sum = 0.0;
#ifdef LIGHT
	ivec2 q = ivec2(b);
	vec4 s = step(vec4(z), vec4(texelFetch(t_shadow, q, 0).r, texelFetch(t_shadow, q + ivec2(1, 0), 0).r, texelFetch(t_shadow, q + ivec2(0, 1), 0).r, texelFetch(t_shadow, q + ivec2(1, 1), 0).r));
	return mix(mix(s.x, s.y, f.x), mix(s.z, s.w, f.x), f.y);
#else
	for (int y = -1; y <= 2; y++) {
		float wy = y == -1 ? 1.0 - f.y : y == 2 ? f.y : 1.0;
		for (int x = -1; x <= 2; x++) {
			float wx = x == -1 ? 1.0 - f.x : x == 2 ? f.x : 1.0;
			sum += wx * wy * step(z, texelFetch(t_shadow, ivec2(b) + ivec2(x, y), 0).r);
		}
	}
	return sum / 9.0;
#endif
}
#endif
void main() {
#ifdef HOLES
	float alpha = u_tint.a;
	if (alpha < 0.996) { // trasparenza a retino: non serve ordinare
		ivec2 q = ivec2(gl_FragCoord.xy) & 3;
		int e = q.x ^ q.y;
		int b = ((e & 1) << 3) | ((q.y & 1) << 2) | (((e >> 1) & 1) << 1) | ((q.y >> 1) & 1);
		if (alpha < (float(b) + 0.5) / 16.0) discard;
	}
#endif
	vec4 tex = texture(t_base, v_uv);
#ifdef HOLES
	if (u_params.z > 0.5 && tex.a < 0.5) discard;
#endif
	vec3 albedo = v_col.rgb * tex.rgb * u_tint.rgb;
	vec3 n = normalize(v_n);
	vec3 v = normalize(u_eye.xyz - v_ws);
	float glow = u_params.x;
	vec3 col = albedo;
	if (glow < 0.999) {
		vec3 l = u_light.xyz;
		// le ombre cadono solo sulla zona di gioco, non sulle colline
		float far = clamp((v_ws.z - 12.0) / 8.0, 0.0, 1.0);
		float shade = far < 1.0 ? mix(shadow(), 1.0, far) : 1.0;
		float lit = smoothstep(0.38, 0.66, dot(n, l) * 0.5 + 0.5) * mix(0.1, 1.0, shade);
		vec3 ambient = mix(vec3(0.50, 0.44, 0.50), vec3(0.50, 0.55, 0.66), n.y * 0.5 + 0.5);
		col = albedo * (ambient + lit * vec3(1.0, 0.953, 0.863) * 0.5);
		col += (1.0 - v_col.a) * pow(clamp(dot(n, normalize(l + v)), 0.0, 1.0), 60.0) * shade;
		col += albedo * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 3.0) * 0.35;
		col = mix(col, albedo, glow);
	}
	float haze = clamp((v_ws.z - 25.0) / 330.0, 0.0, 1.0) * u_params.y;
	// di notte o sott'acqua la luce è un'altra; quello che brilla di suo resta com'è
	col *= mix(u_air.rgb, vec3(1.0), glow);
	o_col = vec4(mix(col, u_haze.rgb, haze), 1.0);
}";
const SHADOW_VERT: &str = "
in vec3 a_pos; in vec3 a_n; in vec2 a_uv; in vec4 a_col;
uniform mat4 u_sun; uniform mat4 u_model;
void main() {
	gl_Position = u_sun * u_model * vec4(a_pos + (a_n + vec3(a_uv, 0.0) + a_col.xyz) * 0.0, 1.0);
	gl_Position.z = max(gl_Position.z, -1.0);
}";
const SHADOW_FRAG: &str = "out vec4 o_col;\nvoid main() { o_col = vec4(1.0); }";
const HUD_VERT: &str = "
in vec2 a_pos; in vec2 a_uv; in vec4 a_col;
uniform vec4 u_size;
out vec2 v_uv; out vec4 v_col;
void main() { v_uv = a_uv; v_col = a_col; gl_Position = vec4(a_pos.x * u_size.x - 1.0, 1.0 - a_pos.y * u_size.y, 0.0, 1.0); }";
const HUD_FRAG: &str = "
in vec2 v_uv; in vec4 v_col;
uniform sampler2D t_base;
out vec4 o_col;
void main() { o_col = texture(t_base, v_uv) * v_col; }";

#[repr(C)]
#[derive(Clone, Copy)]
struct Toon { vp: [f32; 16], sun: [f32; 16], model: [f32; 16], nx: [f32; 4], ny: [f32; 4], nz: [f32; 4], light: [f32; 4], eye: [f32; 4], tint: [f32; 4], params: [f32; 4], haze: [f32; 4], air: [f32; 4] }
#[repr(C)]
struct Cast { sun: [f32; 16], model: [f32; 16] }

/// Vertice del pannello: pixel dall'alto a sinistra, colore già moltiplicato per l'opacità.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flat { pub pos: [f32; 2], pub uv: [f32; 2], pub col: [f32; 4] }

struct Gpu { vb: BufferId, ib: BufferId, n: i32 }

pub struct Renderer {
	pub ctx: Box<dyn RenderingBackend>,
	/// Prima quello che può avere buchi (scritte, dissolvenze), poi i pieni, poi il panorama. Sul televisore sono tre
	/// programmi diversi: basta un `discard` scritto, anche mai eseguito, e la scheda disegna pure ciò che resta nascosto.
	toon: [[Pipeline; 2]; 3],
	cast: [Pipeline; 2],
	flat: Pipeline,
	meshes: Vec<Gpu>,
	textures: HashMap<String, TextureId>,
	white: TextureId,
	map: TextureId,
	map_pass: RenderPass,
	flat_vb: BufferId,
	flat_ib: BufferId,
	pub font: Font,
	pub atlas: Atlas,
	scenery: Vec<(usize, [f32; 2], bool)>, // forma, luce propria e foschia, segue la telecamera
	haze: [f32; 4],
	air: [f32; 4],
	pub draws: usize,
	pub faces: usize,
}

/// Inquadratura: matrice, occhio, matrice del sole.
struct Shot { vp: M4, eye: V3, sun: M4, shadows: bool }

const HAZE: [f32; 4] = [0.80, 0.90, 0.99, 1.0];
pub const FOV: f32 = 34.0;
const TILT: f32 = 6.0;
pub fn sun() -> V3 { -(Q::euler(46.0, 28.0, 0.0) * V3::FORWARD) }

/// Matrice di vista e proiezione (assi come in Unity: x destra, y alto, z lontano).
fn camera(eye: V3, rot: Q, proj: M4) -> M4 {
	let r = rot.conj();
	proj * M4::trs(-(r * eye), r, V3::ONE)
}
fn perspective(tan: f32, aspect: f32, near: f32, far: f32) -> M4 {
	let mut m = [0.0; 16];
	m[0] = 1.0 / (tan * aspect);
	m[5] = 1.0 / tan;
	m[10] = (far + near) / (far - near);
	m[11] = 1.0;
	m[14] = -2.0 * far * near / (far - near);
	M4(m)
}
fn ortho(w: f32, h: f32, near: f32, far: f32) -> M4 {
	let mut m = M4::ID;
	m.0[0] = 1.0 / w;
	m.0[5] = 1.0 / h;
	m.0[10] = 2.0 / (far - near);
	m.0[14] = -(far + near) / (far - near);
	m
}

fn linear(w: u32, h: u32) -> TextureParams { TextureParams { width: w, height: h, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default() } }

impl Renderer {
	pub fn new(images: &mut Shapes, font: Font) -> Renderer {
		let mut ctx = window::new_rendering_backend();
		let mut shader = |v: &str, f: &str, images: &[&str], uniforms: &[(&str, UniformType)]| {
			let (v, f) = (format!("{HEAD}{v}"), format!("{HEAD}{f}"));
			let meta = ShaderMeta { images: images.iter().map(|s| s.to_string()).collect(), uniforms: UniformBlockLayout { uniforms: uniforms.iter().map(|u| UniformDesc::new(u.0, u.1)).collect() } };
			ctx.new_shader(ShaderSource::Glsl { vertex: &v, fragment: &f }, meta).expect("shader")
		};
		use UniformType::{Float4, Mat4};
		let mut toon = |kind: &str| shader(VERT, &format!("{kind}{FRAG}"), &["t_base", "t_shadow"], &[("u_vp", Mat4), ("u_sun", Mat4), ("u_model", Mat4), ("u_nx", Float4), ("u_ny", Float4), ("u_nz", Float4), ("u_light", Float4), ("u_eye", Float4), ("u_tint", Float4), ("u_params", Float4), ("u_haze", Float4), ("u_air", Float4)]);
		let toon = if TV { ["#define HOLES\n#define LIGHT\n", "#define LIGHT\n", "#define FAR\n"].map(toon) } else { [toon("#define HOLES\n"); 3] };
		let cast = shader(SHADOW_VERT, SHADOW_FRAG, &[], &[("u_sun", Mat4), ("u_model", Mat4)]);
		let flat = shader(HUD_VERT, HUD_FRAG, &["t_base"], &[("u_size", Float4)]);
		let v3d = [VertexAttribute::new("a_pos", VertexFormat::Float3), VertexAttribute::new("a_n", VertexFormat::Float3), VertexAttribute::new("a_uv", VertexFormat::Float2), VertexAttribute::new("a_col", VertexFormat::Byte4)];
		let v2d = [VertexAttribute::new("a_pos", VertexFormat::Float2), VertexAttribute::new("a_uv", VertexFormat::Float2), VertexAttribute::new("a_col", VertexFormat::Float4)];
		// un modello specchiato ha le facce al contrario: serve una coppia di pipeline
		let mut pair = |s, bias| [FrontFaceOrder::Clockwise, FrontFaceOrder::CounterClockwise].map(|front_face_order| ctx.new_pipeline(&[BufferLayout::default()], &v3d, s, PipelineParams { cull_face: if bias { CullFace::Nothing } else { CullFace::Back }, front_face_order, depth_test: Comparison::LessOrEqual, depth_write: true, depth_write_offset: bias.then_some((1.5, 2.0)), ..Default::default() }));
		let toon = if TV { toon.map(|s| pair(s, false)) } else { [pair(toon[0], false); 3] };
		let cast = pair(cast, true);
		let over = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
		let flat = ctx.new_pipeline(&[BufferLayout::default()], &v2d, flat, PipelineParams { color_blend: Some(over), ..Default::default() });
		let map = ctx.new_render_texture(TextureParams { width: MAP, height: MAP, format: TextureFormat::Depth, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..Default::default() });
		// alcune schede vecchie vogliono comunque un colore accanto alla profondità
		let map_pass = if WEB { ctx.new_render_pass_mrt(&[], None, Some(map)) } else {
			let c = ctx.new_render_texture(TextureParams { width: MAP, height: MAP, ..Default::default() });
			ctx.new_render_pass(c, Some(map))
		};
		let white = ctx.new_texture_from_rgba8(1, 1, &[255; 4]);
		let flat_vb = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Flat>(MAX_FLAT * 4));
		let quads: Vec<u16> = (0..MAX_FLAT as u16).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k)).collect();
		let flat_ib = ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&quads));
		let mut textures = HashMap::new();
		for (name, i) in &images.images {
			let t = ctx.new_texture_from_data_and_format(&i.px, linear(i.w as u32, i.h as u32));
			ctx.texture_generate_mipmaps(t);
			textures.insert(name.to_string(), t);
		}
		let atlas = Atlas::new(&mut *ctx);
		let scenery = vec![];
		Renderer { ctx, toon, cast, flat, meshes: vec![], textures, white, map, map_pass, flat_vb, flat_ib, font, atlas, scenery, haze: HAZE, air: [1.0; 4], draws: 0, faces: 0 }
	}
	/// Il panorama, la foschia e la luce di un quadro.
	pub fn panorama(&mut self, n: usize, sh: &mut Shapes) {
		let (parts, haze, air) = if n == 0 { ([("cielo", crate::scenery::sky as fn(&mut MeshKit), [1.0, 0.0], true), ("colline", crate::scenery::hills, [0.0, 1.0], false), ("nuvole", crate::scenery::clouds, [0.55, 0.5], false)], HAZE, [1.0; 4]) } else { crate::dreams::backdrop(n) };
		self.scenery = parts.iter().map(|&(name, f, light, follow)| (sh.get(name, f), light, follow)).collect();
		(self.haze, self.air) = (haze, air);
	}

	pub fn texture(&self, name: &str) -> TextureId { self.textures.get(name).copied().unwrap_or(self.white) }
	/// Immagine del pannello: nitida se piccola (il codice QR), con il colore moltiplicato per l'opacità.
	pub fn put_image(&mut self, name: &str, i: &Image) {
		let px: Vec<u8> = i.px.chunks(4).flat_map(|c| { let m = |k: usize| (c[k] as u16 * c[3] as u16 / 255) as u8; [m(0), m(1), m(2), c[3]] }).collect();
		let small = i.w < 64;
		let p = if small { TextureParams { width: i.w as u32, height: i.h as u32, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..Default::default() } } else { linear(i.w as u32, i.h as u32) };
		let t = self.ctx.new_texture_from_data_and_format(&px, p);
		if !small { self.ctx.texture_generate_mipmaps(t); }
		if let Some(old) = self.textures.insert(name.to_string(), t) { self.ctx.delete_texture(old); }
	}
	pub fn white(&self) -> TextureId { self.white }

	/// Manda alla scheda grafica le forme nuove.
	fn upload(&mut self, sh: &Shapes) {
		for m in &sh.list[self.meshes.len()..] {
			let vb = self.ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(if m.verts.is_empty() { &EMPTY } else { &m.verts }));
			let ib = self.ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(if m.idx.is_empty() { &[0u32; 3] } else { &m.idx[..] }));
			self.meshes.push(Gpu { vb, ib, n: m.idx.len() as i32 });
		}
	}
	/// La scritta nel fumetto, disegnata una volta sola.
	fn words(&mut self, s: &'static str) -> TextureId {
		let key = format!("scritta:{s}");
		if let Some(&t) = self.textures.get(&key) { return t; }
		let (w, h, px) = (TEXT_PX.0, TEXT_PX.1, 171.0);
		let mut im = vec![0u8; w * h * 4];
		for c in im.chunks_mut(4) { c.copy_from_slice(&[0xC0, 0x18, 0x18, 0]); }
		let width: f32 = s.chars().map(|c| self.font.metrics(c, px).advance_width).sum();
		let mut x = (w as f32 - width) / 2.0;
		for c in s.chars() {
			let (m, cover) = self.font.rasterize(c, px);
			for (i, &a) in cover.iter().enumerate() {
				let (gx, gy) = ((i % m.width) as i32 + m.xmin + x as i32, m.ymin + (m.height - 1 - i / m.width) as i32 + 38);
				if gx >= 0 && gy >= 0 && (gx as usize) < w && (gy as usize) < h { let q = &mut im[(gy as usize * w + gx as usize) * 4 + 3]; *q = a.max(*q); }
			}
			x += m.advance_width;
		}
		let t = self.ctx.new_texture_from_data_and_format(&im, linear(w as u32, h as u32));
		self.ctx.texture_generate_mipmaps(t);
		self.textures.insert(key, t);
		t
	}

	fn models<'a>(&mut self, shot: &Shot, models: impl Iterator<Item = &'a Model>, sh: &Shapes) {
		let planes = planes(&shot.vp);
		let l = sun();
		let light = [l.x, l.y, l.z, if shot.shadows { 0.06 } else { 0.0 }];
		let mut side = (usize::MAX, 0);
		// chi sta in primo piano si disegna nello stesso punto ma con la profondità schiacciata verso chi guarda
		let mut near = shot.vp;
		for c in 0..4 { near.0[c * 4 + 2] = near.0[c * 4 + 2] * 0.1 - near.0[c * 4 + 3] * 0.9; }
		for m in models.filter(|m| m.on) {
			for n in m.nodes.iter().filter(|n| n.seen) {
				let Some(id) = n.mesh else { continue };
				if m.alpha < 0.03 || !visible(&planes, &n.world, &sh.list[id]) { continue; }
				let (tex, glow, cut) = match &n.mat { Mat::Toon => (self.white, 0.0, 0.0), Mat::Glow => (self.white, 1.0, 0.0), Mat::Tex(t, g) => (self.texture(t), *g, 0.0), Mat::Text(s) => (self.words(s), 1.0, 1.0) };
				let flip = (n.world.det() < 0.0) as usize;
				let kind = (cut < 0.5 && m.alpha >= 0.996) as usize;
				if side != (kind, flip) { self.ctx.apply_pipeline(&self.toon[kind][flip]); side = (kind, flip); }
				let c = n.world.cofactor();
				let s = if flip == 1 { -1.0 } else { 1.0 };
				let k = |v: V3| [v.x * s, v.y * s, v.z * s, 0.0];
				let g = &self.meshes[id];
				self.ctx.apply_bindings_from_slice(&[g.vb], g.ib, &[tex, self.map]);
				self.ctx.apply_uniforms(UniformsSource::table(&Toon { vp: if m.front { near.0 } else { shot.vp.0 }, sun: shot.sun.0, model: n.world.0, nx: k(c[0]), ny: k(c[1]), nz: k(c[2]), light: if m.front && shot.shadows { [l.x, l.y, l.z, 0.2] } else { light }, eye: [shot.eye.x, shot.eye.y, shot.eye.z, 0.0], tint: [m.tint.r, m.tint.g, m.tint.b, m.alpha], params: [glow, 1.0, cut, 0.0], haze: self.haze, air: if shot.shadows { self.air } else { [1.0; 4] } }));
				self.ctx.draw(0, g.n, 1);
				self.draws += 1;
				self.faces += g.n as usize / 3;
			}
		}
	}

	/// La scena vista come nella versione con Unity: una telecamera prospettica che sul piano di gioco
	/// (z = 0) mostra la stessa area di quella 2D.
	pub fn scene(&mut self, cam: V2, size: f32, models: &[Model], sh: &Shapes) {
		self.upload(sh);
		(self.draws, self.faces) = (0, 0);
		let (w, h) = window::screen_size();
		let aspect = w / h.max(1.0);
		let tan = (FOV * 0.5 * DEG).tan();
		let distance = size / tan;
		let rot = Q::euler(TILT, 0.0, 0.0);
		let at = v3(cam.x, cam.y, 0.0);
		let eye = at - rot * V3::FORWARD * distance;
		let vp = camera(eye, rot, perspective(tan, aspect, distance * 0.4, distance + 900.0));

		// ombre: il riquadro del sole copre la zona visibile fra z = -6 e z = 20
		let srot = Q::euler(46.0, 28.0, 0.0);
		let inv = srot.conj();
		let (hx, hy) = (size * aspect * 1.12 + 2.0, size * 1.15 + 2.0);
		let (mut ex, mut ey, mut ez) = (0.0f32, 0.0f32, 0.0f32);
		for i in 0..8 {
			let s = |b: i32| if i >> b & 1 == 0 { -1.0 } else { 1.0 };
			let q = inv * v3(hx * s(0), hy * s(1), 13.0 * s(2));
			(ex, ey, ez) = (ex.max(q.x.abs()), ey.max(q.y.abs()), ez.max(q.z.abs()));
		}
		let mut c = inv * (at + v3(0.0, 0.0, 7.0));
		let (tx, ty) = (2.0 * ex / MAP as f32, 2.0 * ey / MAP as f32); // a passi di un punto: i bordi non tremano
		c.x = (c.x / tx).round() * tx;
		c.y = (c.y / ty).round() * ty;
		let suncam = ortho(ex, ey, -ez, ez) * M4::trs(-c, inv, V3::ONE);
		self.ctx.begin_pass(Some(self.map_pass), PassAction::Clear { color: None, depth: Some(1.0), stencil: None });
		self.ctx.apply_pipeline(&self.cast[0]);
		for m in models.iter().filter(|m| m.on && !m.flies && m.alpha >= 0.45) {
			for n in m.nodes.iter().filter(|n| n.seen) {
				let Some(id) = n.mesh else { continue };
				let ball = &sh.list[id];
				let q = suncam.point(n.world.point(ball.center));
				let r = ball.radius * n.world.max_scale();
				if q.x.abs() > 1.0 + r / ex || q.y.abs() > 1.0 + r / ey || q.z > 1.0 + r / ez { continue; }
				let g = &self.meshes[id];
				self.ctx.apply_bindings_from_slice(&[g.vb], g.ib, &[]);
				self.ctx.apply_uniforms(UniformsSource::table(&Cast { sun: suncam.0, model: n.world.0 }));
				self.ctx.draw(0, g.n, 1);
				self.draws += 1;
				self.faces += g.n as usize / 3;
			}
		}
		self.ctx.end_render_pass();

		self.ctx.begin_default_pass(PassAction::clear_color(self.haze[0], self.haze[1], self.haze[2], 1.0));
		let shot = Shot { vp, eye, sun: suncam, shadows: true };
		self.models(&shot, models.iter(), sh);
		// panorama per ultimo: gran parte è già coperta
		let l = sun();
		self.ctx.apply_pipeline(&self.toon[2][0]);
		for i in 0..self.scenery.len() {
			let i = self.scenery.len() - 1 - i;
			let (id, [glow, haze], follow) = self.scenery[i];
			let model = M4::trs(if follow { at } else { V3::ZERO }, Q::ID, V3::ONE);
			let g = &self.meshes[id];
			self.ctx.apply_bindings_from_slice(&[g.vb], g.ib, &[self.white, self.map]);
			self.ctx.apply_uniforms(UniformsSource::table(&Toon { vp: vp.0, sun: suncam.0, model: model.0, nx: [1., 0., 0., 0.], ny: [0., 1., 0., 0.], nz: [0., 0., 1., 0.], light: [l.x, l.y, l.z, 0.0], eye: [eye.x, eye.y, eye.z, 0.0], tint: [1.0; 4], params: [glow, haze, 0.0, 0.0], haze: self.haze, air: self.air }));
			self.ctx.draw(0, g.n, 1);
		}
	}

	/// Il pannello, sopra la scena.
	pub fn hud(&mut self, hud: &Hud) {
		if hud.quads.is_empty() { return; }
		let (w, h) = window::screen_size();
		self.ctx.apply_pipeline(&self.flat);
		let n = hud.quads.len().min(MAX_FLAT * 4);
		self.ctx.buffer_update(self.flat_vb, BufferSource::slice(&hud.quads[..n]));
		let mut from = 0;
		for &(t, to) in &hud.batches {
			let to = to.min(n / 4);
			self.ctx.apply_bindings_from_slice(&[self.flat_vb], self.flat_ib, &[t]);
			self.ctx.apply_uniforms(UniformsSource::table(&[2.0 / w, 2.0 / h, 0.0, 0.0f32]));
			self.ctx.draw(from as i32 * 6, (to - from) as i32 * 6, 1);
			from = to;
		}
	}
	pub fn finish(&mut self) { self.ctx.end_render_pass(); }
	pub fn commit(&mut self) { self.ctx.commit_frame(); }

	/// Fotografa un modello 3D per usarlo come icona a schermo.
	pub fn photo(&mut self, name: &str, size: f32, m: &Model, sh: &Shapes) {
		const N: u32 = 512;
		self.upload(sh);
		let color = self.ctx.new_render_texture(linear(N, N));
		let depth = self.ctx.new_render_texture(TextureParams { width: N, height: N, format: TextureFormat::Depth, min_filter: FilterMode::Nearest, mag_filter: FilterMode::Nearest, ..Default::default() });
		let pass = self.ctx.new_render_pass(color, Some(depth));
		let eye = v3(0.0, 0.0, -20.0);
		let vp = camera(eye, Q::ID, ortho(size, size, 1.0, 40.0));
		self.ctx.begin_pass(Some(pass), PassAction::clear_color(0.0, 0.0, 0.0, 0.0));
		// il riquadro delle ombre resta fuori: qui non servono
		self.models(&Shot { vp, eye, sun: M4::trs(v3(9.0, 9.0, 9.0), Q::ID, V3::ZERO), shadows: false }, std::iter::once(m), sh);
		self.ctx.end_render_pass();
		self.ctx.texture_generate_mipmaps(color);
		self.textures.insert(name.to_string(), color);
	}

	/// Quello che si vede nella finestra, dall'alto in basso: per le prove.
	#[cfg(not(target_arch = "wasm32"))]
	pub fn grab(&self) -> (u32, u32, Vec<u8>) {
		let (w, h) = window::screen_size();
		let (w, h) = (w as usize, h as usize);
		let mut px = vec![0u8; w * h * 4];
		unsafe { gl::glReadPixels(0, 0, w as i32, h as i32, gl::GL_RGBA, gl::GL_UNSIGNED_BYTE, px.as_mut_ptr() as *mut _); }
		(w as u32, h as u32, px.chunks(w * 4).rev().flat_map(|r| r.iter().copied()).collect())
	}
}

const MAX_FLAT: usize = 2048;
static EMPTY: [Vertex; 1] = [Vertex { pos: V3::ZERO, n: V3::UP, uv: v2(0.0, 0.0), col: [0; 4] }];

/// I sei piani dell'inquadratura, normali verso l'interno.
fn planes(m: &M4) -> [[f32; 4]; 6] {
	let r = |i: usize| [m.0[i], m.0[4 + i], m.0[8 + i], m.0[12 + i]];
	let (x, y, z, w) = (r(0), r(1), r(2), r(3));
	let mix = |a: [f32; 4], s: f32| {
		let p: [f32; 4] = std::array::from_fn(|i| w[i] + a[i] * s);
		let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt().max(1e-9);
		p.map(|v| v / l)
	};
	[mix(x, 1.0), mix(x, -1.0), mix(y, 1.0), mix(y, -1.0), mix(z, 1.0), mix(z, -1.0)]
}
fn visible(planes: &[[f32; 4]; 6], world: &M4, m: &Mesh) -> bool {
	let c = world.point(m.center);
	let r = m.radius * world.max_scale();
	planes.iter().all(|p| p[0] * c.x + p[1] * c.y + p[2] * c.z + p[3] > -r)
}

/// Le lettere usate finora, a ogni grandezza, in un'unica immagine.
pub struct Atlas { pub tex: TextureId, glyphs: HashMap<(char, u32), Glyph>, x: usize, y: usize, row: usize }
#[derive(Clone, Copy, Default)]
pub struct Glyph { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub uv: [f32; 4], pub advance: f32 }
const ATLAS: usize = 1024;
impl Atlas {
	fn new(ctx: &mut dyn RenderingBackend) -> Atlas {
		Atlas { tex: ctx.new_texture_from_data_and_format(&vec![0; ATLAS * ATLAS * 4], TextureParams { width: ATLAS as u32, height: ATLAS as u32, ..Default::default() }), glyphs: HashMap::new(), x: 0, y: 0, row: 0 }
	}
}
impl Renderer {
	pub fn glyph(&mut self, c: char, px: u32) -> Glyph {
		if let Some(g) = self.atlas.glyphs.get(&(c, px)) { return *g; }
		let (m, cover) = self.font.rasterize(c, px as f32);
		let a = &mut self.atlas;
		if a.x + m.width + 1 > ATLAS { a.x = 0; a.y += a.row + 1; a.row = 0; }
		if a.y + m.height + 1 > ATLAS { a.glyphs.clear(); (a.x, a.y, a.row) = (0, 0, 0); } // pieno: si ricomincia
		if m.width > 0 && m.height > 0 {
			let px: Vec<u8> = cover.iter().flat_map(|&c| [c; 4]).collect();
			self.ctx.texture_update_part(a.tex, a.x as i32, a.y as i32, m.width as i32, m.height as i32, &px);
		}
		let n = ATLAS as f32;
		let g = Glyph { x: m.xmin as f32, y: m.ymin as f32, w: m.width as f32, h: m.height as f32, uv: [a.x as f32 / n, a.y as f32 / n, (a.x + m.width) as f32 / n, (a.y + m.height) as f32 / n], advance: m.advance_width };
		a.x += m.width + 1;
		a.row = a.row.max(m.height);
		a.glyphs.insert((c, px), g);
		g
	}
}
