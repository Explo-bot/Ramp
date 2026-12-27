//! Costruisce le forme dei modelli 3D. Il colore sta nei vertici; il suo alfa vale 1 - lucentezza.
use crate::image::Image;
use crate::math::*;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Vertex { pub pos: V3, pub n: V3, pub uv: V2, pub col: [u8; 4] }
#[derive(Clone, Debug, Default)]
pub struct Mesh { pub verts: Vec<Vertex>, pub idx: Vec<u32>, pub center: V3, pub radius: f32 }

pub trait Ink { fn ink(self) -> Col4; }
impl Ink for i32 { fn ink(self) -> Col4 { hex(self as u32) } }
impl Ink for Col4 { fn ink(self) -> Col4 { self } }

// abbreviazioni usate dalle descrizioni dei modelli
pub fn p(x: f32, y: f32, z: f32) -> V3 { v3(x, y, z) }
pub fn v(r: f32, y: f32) -> V2 { v2(r, y) }
pub fn ink(h: i32, g: f32) -> Col4 { gloss(h as u32, g) }
pub fn euler(x: f32, y: f32, z: f32) -> Q { Q::euler(x, y, z) }
pub fn cos(a: f32) -> f32 { a.cos() }
pub fn sin(a: f32) -> f32 { a.sin() }
pub fn sqrt(a: f32) -> f32 { a.sqrt() }
pub fn abs(a: f32) -> f32 { a.abs() }
pub fn max(a: f32, b: f32) -> f32 { a.max(b) }
pub fn min(a: f32, b: f32) -> f32 { a.min(b) }
pub fn round(a: f32) -> f32 { round_even(a) }
pub fn lerp3(a: V3, b: V3, t: f32) -> V3 { a.lerp(b, t) }
/// Contatori con la virgola: entrano direttamente nei calcoli delle misure.
pub fn to(a: f32, b: f32) -> impl Iterator<Item = f32> { (a as i32..b as i32).map(|i| i as f32) }
pub fn upto(a: f32, b: f32) -> impl Iterator<Item = f32> { (a as i32..=b as i32).map(|i| i as f32) }
pub fn vary(r: &mut Seeded, c: i32, amount: f32) -> Col4 {
	let c = hex(c as u32);
	let f = 1.0 + (r.unit() * 2.0 - 1.0) * amount;
	rgba((c.r * f).clamp(0., 1.), (c.g * f).clamp(0., 1.), (c.b * f).clamp(0., 1.), c.a)
}

/// Lo stesso colore più scuro (f < 1) o più chiaro.
pub fn tone(c: i32, f: f32) -> i32 { let q = |s: i32| (((c >> s & 255) as f32 * f) as i32).min(255) << s; q(16) | q(8) | q(0) }

type Shade<'a> = Option<&'a dyn Fn(f32) -> Col4>;

/// `marks`: dove sono gli occhi, quanto sono grandi e il colore della pelle attorno, per farci le palpebre. `iris`: il colore degli occhi. `mean`: sopracciglia da cattivo.
pub struct MeshKit { m: Mesh, at: M4, color: Col4, pub flat_uv: bool, pub marks: Vec<(V3, f32, Col4)>, pub iris: i32, pub mean: bool }
impl MeshKit {
	pub fn new() -> MeshKit { MeshKit { m: Mesh::default(), at: M4::ID, color: WHITE, flat_uv: false, marks: vec![], iris: 0x7A5230, mean: false } }
	pub fn build(f: impl FnOnce(&mut MeshKit)) -> Mesh {
		let mut k = MeshKit::new();
		f(&mut k);
		k.finish()
	}
	pub fn from(m: Mesh) -> MeshKit { MeshKit { m, ..MeshKit::new() } }
	pub fn finish(self) -> Mesh {
		let mut m = self.m;
		let (mut lo, mut hi) = (V3::all(1e9), V3::all(-1e9));
		for v in &m.verts { let p = v.pos; lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)); hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)); }
		m.center = (lo + hi) * 0.5;
		m.radius = m.verts.iter().map(|v| (v.pos - m.center).len()).fold(0.0, f32::max);
		m
	}
	pub fn mark(&mut self, p: V3, r: f32) { self.marks.push((p, r, self.color)); }
	/// Mette il pezzo che segue sulla pancia di un corpo tondo: fuori è +x. Angolo in gradi, 0 = davanti.
	pub fn on(&mut self, r: f32, y: f32, a: f32) -> &mut Self { let (s, c) = (a * DEG).sin_cos(); self.att(v3(r * c, y, r * s), Q::rot_y(-a)) }
	pub fn paint(&mut self, c: impl Ink) -> &mut Self { self.color = c.ink(); self }
	pub fn shiny(&mut self, c: i32, g: f32) -> &mut Self { self.color = ink(c, g); self }
	pub fn at(&mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32) -> &mut Self { self.att(v3(x, y, z), Q::euler(rx, ry, rz)) }
	pub fn att(&mut self, p: V3, r: Q) -> &mut Self { self.at = M4::trs(p, r, V3::ONE); self }
	pub fn origin(&mut self) -> &mut Self { self.at = M4::ID; self }

	fn vert(&mut self, p: V3, n: V3, uv: V2) -> u32 {
		let c = self.at.cofactor();
		let pos = self.at.point(p);
		let uv = if self.flat_uv { v2(pos.x / 4.0 + 0.5, pos.y / 4.0 + 0.5) } else { uv };
		self.m.verts.push(Vertex { pos, n: (c[0] * n.x + c[1] * n.y + c[2] * n.z).norm(), uv, col: self.color.bytes() });
		self.m.verts.len() as u32 - 1
	}
	/// Triangolo orientato verso la normale dei vertici.
	fn face(&mut self, a: u32, b: u32, c: u32) {
		let v = |i: u32| self.m.verts[i as usize];
		let f = (v(b).pos - v(a).pos).cross(v(c).pos - v(a).pos);
		if f.dot(f) < 1e-12 { return; }
		let ok = f.dot(v(a).n + v(b).n + v(c).n) >= 0.0;
		self.m.idx.extend(if ok { [a, b, c] } else { [a, c, b] });
	}
	fn quad4(&mut self, v: u32) { self.face(v, v + 1, v + 2); self.face(v + 1, v + 3, v + 2); }

	/// Scatola dagli spigoli tondi: una sfera i cui ottanti vengono allontanati. Con size = 2r è una sfera.
	pub fn bx(&mut self, center: V3, size: V3, r: f32, k: f32) -> &mut Self {
		let k = k as usize;
		let h = size * 0.5;
		let e = v3(r.min(h.x), r.min(h.y), r.min(h.z));
		let inner = h - e;
		let (cols, rows, start) = (4 * (k + 1), 2 * (k + 1), self.m.verts.len() as u32);
		for i in 0..rows {
			let half = i / (k + 1);
			let lat = (-90.0 + 90.0 * half as f32 + 90.0 * (i % (k + 1)) as f32 / k as f32) * DEG;
			for j in 0..=cols {
				let q = j / (k + 1) % 4;
				let lon = (90.0 * q as f32 + 90.0 * (j % (k + 1)) as f32 / k as f32) * DEG;
				let d = v3(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin());
				let s = v3(if q == 0 || q == 3 { 1. } else { -1. }, if half == 0 { -1. } else { 1. }, if q < 2 { 1. } else { -1. });
				self.vert(center + s.mul_each(inner) + d.mul_each(e), v3(d.x / e.x.max(1e-3), d.y / e.y.max(1e-3), d.z / e.z.max(1e-3)), V2::default());
			}
		}
		let stride = cols as u32 + 1;
		for i in 0..rows as u32 - 1 {
			for j in 0..stride - 1 {
				let a = start + i * stride + j;
				self.face(a, a + 1, a + stride);
				self.face(a + 1, a + stride + 1, a + stride);
			}
		}
		let k = k as u32 + 1;
		for row in [start, start + (rows as u32 - 1) * stride] { self.face(row, row + k, row + 2 * k); self.face(row, row + 2 * k, row + 3 * k); }
		self
	}
	pub fn ell(&mut self, c: V3, radii: V3, k: f32) -> &mut Self { self.bx(c, radii * 2.0, 1e6, k) }
	pub fn ball(&mut self, x: f32, y: f32, z: f32, r: f32, k: f32) -> &mut Self { self.ell(v3(x, y, z), V3::all(r), k) }
	pub fn triangle(&mut self, a: V3, b: V3, c: V3) -> &mut Self {
		let mut n = (b - a).cross(c - a).norm();
		if n.dot(a + b + c) < 0.0 { n = -n; } // verso l'esterno rispetto all'origine
		let v = self.vert(a, n, V2::default());
		self.vert(b, n, V2::default());
		self.vert(c, n, V2::default());
		self.face(v, v + 1, v + 2);
		self
	}
	/// Solido di rotazione attorno a y; il profilo è (raggio, altezza) dal basso in alto.
	pub fn lathe(&mut self, profile: &[V2], sides: f32) -> &mut Self { self.lathe_in(profile, sides, None, false) }
	pub fn lathe_in(&mut self, p: &[V2], sides: f32, paint: Shade, flat: bool) -> &mut Self {
		let keep = self.color;
		let sides = sides as usize;
		let soft = |n: V2, o: V2| { let o = o.norm(); let m = v2(o.y, -o.x); if n.dot(m) > 0.6 { (n + m).norm() } else { n } };
		for i in 0..p.len() - 1 {
			let (a, b) = (p[i], p[i + 1]);
			let d = (b - a).norm();
			let n = v2(d.y, -d.x);
			// normali morbide solo dove il profilo non fa spigolo
			let na = if !flat && i > 0 { soft(n, p[i] - p[i - 1]) } else { n };
			let nb = if !flat && i + 2 < p.len() { soft(n, p[i + 2] - p[i + 1]) } else { n };
			for j in 0..sides {
				if let Some(f) = paint { self.color = f(j as f32); }
				let (t0, t1) = (PI * 2.0 * j as f32 / sides as f32, PI * 2.0 * (j + 1) as f32 / sides as f32);
				let tm = (t0 + t1) / 2.0;
				let v = self.m.verts.len() as u32;
				for (q, n, t) in [(a, na, t0), (a, na, t1), (b, nb, t0), (b, nb, t1)] {
					let tn = if flat { tm } else { t };
					self.vert(v3(q.x * t.cos(), q.y, q.x * t.sin()), v3(n.x * tn.cos(), n.y, n.x * tn.sin()), V2::default());
				}
				self.quad4(v);
			}
		}
		self.color = keep;
		self
	}
	/// Telo a due facce: `f` dà il punto della riga (dal bordo al centro) all'angolo dato. L'ultima riga è un punto solo.
	pub fn cloth(&mut self, rows: usize, sides: usize, f: &dyn Fn(usize, f32) -> V3, outside: &dyn Fn(usize) -> Col4, inside: Col4) -> &mut Self {
		let keep = self.color;
		let at: Vec<Vec<V3>> = (0..rows).map(|i| (0..sides).map(|j| f(i, PI * 2.0 * j as f32 / sides as f32)).collect()).collect();
		let mut n: Vec<Vec<V3>> = (0..rows).map(|i| (0..sides).map(|j| {
			let up = at[(i + 1).min(rows - 1)][j] - at[i.saturating_sub(1)][j];
			let n = up.cross(at[i][(j + 1) % sides] - at[i][(j + sides - 1) % sides]);
			if n.dot(n) < 1e-10 { V3::UP } else { n.norm() }
		}).collect()).collect();
		let top = n[rows - 2].iter().fold(V3::UP * 0.01, |a, b| a + *b).norm();
		n[rows - 1].fill(top);
		for (side, thick) in [(1.0, 0.0), (-1.0, 0.06)] {
			for i in 0..rows - 1 {
				for j in 0..sides {
					self.color = if side > 0.0 { outside(j) } else { inside };
					let v = self.m.verts.len() as u32;
					for (a, b) in [(i, j), (i, (j + 1) % sides), (i + 1, j), (i + 1, (j + 1) % sides)] { self.vert(at[a][b] - n[a][b] * thick, n[a][b] * side, V2::default()); }
					self.quad4(v);
				}
			}
		}
		self.color = keep;
		self
	}
	fn along(&mut self, a: V3, d: V3, f: impl FnOnce(&mut Self)) -> &mut Self {
		let keep = self.at;
		self.at = keep * M4::trs(a, Q::from_to(V3::UP, if d.dot(d) < 1e-8 { V3::UP } else { d }), V3::ONE);
		f(self);
		self.at = keep;
		self
	}
	/// Tronco di cono dalle estremità tonde fra due punti.
	pub fn limb(&mut self, a: V3, b: V3, ra: f32, rb: f32, sides: f32) -> &mut Self {
		let d = b - a;
		let quarter = |i: usize| (PI / 2.0 * i as f32 / 4.0).sin_cos();
		let mut p: Vec<V2> = (0..5).map(|i| { let (s, c) = quarter(i); v2(ra * s, -ra * c) }).collect();
		p.extend((0..5).map(|i| { let (s, c) = quarter(i); v2(rb * c, d.len() + rb * s) }));
		self.along(a, d, |k| { k.lathe(&p, sides); })
	}
	pub fn rod(&mut self, a: V3, b: V3, r: f32, sides: f32) -> &mut Self { self.cone(a, b, r, r, sides) }
	pub fn cone(&mut self, a: V3, b: V3, ra: f32, rb: f32, sides: f32) -> &mut Self {
		let h = (b - a).len();
		self.along(a, b - a, |k| { k.lathe(&[v2(0., 0.), v2(ra, 0.), v2(rb, h), v2(0., h)], sides); })
	}
	pub fn tube(&mut self, path: &[V3], r0: f32, r1: f32, sides: f32) -> &mut Self {
		// una curva sola che passa per tutti i punti, con le estremità tonde
		let last = path.len() - 1;
		let cut = if last < 2 { 1 } else if r0.max(r1) > 0.12 { 5 } else { 3 };
		let q = |i: i32| path[i.clamp(0, last as i32) as usize];
		let mut line: Vec<(V3, f32)> = vec![];
		for i in 0..last { for j in 0..cut {
			let (i, s) = (i as i32, j as f32 / cut as f32);
			let (a, b, c, d) = (q(i - 1), q(i), q(i + 1), q(i + 2));
			let at = (b * 2.0 + (c - a) * s + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (s * s) + (b * 3.0 - a - c * 3.0 + d) * (s * s * s)) * 0.5;
			line.push((at, lerp(r0, r1, (i as f32 + s) / last as f32)));
		} }
		line.push((path[last], r1));
		let m = line.len();
		let along = |i: usize| (line[(i + 1).min(m - 1)].0 - line[i.saturating_sub(1)].0).norm();
		// anelli: centro, raggio, direzione, quanto la normale guarda in avanti
		let mut rings: Vec<(V3, f32, V3, f32)> = vec![];
		let (d0, d1) = (along(0), along(m - 1));
		for s in [1.0f32, 0.7, 0.35] { rings.push((line[0].0 - d0 * (r0 * s), r0 * (1.0 - s * s).max(0.0).sqrt(), d0, -s)); }
		for i in 0..m { rings.push((line[i].0, line[i].1, along(i), 0.0)); }
		for s in [0.35f32, 0.7, 1.0] { rings.push((line[m - 1].0 + d1 * (r1 * s), r1 * (1.0 - s * s).max(0.0).sqrt(), d1, s)); }
		let sides = sides as u32;
		let mut u = if d0.y.abs() < 0.9 { V3::UP.cross(d0).norm() } else { V3::RIGHT.cross(d0).norm() };
		let start = self.m.verts.len() as u32;
		for &(c, r, d, f) in &rings {
			u = u - d * u.dot(d); u = if u.dot(u) < 1e-6 { V3::RIGHT.cross(d + V3::UP * 0.01).norm() } else { u.norm() };
			let w = d.cross(u);
			for j in 0..sides { let (s, k) = (PI * 2.0 * j as f32 / sides as f32).sin_cos(); let out = u * k + w * s; self.vert(c + out * r, (out * (1.0 - f * f).max(0.0).sqrt() + d * f).norm(), V2::default()); }
		}
		for i in 0..rings.len() as u32 - 1 { for j in 0..sides { let (a, b) = (start + i * sides + j, start + i * sides + (j + 1) % sides); self.face(a, b, a + sides); self.face(b, b + sides, a + sides); } }
		self
	}
	fn flat4(&mut self, x: [f32; 2], y: [f32; 2], z: f32, uv: [[f32; 2]; 2], low: Col4, high: Col4) -> &mut Self {
		let v = self.m.verts.len() as u32;
		for c in 0..4 {
			let (i, j) = (c & 1, c >> 1);
			self.color = if j == 0 { low } else { high };
			self.vert(v3(x[i], y[j], z), v3(0., 0., -1.), v2(uv[0][i], uv[1][j]));
		}
		self.quad4(v);
		self
	}
	/// Rettangolo verso chi guarda, con le coordinate della texture (x0, y0, x1, y1).
	pub fn quad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, uv: [f32; 4]) -> &mut Self { self.flat4([x0, x1], [y0, y1], z, [[uv[0], uv[2]], [uv[1], uv[3]]], WHITE, WHITE) }
	/// Striscia con sfumatura verticale.
	pub fn band(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, low: Col4, high: Col4) -> &mut Self { self.flat4([x0, x1], [y0, y1], z, [[0.; 2]; 2], low, high) }

	/// Dà spessore a un disegno: davanti e dietro la texture, ai bordi pareti dello stesso colore.
	pub fn relief(&mut self, t: &Image, area: [f32; 4], ppu: f32, z0: f32, z1: f32) -> &mut Self {
		let [ox, oy, w, h] = area.map(|a| a as i32);
		let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && t.get(x + ox, y + oy)[3] > 127;
		let uv = |x: f32, y: f32| v2((x + ox as f32) / t.w as f32, (y + oy as f32) / t.h as f32);
		let at = |x: f32, y: f32, z: f32| v3((x - w as f32 * 0.5) / ppu, (y - h as f32 * 0.5) / ppu, z);
		let mut used = vec![false; (w * h) as usize];
		let id = |x: i32, y: i32| (y * w + x) as usize;
		for y in 0..h {
			for x in 0..w {
				if !solid(x, y) || used[id(x, y)] { continue; }
				let (mut rw, mut rh) = (1, 1);
				while solid(x + rw, y) && !used[id(x + rw, y)] { rw += 1; }
				while y + rh < h && (0..rw).all(|i| solid(x + i, y + rh) && !used[id(x + i, y + rh)]) { rh += 1; }
				for j in 0..rh { for i in 0..rw { used[id(x + i, y + j)] = true; } }
				for (n, z) in [(-1.0, z0), (1.0, z1)] {
					let v = self.m.verts.len() as u32;
					for c in 0..4 {
						let (i, j) = (c & 1, c >> 1);
						let (x, y, rw, rh) = (x as f32, y as f32, rw as f32, rh as f32);
						self.vert(at(x + i as f32 * rw, y + j as f32 * rh, z), v3(0., 0., n), uv(x + if i == 0 { 0.5 } else { rw - 0.5 }, y + if j == 0 { 0.5 } else { rh - 0.5 }));
					}
					self.quad4(v);
				}
			}
		}
		// bordi, uniti in strisce
		for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
			let vertical = dx != 0;
			let (na, nb) = if vertical { (w, h) } else { (h, w) };
			for a in 0..na {
				let edge = |q: i32| { let (x, y) = if vertical { (a, q) } else { (q, a) }; q < nb && solid(x, y) && !solid(x + dx, y + dy) };
				let mut b = 0;
				while b < nb {
					if !edge(b) { b += 1; continue; }
					let mut e = b;
					while edge(e + 1) { e += 1; }
					let line = (a + if dx > 0 || dy > 0 { 1 } else { 0 }) as f32;
					let v = self.m.verts.len() as u32;
					for c in 0..4 {
						let (along, au) = if c & 1 == 0 { (b as f32, b as f32 + 0.5) } else { (e as f32 + 1.0, e as f32 + 0.5) };
						let z = if c < 2 { z0 } else { z1 };
						let au2 = a as f32 + 0.5;
						self.vert(if vertical { at(line, along, z) } else { at(along, line, z) }, v3(dx as f32, dy as f32, 0.), if vertical { uv(au2, au) } else { uv(au, au2) });
					}
					self.quad4(v);
					b = e + 1;
				}
			}
		}
		self
	}
	/// Lettere e pixel in rilievo: ogni '#' è un cubetto, quelli vicini vengono uniti.
	pub fn pixels(&mut self, rows: &[&str], x: f32, y: f32, cell: f32, z0: f32, z1: f32) -> &mut Self {
		for (r, row) in rows.iter().enumerate() {
			let b = row.as_bytes();
			let mut c = 0;
			while c < b.len() {
				if b[c] != b'#' { c += 1; continue; }
				let mut e = c;
				while e + 1 < b.len() && b[e + 1] == b'#' { e += 1; }
				self.bx(v3(x + (c + e + 1) as f32 * 0.5 * cell, y - (r as f32 + 0.5) * cell, (z0 + z1) * 0.5), v3((e - c + 1) as f32 * cell, cell, z1 - z0), 0.001, 1.0);
				c = e + 1;
			}
		}
		self
	}
	/// Maschera bombata: il disegno steso su una superficie curva, bucato dove è trasparente.
	pub fn mask(&mut self, t: &Image, ppu: f32, bulge: f32, n: u32) -> &mut Self {
		let (tw, th) = (t.w as f32, t.h as f32);
		let start = self.m.verts.len() as u32;
		let at = |u: f32, v: f32| {
			let (a, b) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
			v3((u - 0.5) * tw / ppu, (v - 0.5) * th / ppu, -bulge * (1.0 - a * a * 0.9).max(0.0).sqrt() * (1.0 - b * b * 0.8).max(0.0).sqrt())
		};
		for j in 0..=n {
			for i in 0..=n {
				let (u, v, d) = (i as f32 / n as f32, j as f32 / n as f32, 0.01);
				let mut m = (at(u, v + d) - at(u, v - d)).cross(at(u + d, v) - at(u - d, v));
				if m.z > 0.0 { m = -m; }
				self.vert(at(u, v), m, v2(u, v));
			}
		}
		for j in 0..n {
			for i in 0..n {
				if t.get(((i as f32 + 0.5) / n as f32 * tw) as i32, ((j as f32 + 0.5) / n as f32 * th) as i32)[3] < 128 { continue; }
				let a = start + j * (n + 1) + i;
				self.face(a, a + 1, a + n + 1);
				self.face(a + 1, a + n + 2, a + n + 1);
			}
		}
		self
	}
}
