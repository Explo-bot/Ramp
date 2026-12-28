//! I luoghi dei quadri dopo il primo: terreno, piattaforme, muri, porte, varchi, mezzi, minigiochi e arredi.
use crate::cast::*;
use crate::data::{Kind, Obj, Tag};
use crate::detail;
use crate::math::*;
use crate::meshkit::*;
use crate::model::*;
use crate::props;
use crate::scenery;
use crate::stage::*;
use crate::toys::{self, SKIN};
use crate::world::World;

/// Colori di un quadro: prato, terra, mattoni, malta, portale, battenti.
struct Look { top: i32, soil: i32, brick: i32, mortar: i32, frame: i32, leaf: i32 }
/// Il quadro 8 cambia aspetto salendo: mare, Terra, Luna.
pub fn place(n: usize, y: f32, whole: bool) -> usize { if n != 8 { n } else if whole { 83 } else if y < SHORE - 6.0 { 80 } else if y < SPACE { 81 } else { 82 } }
/// La superficie del mare e l'inizio dello spazio.
pub const SHORE: f32 = 60.0;
const SPACE: f32 = 112.0;
fn look(n: usize) -> Look {
	let l = |top, soil, brick, mortar, frame, leaf| Look { top, soil, brick, mortar, frame, leaf };
	match n {
		1 => l(0x86E05A, 0x9A6BC8, 0x4FA84A, 0x2F7A3A, 0xF6F0FF, 0xE23B6B),
		2 => l(0xF6DE9C, 0xD9AE6A, 0x9A6A3E, 0x5E3A1C, 0xC98A4A, 0x3F7FC9),
		3 => l(0x7FD65A, 0x3F8A5A, 0x3FC98A, 0x1F7A5A, 0xF7D04A, 0x1FAE6A),
		4 => l(0xD9B07A, 0xB5764A, 0xE8A25A, 0xB5764A, 0xE8542E, 0x3F6FB5),
		5 => l(0x4FAE3A, 0x7A5A3A, 0xA8A08A, 0x6B705A, 0xB8AE90, 0x8A5A30),
		6 => l(0x8FD65A, 0x8A6A4A, 0xC97A5A, 0xE6CFC6, 0xF4E9DA, 0x8A3B3B),
		7 => l(0xA5D86A, 0x7A5236, 0xD98A6A, 0xE8D8C0, 0xFFFFFF, 0x4F9A5A),
		80 => l(0xF0DFA8, 0xB59A6A, 0x7A9AA8, 0x4A6A7A, 0xC98A3A, 0x3F8FA9),
		81 => l(0x8FCB6A, 0x9A7A52, 0x9AA5B4, 0x6B7686, 0xC9D2DC, 0x5A6A8A),
		82 => l(0xD8DAE6, 0x9A9DB2, 0xB5B8C9, 0x8A8DA2, 0xE8EAF4, 0x6B5BC2),
		9 => l(0xFBFDFF, 0x9AB8D0, 0xB5A090, 0x7A6A6A, 0xD8E8F4, 0xC23B3B),
		_ => l(0xF3C9EC, 0xB79AE0, 0xF7B8D8, 0xFFF1F8, 0xF7D04A, 0x7A5BD0),
	}
}

fn land(k: &mut MeshKit, n: usize, w: f32, h: f32, seed: i32) {
	let l = look(n);
	let top = h / 2.0;
	let (z0, z1) = (-4.0, 16.0);
	let mut r = Seeded::new(seed + n as i32 * 7);
	k.paint(l.soil).bx(p(0.0, -0.6, (z0 + z1) / 2.0), p(w, h - 1.2, z1 - z0 - 0.6), 0.1, 1.0);
	match n {
		1 | 3..=7 | 81 => {
			scenery::grass(k, w, top, z0, z1, l.top, l.soil, l.soil, &[], seed as f32);
			if n == 3 { for row in 0..4 { for i in to(0.0, 7.0) { let x = (i + 0.5 + if row % 2 == 0 { 0.0 } else { 0.5 }) * w / 7.0 - w / 2.0; k.paint(vary(&mut r, 0xF7CB3A, 0.1)).bx(p(min(x, w / 2.0 - w / 14.0), top + 0.06, -2.6 + row as f32 * 1.5), p(w / 7.0 - 0.16, 0.16, 1.34), 0.05, 1.0); } } }
		}
		10 => {
			k.paint(l.top).bx(p(0.0, top - 0.8, 6.0), p(w, 1.6, 20.0), 0.5, 3.0);
			for i in to(0.0, 7.0) { let x = (i + 0.5) * w / 7.0 - w / 2.0; k.paint(vary(&mut r, l.top, 0.04)).ell(p(x, top - 1.5, z0 + 0.2), p(1.7, r.range(1.1, 1.7), 1.0), 4.0); let c = [0xE3B5EC, 0xCDB0F0, 0xF7D3EE][r.below(3.0) as usize]; k.paint(c).ell(p(x + 0.8, top - 3.6, z0 + 0.4), p(1.9, r.range(1.2, 1.9), 0.9), 4.0); }
		}
		_ => {
			k.paint(l.top).bx(p(0.0, top - 0.7, (z0 + z1) / 2.0), p(w + 0.1, 1.4, z1 - z0), 0.45, 3.0);
			for _ in 0..14 { let (x, z) = (r.range(-w / 2.0 + 1.0, w / 2.0 - 1.0), r.range(3.0, z1 - 1.0)); k.paint(vary(&mut r, l.top, 0.08)).ell(p(x, top - 0.1, z), p(r.range(0.6, 1.8), r.range(0.15, 0.5), r.range(0.5, 1.2)), 3.0); }
			if n == 82 { for _ in 0..3 { let (x, z, q) = (r.range(-6.0, 6.0), r.range(4.0, 13.0), r.range(0.9, 1.8)); k.paint(0xB5B8C9); for i in to(0.0, 10.0) { let a = i * PI / 5.0; k.ell(p(x + q * cos(a), top, z + q * 0.8 * sin(a)), p(0.6, 0.35, 0.5), 2.0); } } }
			if n == 9 { for i in to(0.0, 8.0) { let x = (i + r.unit()) * w / 8.0 - w / 2.0; k.shiny(0xD5F0FF, 0.9).cone(p(x, top - 1.0, z0 + 0.1), p(x, top - r.range(1.8, 3.4), z0), 0.3, 0.03, 6.0); } }
			if n == 80 { k.shiny(0xF59A7A, 0.5); props::star(k.at(r.range(-5.0, 5.0), top + 0.1, 5.0, 80.0, 20.0, 0.0), 0.9, 0.3); k.origin(); }
		}
	}
	// sassi nella terra
	for _ in 0..9 { let s = r.range(0.4, 1.1); k.paint(vary(&mut r, l.soil, 0.22)).ell(p(r.range(-w / 2.0 + 1.0, w / 2.0 - 1.0), top - r.range(2.6, 14.0), z0 + 0.35), p(s * 1.4, s, 0.3), 2.0); }
}

/// Piattaforma larga w e alta 2, centrata nell'origine.
fn shelf(k: &mut MeshKit, n: usize, w: f32, seed: i32) {
	let mut r = Seeded::new(seed);
	let (z0, z1) = (-3.0, 6.0);
	let zc = (z0 + z1) / 2.0;
	let half = w / 2.0;
	match n {
		1 => { // un libro
			let c = [0xD8344A, 0x3F6FB5, 0x3FA95A, 0x8A5BC2][seed as usize % 4];
			k.shiny(c, 0.3).bx(p(0.0, 0.82, zc), p(w, 0.36, 9.0), 0.12, 2.0).bx(p(0.0, -0.82, zc), p(w, 0.36, 9.0), 0.12, 2.0).bx(p(-half + 0.25, 0.0, zc), p(0.5, 1.9, 9.0), 0.2, 2.0).paint(0xFFF6DE).bx(p(0.1, 0.0, zc), p(w - 0.8, 1.35, 8.4), 0.04, 1.0).paint(0xE3D3AC);
			for y in [-0.35, 0.0, 0.35] { k.bx(p(0.1, y, zc), p(w - 0.75, 0.05, 8.45), 0.01, 1.0); }
			k.shiny(0xF7D04A, 0.6).bx(p(-half + 1.4, 0.82, zc), p(0.3, 0.38, 9.04), 0.04, 1.0).bx(p(half - 1.0, 0.82, zc), p(0.3, 0.38, 9.04), 0.04, 1.0);
		}
		2 | 6 => { // assi e tronchi
			let c = if n == 2 { 0xC9955A } else { 0xA8784A };
			for i in to(0.0, 6.0) { k.paint(vary(&mut r, c, 0.12)).bx(p(r.range(-0.2, 0.2), 0.72, z0 + 0.75 + i * 1.5), p(w, 0.55, 1.4), 0.12, 2.0); }
			k.paint(0x7A5230); for x in [-half + 1.4, half - 1.4] { k.rod(p(x, 0.0, z0 + 0.2), p(x, 0.0, z1 - 0.2), 0.5, 9.0); }
			if n == 2 { k.paint(0xE8D8B0); for x in [-half + 1.4, half - 1.4] { for i in to(0.0, 3.0) { k.lathe_at(p(x, 0.35, z0 + 0.1), 0.35 + i * 0.12); } k.tube(&[p(x, 0.2, z0), p(x + 0.3, -1.2, z0), p(x, -2.2, z0)], 0.12, 0.08, 5.0); } }
			else { for i in to(0.0, w) { if r.unit() < 0.5 { k.paint(0x7CC04A).ell(p(i - half + 0.5, 0.75, z0 + 0.05), p(0.6, 0.5, 0.35), 2.0); } } }
		}
		3 => { k.shiny(0x2FBF7F, 0.9).bx(p(0.0, -0.25, zc), p(w - 0.4, 1.5, 8.6), 0.4, 2.0); let m = round(w / 2.0); for i in to(0.0, m) { for j in to(0.0, 3.0) { k.paint(vary(&mut r, 0xF7CB3A, 0.1)).bx(p((i + 0.5) * w / m - half, 0.72, z0 + 1.5 + j * 3.0), p(w / m - 0.12, 0.56, 2.88), 0.1, 2.0); } k.shiny(0x7FF0C0, 0.9).cone(p((i + 0.5) * w / m - half, -0.7, z0 + 1.0), p((i + 0.5) * w / m - half, -1.9, z0 + 1.0), 0.5, 0.05, 5.0); } }
		4 => { let c = [0xE23B3B, 0x3F6FB5, 0xF7C52E, 0x3FA95A, 0xE87A2E]; let m = round(w / 2.3); for i in to(0.0, m) { k.shiny(c[(i as usize + seed as usize) % 5], 0.4).bx(p((i + 0.5) * w / m - half, 0.0, zc), p(w / m - 0.1, 2.0, 9.0), 0.22, 2.0).paint(0xFFF6DE).bx(p((i + 0.5) * w / m - half, 0.0, z0), p(w / m * 0.62, 1.3, 0.14), 0.12, 2.0).paint(c[(i as usize + seed as usize) % 5]).ball((i + 0.5) * w / m - half, 0.0, z0 - 0.02, 0.38, 3.0); } }
		5 | 80 | 82 => {
			let (c, moss) = if n == 5 { (0xA8A08A, 0x5DAE3A) } else if n == 80 { (0xE88A7A, 0xF7B0A0) } else { (0xB5B8C9, 0xD8DAE6) };
			let m = round(w / 3.0);
			for i in to(0.0, m) { k.paint(vary(&mut r, c, 0.12)).bx(p((i + 0.5) * w / m - half, -0.1, zc), p(w / m - 0.08, 1.7 + r.range(-0.2, 0.2), 9.0), 0.4, 3.0); }
			k.paint(moss).bx(p(0.0, 0.8, zc), p(w + 0.1, 0.4, 9.2), 0.2, 2.0);
			for i in to(0.0, w * 0.8) { let x = r.range(-half + 0.4, half - 0.4); if n == 5 { k.paint(vary(&mut r, moss, 0.15)).limb(p(x, 0.7, z0), p(x + 0.1, 0.4 - r.unit() * 1.6, z0 - 0.05), 0.24, 0.1, 5.0); } else if n == 80 && i % 3.0 == 0.0 { k.paint(vary(&mut r, 0xE8547A, 0.2)).limb(p(x, -0.6, z0 + 0.6), p(x + r.range(-0.5, 0.5), -2.4, z0 + 0.4), 0.35, 0.18, 6.0); } }
		}
		7 => { k.paint(0xB5834A); for i in to(0.0, 2.0) { k.bx(p(0.0, 0.42 - i * 0.95, z0 + 0.2), p(w, 0.85, 0.4), 0.08, 2.0).bx(p(0.0, 0.42 - i * 0.95, z1 - 0.2), p(w, 0.85, 0.4), 0.08, 2.0); } for s in [-1.0f32, 1.0] { k.bx(p(s * (half - 0.2), -0.05, zc), p(0.4, 1.85, 8.8), 0.08, 2.0); } k.paint(0x7A5236).bx(p(0.0, 0.0, zc), p(w - 0.6, 1.9, 8.4), 0.1, 1.0); for i in to(0.0, w / 1.6) { let x = (i + 0.6) * 1.6 - half; for (z, _) in [(2.6, 0), (4.4, 1)] { k.paint(0xF2872E).cone(p(x, 1.4, z), p(x, 0.8, z), 0.4, 0.3, 8.0).paint(vary(&mut r, 0x5DBB4A, 0.15)); for a in [-0.4f32, 0.0, 0.4] { k.cone(p(x, 1.3, z), p(x + a, 2.5, z), 0.16, 0.03, 4.0); } } } }
		81 => { k.shiny(0x8A96A6, 0.6).bx(p(0.0, 0.7, zc), p(w, 0.6, 9.0), 0.1, 2.0).bx(p(0.0, -0.8, z0 + 0.6), p(w, 0.4, 0.8), 0.06, 1.0); let m = round(w / 2.0); for i in to(0.0, m) { let (a, b) = (i * w / m - half, (i + 1.0) * w / m - half); k.shiny(0x6B7686, 0.5).rod(p(a + 0.1, if i % 2.0 == 0.0 { -0.7 } else { 0.5 }, z0 + 0.6), p(b - 0.1, if i % 2.0 == 0.0 { 0.5 } else { -0.7 }, z0 + 0.6), 0.16, 6.0).shiny(0xE8ECF2, 0.8).ball((a + b) / 2.0, 0.72, z0 - 0.02, 0.16, 2.0); } }
		9 => { k.paint(0x9A7A5E).bx(p(0.0, -0.35, zc), p(w - 0.3, 1.2, 8.6), 0.3, 2.0).paint(0xFBFDFF).bx(p(0.0, 0.55, zc), p(w, 0.9, 9.0), 0.42, 3.0); let mut x = -half + 0.5; while x < half - 0.3 { k.paint(0xFBFDFF).ell(p(x, 0.25, z0 + 0.1), p(0.6, r.range(0.3, 0.7), 0.4), 3.0).shiny(0xD5F0FF, 0.9).cone(p(x, -0.6, z0 + 0.4), p(x, -r.range(1.3, 2.7), z0 + 0.4), 0.2, 0.02, 5.0); x += r.range(0.8, 1.3); } }
		_ => { k.paint(0xE8A85A).bx(p(0.0, -0.45, zc), p(w - 0.3, 1.1, 8.8), 0.2, 2.0); for i in to(0.0, w / 1.2) { k.paint(0xC98A3A).bx(p((i + 0.5) * 1.2 - half, -0.45, z0 + 0.08), p(0.12, 1.0, 0.14), 0.02, 1.0); } k.shiny(0xFF9FCB, 0.6).bx(p(0.0, 0.5, zc), p(w, 1.0, 9.0), 0.45, 3.0); let mut x = -half + 0.7; while x < half - 0.4 { k.shiny(0xFF9FCB, 0.6).limb(p(x, 0.3, z0 + 0.15), p(x, -r.range(0.3, 1.3), z0 + 0.05), 0.42, 0.34, 7.0); x += 1.1; } let c = [0x6BD3F7, 0xF7E04A, 0xFFFFFF, 0x9AE86A]; for i in to(0.0, w) { k.paint(c[i as usize % 4]).bx(p(i - half + 0.5, 0.45, z0 - 0.02), p(0.5, 0.16, 0.12), 0.05, 1.0); } }
	}
}
trait Ring { fn lathe_at(&mut self, c: V3, r: f32) -> &mut Self; }
impl Ring for MeshKit { fn lathe_at(&mut self, c: V3, r: f32) -> &mut Self { for i in to(0.0, 8.0) { let (a, b) = (i * PI / 4.0, (i + 1.0) * PI / 4.0); self.rod(c + p(r * cos(a), r * sin(a) - 0.3, -0.15), c + p(r * cos(b), r * sin(b) - 0.3, -0.15), 0.07, 5.0); } self } }

fn hedge(k: &mut MeshKit, w: f32, h: f32, roses: bool) {
	let mut r = Seeded::new((w * 7.0 + h) as i32);
	k.paint(0x2F7A3A).bx(p(0.0, h / 2.0, 1.0), p(w - 0.8, h, 7.0), 0.4, 2.0);
	let rows = round(h / 1.5);
	for j in to(0.0, rows) { for i in to(0.0, 4.0) { let s = r.range(0.95, 1.4); k.paint(vary(&mut r, 0x4FA84A, 0.18)).ell(p((i + r.unit()) * (w - 1.0) / 4.0 - (w - 1.0) / 2.0, (j + 0.5) * h / rows, -2.6), p(s, s, 0.8), 4.0); if roses && r.unit() < 0.22 { let (x, y) = (r.range(-w / 2.0 + 0.8, w / 2.0 - 0.8), (j + 0.5) * h / rows); k.shiny(0xE23B3B, 0.4).ball(x, y, -3.4, 0.5, 3.0).shiny(0xB82430, 0.4); for q in to(0.0, 5.0) { let a = q * PI * 0.4; k.ell(p(x + 0.38 * cos(a), y + 0.38 * sin(a), -3.5), p(0.27, 0.27, 0.2), 2.0); } } } }
	// foglie su tutta la faccia
	for _ in 0..(w * h * 1.6) as i32 { let (x, y) = (r.range(-w / 2.0 + 0.3, w / 2.0 - 0.3), r.range(0.3, h - 0.2)); k.paint(vary(&mut r, 0x5DBB52, 0.24)).at(x, y, -3.42, r.range(-24.0, 24.0), r.range(-24.0, 24.0), r.range(0.0, 180.0)).ell(V3::ZERO, p(0.3, 0.15, 0.06), 2.0); }
	k.origin();
}
fn heart(k: &mut MeshKit, r: f32) { k.ball(-r * 0.45, r * 0.3, 0.0, r * 0.62, 4.0).ball(r * 0.45, r * 0.3, 0.0, r * 0.62, 4.0).cone(p(0.0, r * 0.25, 0.0), p(0.0, -r, 0.0), r * 0.98, 0.03, 14.0); }

/// Il simbolo del quadro, sopra la porta.
fn emblem(k: &mut MeshKit, n: usize) {
	match n {
		1 => heart(k.shiny(0xE23B3B, 0.7), 1.1),
		2 => { k.paint(0xFFFFFF).ell(p(0.0, 0.2, 0.0), p(0.9, 0.85, 0.5), 4.0).bx(p(0.0, -0.6, 0.0), p(0.9, 0.6, 0.6), 0.12, 2.0).paint(0x23273A).ball(-0.35, 0.2, -0.45, 0.24, 2.0).ball(0.35, 0.2, -0.45, 0.24, 2.0).paint(0xFFFFFF).rod(p(-1.4, -1.2, 0.2), p(1.4, 0.0, 0.2), 0.16, 6.0).rod(p(1.4, -1.2, 0.2), p(-1.4, 0.0, 0.2), 0.16, 6.0); }
		3 => { k.shiny(0x3FE89A, 0.95).lathe(&[v(0.0, -1.2), v(1.1, 0.3), v(0.7, 0.9), v(0.0, 0.95)], 8.0); }
		4 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, 0.0); props::star(k.shiny(0xF7D04A, 0.7), 1.4, 0.4); k.origin(); }
		5 => { k.paint(0xF39A2B).ell(p(0.0, -0.4, 0.0), p(0.75, 0.62, 0.4), 4.0); for x in [-0.9f32, -0.3, 0.3, 0.9] { k.ell(p(x, 0.6 - x * x * 0.5, 0.0), p(0.26, 0.36, 0.3), 3.0); } }
		6 => { k.paint(0x2B2836).cone(p(0.0, 0.0, -0.3), p(0.0, 0.0, 0.3), 1.2, 1.2, 20.0).shiny(0xC9D2DC, 0.8).cone(p(0.0, 0.0, -0.4), p(0.0, 0.0, 0.4), 0.55, 0.55, 14.0); }
		7 => { k.paint(0xF2872E).cone(p(0.0, 0.5, 0.0), p(0.0, -1.4, 0.0), 0.65, 0.05, 10.0).paint(0x5DBB4A); for a in [-0.5f32, 0.0, 0.5] { k.cone(p(0.0, 0.4, 0.0), p(a, 1.6, 0.0), 0.2, 0.04, 5.0); } }
		8 | 80..=82 => { k.shiny(0xF7E9A0, 0.6).ball(0.0, 0.0, 0.0, 1.15, 5.0).paint(0xD8C46A).ball(-0.4, 0.3, -0.9, 0.3, 3.0).ball(0.4, -0.3, -0.95, 0.24, 3.0); }
		9 => { k.paint(0xFFFFFF); for i in to(0.0, 3.0) { let a = i * PI / 3.0; k.rod(p(-1.3 * cos(a), -1.3 * sin(a), 0.0), p(1.3 * cos(a), 1.3 * sin(a), 0.0), 0.16, 6.0); } for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.ball(1.3 * cos(a), 1.3 * sin(a), 0.0, 0.26, 2.0); } }
		_ => toys::hat(k, "crown"),
	}
}
/// Porta grande con due battenti. `shut`: sprangata, non si torna indietro.
fn doorway(b: &mut Maker, n: usize, shut: bool) {
	let l = look(n);
	let c = b.joint(ROOT, p(0.0, 0.0, 2.6));
	b.part(&format!("portale {n}"), c, V3::ZERO, |k| {
		k.paint(l.frame).bx(p(0.0, 0.2, 0.0), p(9.6, 0.4, 3.0), 0.1, 2.0);
		for s in [-1.0f32, 1.0] { k.bx(p(s * 3.7, 4.2, 0.0), p(1.3, 8.0, 1.6), 0.2, 2.0).bx(p(s * 3.7, 8.2, 0.0), p(1.7, 0.5, 2.0), 0.12, 2.0); }
		for i in to(0.0, 9.0) { let a = (i + 0.5) * PI / 9.0; k.paint(if i % 2.0 == 0.0 { l.frame } else { l.brick }).at(3.7 * cos(a), 8.3 + 3.0 * sin(a), 0.0, 0.0, 0.0, a / DEG - 90.0).bx(V3::ZERO, p(1.35, 1.1, 1.6), 0.14, 2.0); }
		k.origin();
	});
	b.glow(&format!("luce della porta {}", if shut { 0 } else { 1 }), c, p(0.0, 0.0, 0.45), |k| { k.paint(if shut { 0x3A3440 } else { 0xFFF6C2 }).bx(p(0.0, 4.4, 0.0), p(6.4, 8.0, 0.1), 0.02, 1.0).cone(p(0.0, 8.3, 0.0), p(0.0, 8.3, 0.1), 3.1, 3.1, 24.0); });
	for s in [-1.0f32, 1.0] {
		let q = b.part(&format!("battente {n} {s}"), c, p(s * 3.1, 0.4, 0.2), |k| {
			for i in to(0.0, 3.0) { k.paint(l.leaf).bx(p(-s * (0.52 + i * 1.02), 4.6 + i * 0.7 - (2.0 - i) * 0.1, 0.0), p(0.98, 8.6 + i * 1.3 - (2.0 - i) * 0.3, 0.4), 0.1, 2.0); }
			k.shiny(0xF7D04A, 0.7).bx(p(-s * 1.3, 2.0, -0.2), p(2.4, 0.4, 0.2), 0.08, 2.0).bx(p(-s * 1.3, 7.2, -0.2), p(2.4, 0.4, 0.2), 0.08, 2.0).ball(-s * 2.6, 4.4, -0.45, 0.36, 3.0);
		});
		if !shut { b.turn(q, Q::rot_y(s * 38.0)); }
	}
	let e = b.part(&format!("simbolo {n}"), c, p(0.0, 13.0, -0.2), |k| emblem(k, n));
	if shut {
		b.part("spranghe", c, p(0.0, 0.0, -0.4), |k| { k.paint(0xA9764C); for (y, a) in [(3.0, 14.0), (6.0, -12.0), (8.6, 8.0)] { k.at(0.0, y, 0.0, 0.0, 0.0, a).bx(V3::ZERO, p(8.4, 0.95, 0.35), 0.08, 2.0).shiny(0x4A4654, 0.6).ball(-3.4, 0.0, -0.2, 0.2, 2.0).ball(3.4, 0.0, -0.2, 0.2, 2.0).paint(0xA9764C); } k.origin().shiny(0xC9D2DC, 0.9).tube(&[p(-0.7, 5.0, -0.5), p(-0.6, 6.2, -0.5), p(0.0, 6.6, -0.5), p(0.6, 6.2, -0.5), p(0.7, 5.0, -0.5)], 0.2, 0.2, 7.0).shiny(0xE8B02E, 0.8).bx(p(0.0, 4.3, -0.55), p(2.0, 1.7, 0.7), 0.2, 2.0).paint(0x3A2A10).ball(0.0, 4.5, -0.9, 0.22, 2.0).bx(p(0.0, 4.1, -0.9), p(0.2, 0.7, 0.1), 0.04, 1.0); });
	} else { b.act(e, Motion::Bob(0.3, 2.0)); }
}

fn opening(w: &World, i: usize) -> f32 { match w.o[i].kind { Kind::Gate { open, .. } if open > 0.0 => (((w.now - open) / 1.8) as f32).clamp(0.0, 1.0), _ => 0.0 } }
/// Chi sbarrava la strada scappa saltellando.
fn flee(n: &mut [Node], k: usize, w: &World, i: usize, t: f32) {
	let q = opening(w, i);
	n[k].pos = n[k].pos + p(9.0 * q * q, 2.5 * (q * PI * 4.0).sin().abs() * (1.0 - q), 5.0 * q) + V3::UP * if q == 0.0 { 0.12 * (t * 2.4).sin() } else { 0.0 };
}
fn hinge(n: &mut [Node], k: usize, w: &World, i: usize, _: f32) { n[k].rot = n[k].rot * Q::rot_y(-105.0 * opening(w, i).sqrt()); }
fn raise(n: &mut [Node], k: usize, w: &World, i: usize, _: f32) { n[k].pos.y += 13.0 * opening(w, i); }
fn melt(n: &mut [Node], k: usize, w: &World, i: usize, _: f32) { let q = opening(w, i); n[k].scale = v3(1.0 + q * 0.6, (1.0 - q).max(0.03), 1.0 + q * 0.6); }

/// Il varco. Falso se il nome non è noto.
fn gate(b: &mut Maker, name: &str, size: V2) -> bool {
	b.m.fades = true;
	let c = b.joint(ROOT, V3::ZERO);
	let mut exit = flee as fn(&mut [Node], usize, &World, usize, f32);
	const Y: f32 = 150.0; // guarda verso chi arriva da sinistra
	match name {
		"littledoor" => {
			exit = |_, _, _, _, _| {};
			b.part("siepe con porticina", c, V3::ZERO, |k| { k.at(0.0, 7.0, 0.0, 0.0, 0.0, 0.0); hedge(k, 5.6, 7.0, true); k.origin().paint(0x2F7A3A).bx(p(0.0, 3.5, 3.6), p(4.6, 7.0, 2.0), 0.3, 2.0).paint(0xF6F0FF); for x in [-2.2f32, 2.2] { k.bx(p(x, 3.4, 0.0), p(0.7, 6.8, 3.0), 0.15, 2.0); } k.bx(p(0.0, 6.9, 0.0), p(5.4, 0.7, 3.2), 0.2, 2.0); });
			let d = b.part("porticina", c, p(-1.9, 0.2, -1.2), |k| { k.shiny(0x8A5BC2, 0.4).bx(p(1.9, 3.2, 0.0), p(3.8, 6.4, 0.4), 0.2, 2.0).paint(0x6B3FA8).bx(p(1.9, 4.6, -0.2), p(2.6, 2.2, 0.14), 0.1, 2.0).bx(p(1.9, 1.7, -0.2), p(2.6, 2.2, 0.14), 0.1, 2.0).shiny(0xF7C52E, 0.9).ball(3.3, 3.2, -0.4, 0.32, 3.0).paint(0x23273A).ball(3.3, 2.6, -0.25, 0.16, 2.0); });
			b.act(d, Motion::Own(hinge));
		}
		"hedge" => { exit = raise; b.part("siepe di rose", c, V3::ZERO, |k| hedge(k, 6.4, size.y, true)); }
		"queen" => {
			let (q, head) = b.man(c, Man { head: "queen", hat: "crown", coat: 0xE23B3B, legs: 0x23273A, skirt: true, hold: "wand", ..MAN }, 11.4, Y);
			b.part("vestito della regina", q, V3::ZERO, |k| { k.paint(0xFFFFFF).lathe(&[v(1.75, 0.55), v(1.85, 0.75), v(1.72, 0.95)], 18.0).lathe(&[v(1.2, 4.5), v(1.7, 5.0), v(1.0, 4.9)], 18.0); k.at(1.25, 2.4, 0.0, 0.0, 90.0, 0.0); heart(k.shiny(0xF7D04A, 0.7), 0.5); k.origin(); });
			let _ = head;
		}
		"hook" => { b.man(c, Man { head: "hook", hat: "pirate", coat: 0xC22B3B, legs: 0x23273A, skirt: true, hold: "hook", wear: "captain", ..MAN }, 11.0, Y); }
		"tinman" => { b.man(c, Man { head: "tin", coat: 0xAEBAC6, legs: 0x8E9AA6, shoe: 0x6B7686, hold: "axe", wear: "tin", ..MAN }, 11.4, Y); }
		"witch" => { exit = melt; b.man(c, Man { head: "witch", hat: "cone", coat: 0x2F2A3D, legs: 0x8A5BC2, skirt: true, hold: "broom", ..MAN }, 10.4, Y); }
		"fireeater" => { let (q, _) = b.man(c, Man { head: "ogre", hat: "top", coat: 0x7A2A5A, legs: 0x3B3546, hold: "club", wear: "tails", ..MAN }, 11.6, Y); b.size(q, 1.6); }
		"toylandgate" => { exit = raise; b.part("cancello dei balocchi", c, V3::ZERO, |k| { for i in to(0.0, 7.0) { let y = 1.0 + i * 1.9; k.shiny(if i % 2.0 == 0.0 { 0xE23B3B } else { 0xFFFFFF }, 0.4).bx(p(0.0, y, 0.5), p(5.6, 1.85, 5.0), 0.3, 2.0); } k.at(0.0, 8.0, -2.2, 0.0, 0.0, 0.0); props::star(k.shiny(0xF7D04A, 0.7), 1.9, 0.5); k.origin(); for s in [-1.0f32, 1.0] { k.shiny(0x3F6FB5, 0.5).ball(s * 2.2, 14.0, 0.0, 0.9, 4.0); } }); }
		"whale" => {
			b.turn(c, Q::rot_y(180.0));
			b.part("balena", c, V3::ZERO, |k| {
				k.shiny(0x3F6F9A, 0.6).ell(p(-3.5, 7.4, 1.5), p(8.0, 6.6, 5.6), 7.0).shiny(0xD8E8F2, 0.4).ell(p(-2.6, 3.6, 1.2), p(7.0, 3.8, 5.2), 6.0).paint(0x8AA8BE);
				for i in upto(-4.0, 4.0) { k.tube(&[p(3.6 - abs(i) * 0.35, 3.8, i * 0.9 + 1.0), p(2.6 - abs(i) * 0.3, 1.2, i * 0.8 + 1.0)], 0.12, 0.1, 5.0); }
				k.paint(0x1F2B4A).tube(&[p(-0.9, 5.4, 6.6), p(1.9, 4.8, 5.2), p(3.6, 4.6, 1.5), p(1.9, 4.8, -2.2)], 0.34, 0.34, 8.0).paint(0xFFFFFF).ball(1.6, 8.6, 5.6, 0.95, 4.0).paint(0x23273A).ball(2.0, 8.6, 6.3, 0.5, 3.0);
			});
			let s = b.part("spruzzo", c, p(-3.0, 13.6, 1.0), |k| { k.shiny(0xBFE9FF, 0.9).tube(&[V3::ZERO, p(0.0, 2.4, 0.0)], 0.4, 0.5, 8.0); for s in [-1.0f32, 1.0] { k.tube(&[p(0.0, 2.2, 0.0), p(s * 1.0, 3.4, 0.0), p(s * 2.2, 2.4, 0.0)], 0.5, 0.2, 7.0); } });
			b.act(s, Motion::Pulse(0.18, 5.0));
		}
		"monkeys" => for (x, y, z, s) in [(0.0, 0.0, -1.0, 6.4), (0.6, 0.0, 2.6, 6.8), (0.2, 5.6, 0.6, 6.4)] { let q = b.joint(c, p(x, y, z)); b.act(q, Motion::Rock(7.0, 3.0 + x)); b.man(q, Man { head: "monkey", coat: 0x9A6A3E, legs: 0x8A5A34, shoe: 0xF0C79A, wear: "fur", ..MAN }, s, Y - 20.0 * x); },
		"moondoor" => {
			exit = raise;
			b.part("porta della Luna", c, V3::ZERO, |k| {
				k.shiny(0x8A8DB8, 0.5).bx(p(0.0, size.y / 2.0, 0.8), p(5.4, size.y, 5.0), 0.5, 3.0).shiny(0x6B6FA0, 0.6);
				for y in [1.0, size.y - 1.0] { k.bx(p(0.0, y, 0.6), p(6.2, 1.6, 6.0), 0.4, 3.0); }
				k.paint(0xFFF3A0).tube(&[p(0.9, 9.6, -2.0), p(-0.9, 9.0, -2.1), p(-1.5, 7.2, -2.1), p(-0.8, 5.4, -2.1), p(1.0, 4.9, -2.0)], 0.6, 0.3, 10.0);
				for (x, y) in [(1.3f32, 7.8f32), (1.6, 6.4), (-1.9, 10.6), (1.7, 11.0), (-1.8, 3.6)] { k.ball(x, y, -1.85, 0.26, 3.0); }
			});
			let q = b.joint(c, p(-4.2, 0.0, -0.6)); b.act(q, Motion::Rock(2.5, 2.0));
			b.man(q, Man { head: "moonman", hat: "soldier", coat: 0x5A6AC2, legs: 0x3F4A8A, shoe: 0xC9E88A, hold: "spear", wear: "uniform", ..MAN }, 8.0, Y);
		}
		"templedoor" => { exit = raise; b.part("porta del tempio", c, V3::ZERO, |k| { let mut r = Seeded::new(8); for j in to(0.0, 5.0) { for i in to(0.0, 2.0) { k.paint(vary(&mut r, 0xB8AE90, 0.1)).bx(p(i * 3.4 - 1.7, 1.4 + j * 2.8, 1.0), p(3.3, 2.7, 6.0), 0.25, 2.0); } } k.paint(0x8A8068).ell(p(0.0, 7.6, -2.0), p(2.6, 3.2, 0.9), 5.0).shiny(0xE8542E, 0.8).ball(-1.0, 8.4, -2.8, 0.5, 3.0).ball(1.0, 8.4, -2.8, 0.5, 3.0).paint(0x4A4538).bx(p(0.0, 5.9, -2.8), p(2.6, 0.9, 0.3), 0.3, 3.0).paint(0x5DAE3A); for i in to(0.0, 6.0) { let x = r.range(-3.0, 3.0); k.tube(&[p(x, 14.0, -2.1), p(x + 0.4, 11.0, -2.3), p(x - 0.1, 9.0 + i * 0.4, -2.2)], 0.24, 0.1, 5.0); } }); }
		"tiger" => { let q = b.beast(c, "tiger", 0xF39A2B, 12.6, Y); b.part("strisce", q, V3::ZERO, |k| { k.paint(0x2B2430); for i in to(0.0, 6.0) { let x = 1.5 - i * 0.6; let h = 1.16 * sqrt(max(0.05, 1.0 - (x / 2.15) * (x / 2.15))); for z in [-1.0f32, 1.0] { k.tube(&[p(x, 2.66 + h, 0.0), p(x + 0.08, 2.65 + h * 0.75, z * 0.75), p(x - 0.05, 2.65, z * 1.08 * h / 1.16)], 0.13, 0.05, 5.0); } } }); }
		"jailer" => { b.man(c, Man { head: "blackbeard", hat: "soldier", coat: 0x4A5A7A, legs: 0x2B2836, hold: "pike", wear: "uniform", ..MAN }, 11.0, Y); }
		"tollgate" => { exit = |_, _, _, _, _| {}; b.part("casello", c, V3::ZERO, |k| { k.paint(0xF4E9DA).bx(p(0.0, 5.0, 5.0), p(5.0, 10.0, 4.0), 0.15, 2.0).paint(0x8A3B3B).att(p(0.0, 10.0, 5.0), Q::rot_y(45.0)).cone(V3::ZERO, p(0.0, 3.6, 0.0), 4.4, 0.1, 4.0).origin().shiny(0x8FC3FF, 0.8).bx(p(0.0, 6.0, 2.95), p(2.2, 2.2, 0.2), 0.1, 2.0).paint(0x3B3546).bx(p(0.0, 2.0, 0.0), p(1.4, 4.0, 1.4), 0.15, 2.0); }); let a = b.part("sbarra", c, p(0.0, 3.4, -0.8), |k| { for i in to(0.0, 7.0) { k.shiny(if i % 2.0 == 0.0 { 0xE23B3B } else { 0xFFFFFF }, 0.4).cone(p(0.0, i * 1.5, 0.0), p(0.0, i * 1.5 + 1.5, 0.0), 0.42, 0.42, 9.0); } k.ball(0.0, 10.6, 0.0, 0.6, 3.0); }); b.act(a, Motion::Own(|n, k, w, i, _| n[k].rot = Q::rot_z(75.0 * opening(w, i)))); }
		"weasels" => for (x, z, s, h) in [(0.0, -1.4, 9.0, "club"), (1.4, 2.0, 10.0, "sabre"), (-0.6, 5.0, 11.0, "pike")] { let q = b.joint(c, p(x, 0.0, z)); b.act(q, Motion::Rock(4.0, 3.0 + x)); b.man(q, Man { head: "weasel", hat: "bandana", coat: 0x7A3B4A, legs: 0xA8662F, hold: h, wear: "stripes", ..MAN }, s, Y); },
		"whitecat" => {
			b.turn(c, Q::rot_y(140.0));
			b.part("gatta bianca", c, V3::ZERO, |k| { k.paint(0xFBFBFF).lathe(&[v(0.0, 0.1), v(2.9, 0.3), v(3.1, 1.8), v(2.2, 5.0), v(1.5, 7.2), v(0.0, 8.0)], 22.0); for z in [-1.0f32, 1.0] { k.limb(p(1.4, 4.6, z * 0.9), p(2.4, 0.6, z * 0.9), 0.8, 0.62, 9.0).ell(p(2.7, 0.45, z * 0.9), p(0.95, 0.5, 0.7), 3.0); } k.shiny(0xE23B6B, 0.4).lathe(&[v(1.55, 7.0), v(1.75, 7.2), v(1.5, 7.5)], 20.0).shiny(0xF7C52E, 0.9).ball(1.7, 6.9, 0.0, 0.42, 3.0); });
			let h = b.alive("testa whitecat", c, p(0.4, 9.2, 0.0), |k| toys::head(k, "whitecat")); b.size(h, 1.9).act(h, Motion::Rock(4.0, 1.5));
			let t = b.part("coda della gatta", c, p(-2.4, 1.0, 0.0), |k| { k.paint(0xFBFBFF).tube(&[V3::ZERO, p(-1.6, 0.6, 0.0), p(-2.4, 2.4, 0.0), p(-1.8, 4.0, 0.0)], 0.6, 0.35, 9.0); }); b.act(t, Motion::Rock(20.0, 3.4));
		}
		"scarecrow" => {
			b.part("spaventapasseri", c, V3::ZERO, |k| { k.paint(0x9A7048).rod(p(0.0, 0.0, 0.0), p(0.0, 11.0, 0.0), 0.4, 8.0).rod(p(-3.6, 7.6, 0.0), p(3.6, 7.6, 0.0), 0.3, 8.0).paint(0xC9AE7A).lathe(&[v(0.0, 3.0), v(1.9, 3.2), v(1.5, 7.6), v(0.6, 8.6), v(0.0, 8.7)], 14.0).paint(0xE0B040); for s in [-1.0f32, 1.0] { for i in to(0.0, 5.0) { k.cone(p(s * 3.4, 7.6, 0.0), p(s * 4.8, 7.6 + (i - 2.0) * 0.4, (i - 2.0) * 0.2), 0.16, 0.02, 4.0); } k.shiny(0x7A4A28, 0.4).bx(p(s * 1.0, 0.4, -1.6), p(1.1, 0.7, 2.0), 0.3, 3.0); } });
			let h = b.alive("testa straw", c, p(0.0, 10.6, 0.0), |k| toys::head(k, "straw")); b.size(h, 1.7).turn(h, Q::rot_y(130.0)).act(h, Motion::Rock(6.0, 2.0));
			let q = b.part("cappello straw", h, V3::ZERO, |k| toys::hat(k, "straw")); let _ = q;
		}
		"squid" => {
			let q = b.joint(c, p(0.0, 11.5, 0.6)); b.act(q, Motion::Bob(0.5, 1.8));
			b.part("calamaro", q, V3::ZERO, |k| { k.shiny(0xD8506B, 0.7).ell(V3::ZERO, p(3.4, 3.2, 3.0), 6.0).cone(p(0.0, 2.0, 0.0), p(0.0, 7.6, 0.0), 2.8, 0.2, 16.0).cone(p(-0.4, 5.0, 0.0), p(-3.4, 5.8, 0.0), 1.0, 0.05, 6.0).cone(p(0.4, 5.0, 0.0), p(3.4, 5.8, 0.0), 1.0, 0.05, 6.0); for s in [-1.0f32, 1.0] { k.shiny(0xFFE64A, 0.8).ell(p(s * 1.4 - 0.4, 0.3, -2.6), p(0.95, 1.0, 0.5), 4.0).paint(0x23273A).ell(p(s * 1.4 - 0.4, 0.3, -3.05), p(0.3, 0.7, 0.2), 3.0).paint(0xFFFFFF).ball(s * 1.4 - 0.6, 0.75, -3.1, 0.14, 2.0).shiny(0xA8344E, 0.6).tube(&[p(s * 1.4 - 0.4 - s * 0.95, 0.95, -2.75), p(s * 1.4 - 0.4, 1.45, -2.75), p(s * 1.4 - 0.4 + s * 0.95, 1.5, -2.2)], 0.26, 0.14, 6.0); } let mut r = Seeded::new(5); for _ in 0..22 { let (a, y) = (r.range(-1.2, 1.2) - PI / 2.0, r.range(1.8, 6.6)); let q = if y < 2.4 { 2.75 } else { 2.8 - (y - 2.0) * 0.46 }; let s = r.range(0.14, 0.36); k.shiny(if r.unit() > 0.4 { 0xA8344E } else { 0xF7909E }, 0.6).ell(p(q * cos(a), y, q * sin(a)), p(s, s, s * 0.6), 2.0); } });
			for i in 0..8 {
				let f = i as f32 - 3.5; let s = sign(f); let knee = p(f * 0.7 + s * 0.3, -4.6, 0.0); let own = i as f32 * 0.8;
				let a = b.part(&format!("braccio di calamaro {i}"), c, p(f * 0.75, 9.6, if i % 2 == 0 { -1.2 } else { 1.6 }), |k| { k.shiny(0xD8506B, 0.7).tube(&[V3::ZERO, p(f * 0.45, -2.4, 0.0), knee], 0.75, 0.46, 10.0).paint(0xF7B0BE); for j in to(1.0, 4.0) { k.ell(p(f * 0.16 * j, -1.25 * j, -0.66 + j * 0.06), p(0.21, 0.21, 0.12), 2.0); } });
				let q = b.part(&format!("punta di calamaro {i}"), a, knee, |k| { k.shiny(0xD8506B, 0.7).tube(&[V3::ZERO, p(s * 0.5, -1.7, 0.0), p(-s * 0.1, -3.5, 0.0), p(s * 0.9, -4.6, 0.0)], 0.46, 0.14, 10.0).paint(0xF7B0BE); for j in to(0.0, 4.0) { k.ell(p(s * [0.15, 0.45, 0.35, 0.0][j as usize], -0.5 - j * 0.95, -0.4 + j * 0.05), p(0.17 - j * 0.02, 0.17 - j * 0.02, 0.1), 2.0); } });
				b.act(a, Motion::Sway(6.0, 2.0, own)).act(q, Motion::Sway(17.0, 2.0, own - 1.1));
			}
		}
		"rats" => for (i, (x, y, z)) in [(-1.6, 0.0, -1.6), (1.6, 0.0, -1.2), (0.0, 0.0, 2.0), (-0.9, 4.4, 0.0), (1.2, 4.4, 1.0), (0.1, 8.4, 0.4)].into_iter().enumerate() { let q = b.joint(c, p(x, y, z)); b.act(q, Motion::Rock(6.0, 3.0 + i as f32 * 0.4)); b.man(q, Man { head: "blackrat", hat: if i == 5 { "crown" } else { "" }, coat: 0x3A3743, legs: 0x3A3743, shoe: 0xB8909A, ..MAN }, 5.4, Y); },
		"dragon" => {
			b.turn(c, Q::rot_y(158.0));
			b.part("drago", c, V3::ZERO, |k| {
				k.shiny(0x4FB87A, 0.6).ell(p(-1.6, 3.6, 0.0), p(4.2, 3.4, 2.8), 6.0).tube(&[p(0.8, 5.0, 0.0), p(2.4, 7.6, 0.0), p(1.8, 10.0, 0.0), p(2.6, 11.6, 0.0)], 1.9, 1.2, 12.0).tube(&[p(-5.0, 2.8, 0.0), p(-7.6, 1.4, 1.0), p(-9.6, 2.0, 2.4), p(-10.6, 4.0, 3.0)], 1.7, 0.3, 10.0).paint(0xF7E9A0).ell(p(-0.9, 3.0, 0.0), p(3.8, 2.7, 2.3), 5.0).shiny(0x4FB87A, 0.6);
				for z in [-1.0f32, 1.0] { k.limb(p(0.8, 2.4, z * 2.0), p(1.6, 0.4, z * 2.3), 1.0, 0.7, 8.0).limb(p(-3.4, 2.2, z * 2.0), p(-3.0, 0.4, z * 2.4), 1.1, 0.8, 8.0); }
				k.paint(0xF2872E); for i in to(0.0, 9.0) { let a = i / 8.0; let q = if a < 0.5 { p(0.6 + a * 2.4, 11.6 - a * 7.0, 0.0) } else { p(0.6 - (a - 0.5) * 11.0, 8.0 - (a - 0.5) * 6.0, 0.0) }; k.cone(q, q + p(-0.7, 1.5, 0.0), 0.7, 0.05, 5.0); }
			});
			let h = b.part("testa di drago", c, p(3.0, 12.4, 0.0), |k| { k.shiny(0x4FB87A, 0.6).ell(V3::ZERO, p(1.9, 1.5, 1.5), 5.0).limb(p(1.0, -0.2, 0.0), p(3.6, -0.5, 0.0), 1.1, 0.85, 10.0).paint(0x23273A).ball(4.2, 0.1, -0.4, 0.2, 2.0).ball(4.2, 0.1, 0.4, 0.2, 2.0).paint(0xF7E9A0); for z in [-1.0f32, 1.0] { k.cone(p(-0.6, 1.1, z * 0.7), p(-1.9, 3.0, z * 1.2), 0.4, 0.04, 7.0); } for z in [-1.0f32, 1.0] { k.shiny(0x3A9A62, 0.5).tube(&[p(0.7, 1.55, z * 0.9), p(1.5, 1.75, z * 0.95), p(2.0, 1.3, z * 0.8)], 0.28, 0.12, 6.0).paint(0xF2A24A); for i in to(0.0, 3.0) { k.cone(p(-0.8, 0.3 - i * 0.45, z * 1.3), p(-2.2 + i * 0.3, 0.9 - i * 0.8, z * 2.2), 0.32, 0.03, 5.0); } k.paint(0xFFFFFF); for i in to(0.0, 5.0) { k.cone(p(1.7 + i * 0.5, -0.85, z * (0.98 - i * 0.05)), p(1.7 + i * 0.5, -1.45, z * (1.0 - i * 0.05)), 0.16, 0.01, 5.0); } k.shiny(0x3A9A62, 0.6); for i in to(0.0, 3.0) { k.ell(p(1.9 + i * 0.6, 0.62 - i * 0.12, z * 0.3), p(0.24, 0.12, 0.2), 2.0); } } k.paint(0x2F7A4E).tube(&[p(1.5, -0.9, -1.0), p(3.6, -0.85, -0.82), p(4.3, -0.75, 0.0), p(3.6, -0.85, 0.82), p(1.5, -0.9, 1.0)], 0.09, 0.09, 5.0).shiny(0x4FB87A, 0.6); toys::eyes(k, 1.3, 1.0, 0.8, 0.55); }); b.act(h, Motion::Rock(6.0, 1.8));
			for z in [-1.0f32, 1.0] { let a = b.part(&format!("ala di drago {z}"), c, p(-1.4, 6.0, z * 1.4), |k| { k.paint(0xF2A24A).at(-0.8, 1.6, z * 2.2, z * -30.0, 0.0, 0.0).ell(V3::ZERO, p(2.3, 0.2, 3.0), 5.0).origin().paint(0xC9742A); for q in [-1.6f32, -0.2, 1.0] { k.tube(&[p(-0.3, 1.6, z * 2.2), p(-0.8 + q * 0.6, 1.9, z * 3.4), p(-0.8 + q * 1.3, 2.0, z * 4.6)], 0.17, 0.06, 5.0); } k.shiny(0x4FB87A, 0.6).limb(V3::ZERO, p(-0.4, 3.0, z * 4.4), 0.35, 0.15, 7.0); }); b.act(a, Motion::Flap(14.0, 0.7, z)); }
		}
		"trough" => { b.part("mangiatoia", c, V3::ZERO, |k| { k.paint(0xA9764C).bx(p(0.0, 1.5, 0.0), p(5.0, 1.6, 2.6), 0.15, 2.0).paint(0x5E3A1C).bx(p(0.0, 2.3, 0.0), p(4.4, 0.2, 2.0), 0.05, 1.0).paint(0x8A5A30); for x in [-1.8f32, 1.8] { k.bx(p(x, 0.5, 0.0), p(0.5, 1.0, 2.8), 0.08, 2.0); } }); exit = |_, _, _, _, _| {}; }
		"powderkeg" => { b.part("barile vuoto", c, p(0.0, 2.0, 0.0), props::barrel); exit = |_, _, _, _, _| {}; }
		_ => return false,
	}
	b.part_if(&format!("dettagli del varco {name}"), c, |k| detail::gate(k, name));
	b.act(c, Motion::Own(exit));
	true
}

/// Un pezzo di minigioco.
fn panel(b: &mut Maker, name: &str, i: i32) {
	match name {
		"rose" => {
			b.part("rosaio", ROOT, V3::ZERO, |k| { let mut r = Seeded::new(5); for a in to(0.0, 14.0) { let q = a * 2.4; k.paint(vary(&mut r, 0x3F9A4A, 0.18)).ball(1.7 * cos(q) * r.range(0.4, 1.0), r.range(0.8, 3.4), 1.6 + 1.0 * sin(q), 1.0, 2.0); } k.rod(p(0.0, 2.5, 0.6), p(0.0, 5.6, 0.4), 0.2, 6.0); });
			for red in [false, true] {
				let q = b.part(if red { "rosa rossa" } else { "rosa bianca" }, ROOT, p(0.0, 6.2, 0.2), |k| { let c = if red { 0xE2263B } else { 0xFFFFFF }; for a in to(0.0, 6.0) { let q = a * PI / 3.0; k.shiny(c, 0.3).ell(p(0.85 * cos(q), 0.85 * sin(q), 0.0), p(0.85, 0.85, 0.55), 4.0); } k.paint(if red { 0xB5152A } else { 0xE8E0EC }).ball(0.0, 0.0, -0.35, 0.7, 4.0).tube(&[p(-0.3, 0.0, -1.0), p(0.0, 0.3, -1.02), p(0.3, 0.0, -1.0), p(0.0, -0.25, -1.0)], 0.1, 0.06, 5.0); });
				b.act(q, Motion::Own(if red { |n, k, w, i, _| n[k].on = rose_red(w, i) } else { |n, k, w, i, _| n[k].on = !rose_red(w, i) }));
			}
		}
		"jug" => { // un barile con l'indicatore: una luce per ogni gallone
			let max = if i == 0 { JUGS.0 } else { JUGS.1 };
			let (r, h) = if i == 0 { (2.9, 8.4) } else { (2.3, 5.4) };
			b.part(&format!("brocca {i}"), ROOT, V3::ZERO, |k| {
				k.shiny(0xD9E8F2, 0.8).lathe(&[v(0.0, 0.0), v(r * 0.72, 0.0), v(r * 0.95, h * 0.2), v(r, h * 0.55), v(r * 0.78, h * 0.86), v(r * 0.86, h), v(r * 0.7, h), v(0.0, h - 0.5)], 26.0).shiny(0x3F8FE0, 0.6);
				for y in [0.12, 0.9] { let q = r * if y > 0.5 { 0.84 } else { 0.9 }; k.lathe(&[v(q - 0.1, h * y - 0.15), v(q + 0.1, h * y), v(q - 0.1, h * y + 0.15)], 26.0); }
				k.tube(&[p(r * 0.8, h * 0.84, 0.0), p(r + 1.3, h * 0.72, 0.0), p(r + 1.2, h * 0.4, 0.0), p(r * 0.96, h * 0.32, 0.0)], 0.3, 0.3, 8.0);
				k.paint(0x4A5A7A).bx(p(0.0, h * 0.5, -r - 0.02), p(1.5, max as f32 * 1.12 + 0.5, 0.3), 0.14, 2.0);
			});
			for n in 0..max { for full in [false, true] {
				let at = p(0.0, h * 0.5 + (n as f32 - (max - 1) as f32 / 2.0) * 1.12, -r - 0.3);
				let q = if full { b.glow("gallone pieno", ROOT, at, |k| { k.paint(0x4FD0FF).ell(V3::ZERO, p(0.46, 0.46, 0.2), 4.0); }) } else { b.part("gallone vuoto", ROOT, at, |k| { k.paint(0x23304A).ell(V3::ZERO, p(0.42, 0.42, 0.1), 4.0); }) };
				// il gallone è scritto nella grandezza, che per il resto non cambia nulla
				b.m.nodes[q].scale.z = 1.0 + n as f32 * 0.01;
				b.act(q, Motion::Own(if full { |n, k, w, i, _| n[k].on = has_gallon(w, i, n[k].scale.z) } else { |n, k, w, i, _| n[k].on = !has_gallon(w, i, n[k].scale.z) }));
			} }
		}
		"pour" => { // una pompa con la freccia
			let s = if i == 2 { 1.0 } else { -1.0f32 };
			b.part(&format!("pompa {i}"), ROOT, V3::ZERO, |k| {
				k.shiny(0xC98A3A, 0.7).lathe(&[v(0.0, 0.0), v(1.5, 0.0), v(1.3, 0.7), v(0.75, 1.0), v(0.75, 4.2), v(1.05, 4.5), v(0.0, 5.0)], 18.0).tube(&[p(0.0, 3.4, 0.0), p(s * 1.8, 3.6, 0.0), p(s * 2.4, 2.6, 0.0)], 0.42, 0.36, 9.0);
				k.paint(0xFFF6DE).bx(p(0.0, 7.4, 0.4), p(4.4, 2.8, 0.4), 0.2, 2.0).paint(0x7A5230).bx(p(0.0, 5.6, 0.6), p(0.4, 2.0, 0.4), 0.05, 1.0);
				k.paint(0x2F86D6).bx(p(-s * 0.5, 7.4, 0.15), p(2.0, 0.7, 0.2), 0.05, 1.0).cone(p(s * 0.4, 7.4, 0.12), p(s * 1.7, 7.4, 0.12), 0.95, 0.03, 4.0);
			});
			let q = b.part("leva della pompa", ROOT, p(0.0, 4.6, -0.3), |k| { k.shiny(0xE23B3B, 0.6).rod(V3::ZERO, p(-s * 2.6, 0.8, 0.0), 0.2, 7.0).ball(-s * 2.7, 0.85, 0.0, 0.42, 4.0); });
			b.act(q, Motion::Rock(5.0, 1.6));
		}
		"carrot" => {
			b.part("buco della carota", ROOT, V3::ZERO, |k| { k.paint(0x5E3A22).ell(p(0.0, 0.1, 0.4), p(2.2, 0.5, 1.4), 5.0).paint(0x3A2416).ell(p(0.0, 0.45, 0.2), p(1.0, 0.2, 0.7), 4.0); });
			let q = b.part("carota da cogliere", ROOT, V3::ZERO, |k| {
				k.shiny(0xF2872E, 0.4).cone(p(0.0, 2.4, 0.2), p(0.0, 0.0, 0.2), 0.95, 0.6, 14.0).ell(p(0.0, 2.4, 0.2), p(0.95, 0.4, 0.95), 4.0).paint(0xD8691E); for y in [0.9, 1.5, 2.05] { k.rod(p(-0.6, y, -0.55), p(0.2, y + 0.05, -0.7), 0.05, 4.0); }
				let mut r = Seeded::new(4); for a in to(0.0, 9.0) { let e = a * 0.7; k.paint(vary(&mut r, 0x5DBB4A, 0.2)).tube(&[p(0.0, 2.6, 0.2), p(cos(e) * 0.7, 4.4, 0.2 + sin(e) * 0.5), p(cos(e) * (1.3 + 0.5 * r.unit()), 5.6 + r.unit(), 0.2 + sin(e))], 0.2, 0.08, 5.0); }
			});
			b.act(q, Motion::Own(|n, k, w, i, t| { n[k].on = w.d.vars[SOLVED] == 0 && w.d.vars[A] >> index(w, i) & 1 == 0; n[k].rot = Q::rot_z(4.0 * (t * 2.6 + index(w, i) as f32).sin()); }));
		}
		"cup" => {
			b.part("tavolino", ROOT, V3::ZERO, |k| { k.paint(0x7A2A5A).lathe(&[v(0.0, 0.0), v(3.0, 0.0), v(2.7, 0.9), v(0.0, 0.95)], 24.0).shiny(0xF7D04A, 0.7).lathe(&[v(2.75, 0.75), v(2.9, 0.85), v(2.75, 1.0), v(0.0, 1.0)], 24.0); });
			let coin = b.part("moneta sotto", ROOT, p(0.0, 2.4, 0.4), |k| props::coin(k));
			b.size(coin, 0.7).act(coin, Motion::Own(|n, k, w, i, _| { let c = cup(w, i); n[k].on = c == cups_coin(&w.d) && cup_lift(&w.d, c) > 0.0; let (s, z) = cups_at(&w.d)[c]; n[k].pos = p((s - c as f32) * 14.0, 2.4, 0.4 + z * 2.6); }));
			let q = b.part(&format!("bicchiere {i}"), ROOT, p(0.0, 1.0, 0.4), |k| { k.shiny([0xE23B3B, 0x3F6FB5, 0x3FA95A][i as usize % 3], 0.7).lathe(&[v(2.1, 0.0), v(2.25, 0.1), v(2.2, 0.5), v(1.5, 3.8), v(0.0, 3.9)], 24.0).shiny(0xF7D04A, 0.7).lathe(&[v(2.02, 1.3), v(2.08, 1.5), v(1.92, 1.9)], 24.0); });
			b.act(q, Motion::Own(|n, k, w, i, _| { let c = cup(w, i); let (s, z) = cups_at(&w.d)[c]; n[k].pos = p((s - c as f32) * 14.0, 1.0 + 4.6 * cup_lift(&w.d, c), 0.4 + z * 2.6); }));
		}
		_ => {
			let c = [0xE23B3B, 0xF7C52E, 0x3FA95A, 0x3F7FD8][i as usize % 4];
			let q = b.part(&format!("tamburo {i}"), ROOT, V3::ZERO, |k| { k.paint(c).lathe(&[v(0.0, 0.0), v(1.5, 0.0), v(1.7, 1.2), v(2.5, 4.0), v(2.4, 4.3)], 22.0).paint(0xFFF1DE).lathe(&[v(2.4, 4.2), v(2.1, 4.45), v(0.0, 4.5)], 22.0).paint(0x5E3A1C).lathe(&[v(2.45, 3.6), v(2.62, 3.9), v(2.5, 4.3)], 22.0); for a in to(0.0, 10.0) { let q = a * PI / 5.0; k.rod(p(2.5 * cos(q), 3.8, 2.5 * sin(q)), p(1.7 * cos(q + 0.3), 1.0, 1.7 * sin(q + 0.3)), 0.08, 4.0); } });
			b.act(q, Motion::Own(|n, k, w, i, _| { let on = lit(w, i); n[k].scale = V3::all(if on { 1.14 } else { 1.0 }); }));
			let g = b.glow(&format!("nota {i}"), ROOT, p(0.0, 6.6, -0.6), |k| { k.paint(c).ball(-0.5, -0.6, 0.0, 0.8, 4.0).rod(p(0.15, -0.5, 0.0), p(0.15, 2.0, 0.0), 0.18, 6.0).limb(p(0.15, 1.9, 0.0), p(1.3, 1.0, 0.0), 0.3, 0.14, 6.0); });
			b.act(g, Motion::Own(|n, k, w, i, _| n[k].on = lit(w, i)));
		}
	}
}
fn has_gallon(w: &World, i: usize, mark: f32) -> bool { ((mark - 1.0) * 100.0).round() as i32 + 1 <= w.d.vars[if index(w, i) == 0 { A } else { B }] }
/// L'oggetto essenziale: gira su un piedistallo, e finché il minigioco non è vinto sta in gabbia, con una luce per ogni passo da fare.
fn prize(b: &mut Maker, item: i32, caged: bool, steps: i32) {
	fn seen(w: &World, i: usize) -> bool { w.o[i].spr.as_ref().is_some_and(|s| s.on) }
	fn shut(w: &World, i: usize) -> bool { seen(w, i) && w.d.vars[SOLVED] == 0 }
	b.part("piedistallo", ROOT, V3::ZERO, |k| { k.shiny(0xF7D04A, 0.8).lathe(&[v(0.0, 0.0), v(2.9, 0.0), v(2.9, 0.35), v(2.3, 0.6), v(2.3, 0.95), v(2.6, 1.15), v(0.0, 1.2)], 26.0).paint(0x8A5BC2).lathe(&[v(2.32, 0.55), v(2.42, 0.78), v(2.32, 1.0)], 26.0); });
	let c = b.joint(ROOT, p(0.0, 4.3, 0.0));
	b.act(c, Motion::Own(|n, k, w, i, t| { n[k].on = seen(w, i); n[k].pos.y = 4.3 + 0.3 * (t * 2.2).sin(); n[k].rot = Q::rot_y(38.0 * (t * 1.3).sin()); n[k].scale = V3::all(if shut(w, i) { 0.92 } else { 1.25 }); }));
	b.part(&format!("oggetto {item}"), c, V3::ZERO, |k| toys::item(k, item));
	let g = b.joint(ROOT, p(0.0, 4.4, 2.2));
	b.act(g, Motion::Own(if caged { |n, k, w, i, t| { n[k].on = seen(w, i) && !shut(w, i); n[k].rot = Q::rot_z(t * 40.0); } } else { |n, k, w, i, t| { n[k].on = seen(w, i); n[k].rot = Q::rot_z(t * 40.0); } }));
	for i in 0..8 { let a = i as f32 * PI / 4.0; b.glow(&format!("raggio {}", i % 2), g, p(3.7 * a.cos(), 3.7 * a.sin(), 0.0), |k| props::star(k.paint(if i % 2 == 0 { 0xFFF3A0 } else { 0xFFFFFF }), if i % 2 == 0 { 0.8 } else { 0.5 }, 0.2)); }
	if !caged { return; }
	let q = b.part("gabbia", ROOT, V3::ZERO, |k| {
		k.shiny(0xD9A83A, 0.9);
		for i in to(0.0, 12.0) { let a = i * PI / 6.0; let (x, z) = (cos(a), sin(a)); k.tube(&[p(2.3 * x, 1.1, 2.3 * z), p(2.4 * x, 5.4, 2.4 * z), p(1.7 * x, 7.0, 1.7 * z), p(0.0, 7.8, 0.0)], 0.13, 0.13, 6.0); }
		for y in [1.3f32, 5.4] { let m: Vec<V3> = to(0.0, 25.0).map(|i| { let a = i * PI / 12.0; p(2.42 * cos(a), y, 2.42 * sin(a)) }).collect(); k.tube(&m, 0.16, 0.16, 6.0); }
		k.ball(0.0, 8.1, 0.0, 0.42, 4.0).paint(0x4A4654).bx(p(0.0, 3.2, -2.5), p(1.3, 1.4, 0.5), 0.15, 2.0).shiny(0xF7D04A, 0.8).tube(&[p(-0.4, 3.8, -2.5), p(-0.35, 4.6, -2.5), p(0.35, 4.6, -2.5), p(0.4, 3.8, -2.5)], 0.12, 0.12, 6.0);
	});
	b.act(q, Motion::Own(|n, k, w, i, _| n[k].on = shut(w, i)));
	for s in 0..steps { for on in [false, true] {
		let at = p((s as f32 - (steps - 1) as f32 / 2.0) * 1.15, 9.6, -0.4);
		let q = if on { b.glow("passo fatto", ROOT, at, |k| { k.paint(0x8CFF6A).ball(0.0, 0.0, 0.0, 0.46, 4.0); }) } else { b.part("passo da fare", ROOT, at, |k| { k.paint(0x4A4654).ball(0.0, 0.0, 0.0, 0.42, 4.0); }) };
		b.m.nodes[q].scale.z = 1.0 + s as f32 * 0.01;
		b.act(q, Motion::Own(if on { |n, k, w, i, _| n[k].on = shut(w, i) && progress(&w.d).0 > mark(n[k].scale.z) } else { |n, k, w, i, _| n[k].on = shut(w, i) && progress(&w.d).0 <= mark(n[k].scale.z) }));
	} }
}
fn mark(z: f32) -> i32 { ((z - 1.0) * 100.0).round() as i32 }
/// Quello che si acchiappa: Trilli e le stelle cadenti.
fn toy(b: &mut Maker, name: &str) {
	fn seen(w: &World, i: usize) -> bool { w.o[i].spr.as_ref().is_some_and(|s| s.on) }
	let c = b.joint(ROOT, V3::ZERO);
	b.act(c, Motion::Own(|n, k, w, i, _| n[k].on = seen(w, i)));
	if name == "fairy" {
		let f = b.joint(c, p(0.0, -1.9, 0.0));
		b.man(f, Man { head: "queen", coat: 0x8CE06A, legs: SKIN, shoe: 0x5DBB4A, skirt: true, hold: "wand", ..MAN }, 4.2, 30.0);
		for s in [-1.0f32, 1.0] {
			let q = b.glow(&format!("ala di Trilli {s}"), c, p(-0.25, 0.5, 0.4), |k| { k.paint(0xDFF8FF).ell(p(-1.0, 0.9 * s.max(0.3), 0.3), p(1.15, 0.55, 0.08), 5.0).ell(p(-0.8, -0.35, 0.3), p(0.8, 0.4, 0.08), 4.0); });
			b.act(q, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_y(34.0 * (t * 34.0 + k as f32).sin())));
		}
		let g = b.joint(c, p(0.0, 0.0, 1.0));
		b.act(g, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_z(-t * 80.0)));
		for i in 0..6 { let a = i as f32 * PI / 3.0; b.glow("polverina", g, p(2.5 * a.cos(), 2.5 * a.sin(), 0.0), |k| props::star(k.paint(0xFFE86B), 0.5, 0.2)); }
	} else {
		let q = b.glow("stella cadente", c, V3::ZERO, |k| props::star(k.paint(0xFFE86B), 2.0, 0.6));
		b.act(q, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_z(24.0 * (t * 3.0).sin())));
		for i in 0..4 { let y = 2.6 + i as f32 * 1.7; b.glow(&format!("scia {i}"), c, p(if i % 2 == 0 { 0.3 } else { -0.3 }, y, 0.6), |k| props::star(k.paint([0xFFF3A0, 0xFFFFFF, 0xF7B8D8, 0xBFE9FF][i]), 0.95 - i as f32 * 0.18, 0.2)); }
	}
}
/// Il piano inclinato di una rampa, lungo w: assi robuste con un bordo del colore del quadro.
fn slab(k: &mut MeshKit, n: usize, w: f32) {
	let l = look(n);
	let mut r = Seeded::new(n as i32 + w as i32);
	let half = w / 2.0;
	let m = max(3.0, round(w / 1.7));
	let plank = match n { 3 => 0xF7CB3A, 9 => 0xEAF4FC, 80 => 0xE8C79A, 82 => 0xC9CCDC, 10 => 0xF7B8D8, 5 => 0xA8784A, _ => 0xC9955A };
	for i in to(0.0, m) { k.paint(vary(&mut r, plank, 0.09)).bx(p((i + 0.5) * w / m - half, -0.35, 1.5), p(w / m - 0.1, 0.7, 8.4), 0.14, 2.0); }
	for z in [-3.0f32, 6.0] { k.shiny(l.leaf, 0.4).bx(p(0.0, -0.7, z), p(w, 1.5, 0.5), 0.2, 2.0); }
	k.shiny(l.frame, 0.6); for i in to(0.0, round(w / 5.0) + 1.0) { k.ball(-half + 0.7 + i * (w - 1.4) / round(w / 5.0), -0.7, -3.3, 0.3, 3.0); }
}
fn index(w: &World, i: usize) -> i32 { if let Kind::Panel(k, _) = w.o[i].kind { k } else { 0 } }
fn rose_red(w: &World, i: usize) -> bool { w.d.vars[A] >> index(w, i) & 1 == 1 }
fn cup(w: &World, i: usize) -> usize { index(w, i).clamp(0, 2) as usize }
fn lit(w: &World, i: usize) -> bool { w.d.vars[SOLVED] == 0 && echo_light(&w.d) == Some(Some(index(w, i))) }

/// Piattaforme mobili: il piano d'appoggio è a quota 1.
fn lift(b: &mut Maker, name: &str, w: f32) -> bool {
	let half = w / 2.0;
	let c = b.joint(ROOT, V3::ZERO);
	b.act(c, Motion::Rock(0.8, 2.0));
	let boat = |k: &mut MeshKit, c: i32, inside: i32| { k.paint(c).bx(p(0.0, -0.2, 1.0), p(w - 1.6, 2.3, 7.4), 1.0, 4.0).ell(p(half - 1.5, -0.35, 1.0), p(2.8, 1.2, 3.7), 7.0).ell(p(-half + 1.5, -0.35, 1.0), p(2.3, 1.2, 3.7), 7.0).tube(&[p(half + 0.5, -0.9, 1.0), p(half + 1.2, -0.1, 1.0), p(half + 1.5, 1.0, 1.0), p(half + 1.3, 1.9, 1.0)], 0.45, 0.26, 9.0).paint(inside).bx(p(0.0, 0.82, 1.0), p(w - 1.0, 0.36, 6.4), 0.12, 2.0); };
	match name {
		"saucer" => { b.part("piattino", c, p(0.0, 0.0, 1.0), |k| { k.shiny(0xF6F0FF, 0.8).lathe(&[v(0.0, -1.0), v(2.2, -1.0), v(5.0, 0.6), v(5.2, 1.0), v(0.0, 0.98)], 30.0).shiny(0x5E94DB, 0.8).lathe(&[v(4.9, 0.55), v(5.25, 0.85), v(5.1, 1.03), v(4.5, 1.02)], 30.0); }); }
		"rowboat" => { b.part("barca", c, V3::ZERO, |k| { boat(k, 0xE23B3B, 0xC9955A); k.paint(0xFFFFFF).bx(p(0.0, 0.3, -2.75), p(w - 2.0, 0.4, 0.2), 0.08, 2.0).paint(0xC9955A).rod(p(-1.0, 1.4, -2.6), p(2.6, -1.6, -4.0), 0.14, 6.0); }); }
		"boat" => { b.part("barchetta blu", c, V3::ZERO, |k| { boat(k, 0x2F9A5A, 0xD9B07A); k.paint(0xFFFFFF).bx(p(0.0, 0.3, -2.75), p(w - 2.0, 0.4, 0.2), 0.08, 2.0); }); }
		"raft" => { b.part("zattera", c, V3::ZERO, |k| { for i in to(0.0, 6.0) { k.paint(if i % 2.0 == 0.0 { 0xB98652 } else { 0xA57444 }).rod(p(-half, 0.25, -2.6 + i * 1.5), p(half, 0.25, -2.6 + i * 1.5), 0.75, 9.0); } k.paint(0xE8D8B0); for x in [-half + 1.6, half - 1.6] { k.bx(p(x, 0.9, 1.1), p(0.4, 0.3, 9.2), 0.1, 1.0); } }); }
		"log" => { b.part("tronco", c, V3::ZERO, |k| { k.paint(0x8A5A34).rod(p(-half, -0.4, 1.0), p(half, -0.4, 1.0), 1.5, 14.0).paint(0xE0B98A).cone(p(half, -0.4, 1.0), p(half + 0.08, -0.4, 1.0), 1.3, 1.3, 14.0).paint(0x5DAE3A); for i in to(0.0, w) { k.ell(p(i - half + 0.5, 0.82, 1.0 + 0.5 * sin(i * 2.0)), p(0.8, 0.26, 1.2), 2.0); } }); }
		"hotairbasket" => {
			b.part("mongolfiera", c, V3::ZERO, |k| {
				k.paint(0xC98A4A).bx(p(0.0, 0.0, 1.0), p(w, 2.0, 6.0), 0.4, 2.0).paint(0x8A5A30); for i in to(0.0, w) { k.bx(p(i - half + 0.5, 0.0, -2.05), p(0.14, 1.8, 0.12), 0.02, 1.0); }
				k.paint(0xF4EBDD); for x in [-1.0f32, 1.0] { k.rod(p(x * (half - 0.4), 1.0, 3.6), p(x * 3.0, 14.0, 4.0), 0.09, 4.0); }
				let c = [0xE23B3B, 0xF7D04A, 0x3FA95A, 0xFFFFFF];
				k.at(0.0, 0.0, 4.4, 0.0, 0.0, 0.0).lathe_in(&[v(1.4, 13.0), v(4.4, 16.6), v(6.2, 20.6), v(5.8, 24.4), v(3.6, 27.2), v(0.0, 28.2)], 20.0, Some(&|i| ink(c[i as usize % 4], 0.3)), false).origin();
			});
		}
		"walkingbed" => {
			b.part("letto che cammina", c, V3::ZERO, |k| { k.paint(0xFFFFFF).bx(p(0.0, 0.45, 1.0), p(w - 0.4, 1.1, 5.6), 0.35, 3.0).paint(0x6B8BE8).bx(p(1.0, 0.55, 1.0), p(w - 2.8, 1.0, 5.9), 0.35, 3.0).paint(0xA9764C).bx(p(-half, 1.0, 1.0), p(0.5, 3.4, 6.2), 0.2, 2.0).bx(p(0.0, -0.5, 1.0), p(w, 0.9, 6.0), 0.15, 2.0); });
			for (i, (x, z)) in [(-1.0f32, -1.4f32), (1.0, -1.4), (-1.0, 3.4), (1.0, 3.4)].into_iter().enumerate() { let l = b.part("gamba di letto", c, p(x * (half - 1.0), -0.8, z), |k| { k.paint(0xA9764C).tube(&[V3::ZERO, p(0.5, -2.0, 0.0), p(0.0, -4.2, 0.0)], 0.4, 0.28, 7.0).ell(p(0.3, -4.3, 0.0), p(0.7, 0.35, 0.5), 3.0); }); b.act(l, Motion::Step(34.0, i as f32 * PI)); }
		}
		_ => return false,
	}
	b.part_if(&format!("dettagli {name} {w}"), c, |k| detail::lift(k, name, w));
	true
}

fn arrange(b: &mut Maker, name: &str, o: &Obj) -> bool {
	let depth = o.z / o.scale.y.max(0.1) * 0.0;
	let c = b.joint(ROOT, p(0.0, 0.0, depth));
	let mut sway = 0.0;
	macro_rules! d { ($f:expr) => { { let f: fn(&mut MeshKit) = $f; b.part(&format!("arredo {name}"), c, V3::ZERO, f); } } }
	match name {
		"bigmushroom" => d!(|k| { k.paint(0xF7EEDC).limb(p(0.0, 0.0, 0.0), p(0.3, 6.6, 0.0), 1.2, 0.9, 12.0).shiny(0xE23B5A, 0.5).lathe(&[v(0.9, 6.0), v(4.2, 6.0), v(4.0, 7.6), v(2.4, 9.4), v(0.0, 10.0)], 26.0).paint(0xF1DCC2).lathe(&[v(0.0, 6.3), v(4.1, 6.0)], 26.0).paint(0xFFFFFF).ball(-1.6, 8.8, -2.3, 0.6, 3.0).ball(1.4, 9.2, -1.7, 0.5, 3.0).ball(3.0, 7.4, -2.4, 0.55, 3.0).ball(-3.4, 7.3, -1.8, 0.45, 3.0).ball(0.1, 7.6, -3.6, 0.6, 3.0).shiny(0x5BB8E8, 0.5).lathe(&[v(0.0, 0.0), v(0.0, 0.0)], 4.0).at(3.2, 0.0, -0.6, 0.0, 0.0, 0.0).paint(0xF7EEDC).limb(V3::ZERO, p(0.0, 2.4, 0.0), 0.5, 0.4, 9.0).shiny(0x5BB8E8, 0.5).lathe(&[v(0.3, 2.2), v(1.7, 2.2), v(1.3, 3.2), v(0.0, 3.8)], 18.0).origin(); }),
		"fairylamp" => { sway = 2.5; d!(|k| { k.paint(0x4F9A3A).tube(&[p(0.0, 0.0, 0.0), p(0.4, 2.6, 0.0), p(-0.2, 5.2, 0.0), p(-1.4, 5.9, 0.0)], 0.24, 0.12, 7.0).ell(p(0.9, 1.6, 0.0), p(1.0, 0.25, 0.5), 4.0).ell(p(-0.7, 2.6, 0.0), p(0.9, 0.22, 0.5), 4.0).shiny(0xF26AA8, 0.5).lathe(&[v(0.0, 0.0), v(0.1, 0.0)], 8.0); k.at(-1.5, 4.2, 0.0, 0.0, 0.0, 0.0).shiny(0xF7A2D0, 0.5).lathe(&[v(1.25, 0.0), v(0.95, 0.7), v(0.6, 1.5), v(0.0, 1.8)], 16.0).shiny(0xFFF3A0, 0.9).ball(0.0, 0.1, 0.0, 0.55, 4.0); k.origin(); }) }
		"teatable" => d!(|k| { k.paint(0xFFFFFF).lathe(&[v(5.0, 1.8), v(4.6, 4.2), v(0.0, 4.3)], 24.0).paint(0xE88AB0).lathe(&[v(5.05, 1.7), v(5.0, 2.2)], 24.0); for (x, c) in [(-2.8f32, 0x5E94DB), (0.0, 0xE23B6B), (2.6, 0xF7D04A)] { k.at(x, 4.3, -1.0, 0.0, 0.0, 0.0).shiny(c, 0.7).lathe(&[v(0.0, 0.0), v(0.5, 0.0), v(0.95, 1.0), v(0.85, 1.0)], 14.0).tube(&[p(0.9, 0.8, 0.0), p(1.5, 0.6, 0.0), p(0.8, 0.2, 0.0)], 0.12, 0.1, 5.0); } k.at(1.0, 4.3, 1.6, 0.0, 0.0, 0.0).paint(0xF7EEDC).lathe(&[v(1.6, 0.0), v(1.6, 1.0), v(0.0, 1.05)], 18.0).paint(0xFF9FCB).lathe(&[v(1.65, 0.8), v(1.4, 1.2), v(0.0, 1.25)], 18.0).shiny(0xE23B3B, 0.7).ball(0.0, 1.5, 0.0, 0.35, 3.0).origin().paint(0x8A5BC2).bx(p(-7.0, 2.4, 1.0), p(2.6, 0.5, 2.6), 0.15, 2.0).bx(p(-8.2, 4.8, 1.0), p(0.4, 5.0, 2.8), 0.18, 2.0); for x in [-8.0f32, -6.0] { k.rod(p(x, 0.0, 0.0), p(x, 2.3, 0.0), 0.2, 6.0); } }),
		"whiterabbit" => { b.man(c, Man { head: "whiterabbit", coat: 0xE2622E, legs: 0x5A6A8A, hold: "wand", wear: "tails", ..MAN }, 6.6, 140.0); }
		"alice" | "peterpan" | "dorothy" | "pinocchio" | "mowgli" | "peterrabbit" | "nils" | "littlenemo" => {
			let m = match name {
				"alice" => Man { head: "girl", coat: 0x5E94DB, legs: 0xFFFFFF, skirt: true, wear: "apron", ..MAN },
				"peterpan" => Man { head: "boy", hat: "feather", coat: 0x4FA84A, legs: 0x3F8A3F, shoe: 0x8A5A30, hold: "sabre", ..MAN },
				"dorothy" => Man { head: "braids", coat: 0x7AA5E8, legs: 0xFFFFFF, shoe: 0xE2263B, skirt: true, wear: "apron", ..MAN },
				"pinocchio" => Man { head: "wood", hat: "paper", coat: 0xE23B3B, legs: 0x3FA95A, shoe: 0x8A5A30, wear: "ruffs", ..MAN },
				"mowgli" => Man { head: "boy", coat: SKIN, legs: 0xE2622E, shoe: SKIN, hold: "club", wear: "fur", ..MAN },
				"peterrabbit" => Man { head: "rabbit", coat: 0x3F7FD8, legs: 0xC89B6C, shoe: 0x7A4A28, ..MAN },
				"nils" => Man { head: "boy", hat: "gnome", coat: 0xF4F4FA, legs: 0xF7C52E, shoe: 0x7A4A28, ..MAN },
				_ => Man { head: "boy", coat: 0xF7F7FF, legs: SKIN, shoe: SKIN, skirt: true, ..MAN },
			};
			b.friend = true;
			b.man(c, m, 6.8, if name == "nils" { 40.0 } else { 100.0 });
			b.act(c, Motion::Bob(0.12, 2.6));
		}
		"mermaidrock" => d!(|k| { k.paint(0x8A8F9C).ell(p(0.0, 2.0, 0.0), p(5.0, 5.0, 3.0), 3.0).ell(p(3.6, 1.0, 0.0), p(3.0, 3.4, 2.4), 3.0).shiny(0x3FBF9A, 0.8).tube(&[p(0.0, 7.6, -0.6), p(1.4, 7.4, -1.2), p(2.8, 6.0, -1.4), p(3.6, 4.4, -1.4)], 0.95, 0.4, 10.0).cone(p(3.6, 4.6, -1.4), p(5.0, 3.2, -1.4), 0.2, 0.9, 6.0).cone(p(3.6, 4.6, -1.4), p(3.0, 2.8, -1.4), 0.2, 0.9, 6.0).paint(SKIN).limb(p(0.0, 7.8, -0.6), p(-0.2, 10.0, -0.6), 0.85, 0.7, 10.0).limb(p(-0.7, 9.8, -0.9), p(-1.5, 8.0, -1.2), 0.3, 0.25, 6.0).limb(p(0.4, 9.8, -0.9), p(1.4, 8.4, -1.6), 0.3, 0.25, 6.0); k.at(-0.2, 11.6, -0.6, 0.0, 110.0, 0.0); toys::face(k, SKIN); k.paint(0xE2622E).ell(p(-0.4, 0.2, 0.0), p(1.1, 1.2, 1.25), 4.0).tube(&[p(-0.9, 0.0, 0.0), p(-1.3, -2.0, 0.3), p(-0.8, -3.6, 0.4)], 0.7, 0.2, 8.0).origin(); }),
		"palm" => { sway = 2.0; d!(|k| { k.paint(0xA9764C).tube(&[p(0.0, 0.0, 0.0), p(0.6, 5.0, 0.0), p(1.8, 10.0, 0.0), p(3.6, 14.4, 0.0)], 0.95, 0.6, 9.0); for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.paint(if i % 2.0 == 0.0 { 0x4FAE3A } else { 0x6FC24A }).tube(&[p(3.6, 14.6, 0.0), p(3.6 + 2.8 * cos(a), 15.9, 2.4 * sin(a)), p(3.6 + 5.2 * cos(a), 14.8, 4.4 * sin(a)), p(3.6 + 6.6 * cos(a), 12.6, 5.6 * sin(a))], 0.75, 0.12, 6.0); } k.paint(0x7A4A28).ball(3.0, 13.8, -0.7, 0.7, 3.0).ball(4.2, 13.7, -0.5, 0.7, 3.0); }) }
		"mast" => d!(|k| { k.paint(0x8A5A34).rod(p(0.0, 0.0, 0.0), p(0.0, 40.0, 0.0), 0.6, 9.0).rod(p(-10.0, 32.0, 0.0), p(10.0, 32.0, 0.0), 0.4, 7.0).rod(p(-12.0, 15.0, 0.0), p(12.0, 15.0, 0.0), 0.4, 7.0).paint(0xF7EEDC); for i in to(0.0, 7.0) { k.bx(p(0.0, 17.2 + i * 2.1, -0.4 - 1.6 * (i / 6.0 * PI).sin()), p(20.0 - i * 0.4, 2.3, 0.4), 0.1, 2.0); } k.paint(0x23273A).bx(p(3.0, 38.0, 0.0), p(6.0, 3.6, 0.2), 0.05, 2.0).paint(0xFFFFFF).ball(2.8, 38.3, -0.1, 0.8, 3.0).rod(p(1.2, 37.0, -0.1), p(4.6, 38.0, -0.1), 0.16, 5.0).paint(0x7A4A28).bx(p(0.0, 1.6, 0.0), p(30.0, 3.2, 3.0), 0.3, 2.0).shiny(0x2B2D3A, 0.8).rod(p(-8.0, 3.6, -2.0), p(-8.0, 3.8, -4.4), 0.7, 10.0); }),
		"lostboys" => for (x, h, s) in [(-3.2, "fox", 5.6), (0.0, "bear", 6.2), (3.0, "rabbit", 5.2)] { let q = b.joint(c, p(x, 0.0, 0.0)); b.act(q, Motion::Rock(5.0, 3.0 + x * 0.2)); b.man(q, Man { head: h, coat: 0x9A7A52, legs: 0x7A5A3A, wear: "fur", ..MAN }, s, 70.0); },
		"appletree" => d!(|k| { k.paint(0x7A5230).limb(p(0.0, 0.0, 0.0), p(0.0, 7.0, 0.0), 1.7, 1.2, 12.0).tube(&[p(0.0, 6.0, 0.0), p(-3.4, 8.0, 0.0), p(-5.0, 6.8, -0.6)], 0.8, 0.3, 8.0).tube(&[p(0.0, 6.4, 0.0), p(3.6, 9.0, 0.0), p(5.2, 8.2, -0.6)], 0.8, 0.3, 8.0).paint(0x3A2418).ball(-0.6, 4.6, -1.3, 0.35, 2.0).ball(0.6, 4.6, -1.3, 0.35, 2.0).ell(p(0.0, 3.2, -1.4), p(0.7, 0.35, 0.3), 3.0); let mut r = Seeded::new(4); for i in to(0.0, 11.0) { let a = i * 2.4; k.paint(vary(&mut r, 0x5DAE3A, 0.14)).ball(4.0 * cos(a) * r.range(0.3, 1.0), 11.0 + r.range(-1.6, 2.6), 1.4 * sin(a), 2.5, 3.0); } k.shiny(0xE2332E, 0.8); for i in to(0.0, 9.0) { let a = i * 2.1; k.ball(4.2 * cos(a), 10.6 + 2.4 * sin(i * 1.7), -2.2, 0.55, 3.0); } }),
		"poppies" => { sway = 3.0; d!(|k| { let mut r = Seeded::new(6); for i in to(0.0, 16.0) { let (x, z, h) = (i * 0.75 - 6.0, r.range(-1.6, 2.0), r.range(1.6, 3.2)); k.paint(0x4FAE3A).rod(p(x, 0.0, z), p(x + 0.1, h, z), 0.08, 4.0).shiny(0xF23A2E, 0.3).ell(p(x + 0.1, h, z), p(0.75, 0.5, 0.75), 3.0).paint(0x23273A).ball(x + 0.1, h + 0.3, z - 0.3, 0.24, 2.0); } }) }
		"cornfield" => { sway = 1.5; d!(|k| { let mut r = Seeded::new(8); for i in to(0.0, 22.0) { let (x, z, h) = (i * 0.75 - 8.0, r.range(-1.6, 2.4), r.range(5.0, 7.4)); k.paint(vary(&mut r, 0x7CB342, 0.15)).rod(p(x, 0.0, z), p(x, h, z), 0.14, 5.0); for s in [-1.0f32, 1.0] { k.tube(&[p(x, h * 0.4, z), p(x + s * 0.9, h * 0.62, z), p(x + s * 1.5, h * 0.45, z)], 0.22, 0.04, 5.0); } k.shiny(0xFFD02E, 0.3).limb(p(x + 0.25, h * 0.62, z - 0.2), p(x + 0.4, h * 0.82, z - 0.2), 0.3, 0.2, 6.0); } }) }
		"lion" => { let q = b.beast(c, "lion", 0xE8B04A, 8.0, 140.0); let _ = q; }
		"workbench" => d!(|k| { k.paint(0xA9764C).bx(p(0.0, 4.2, 0.0), p(11.0, 0.8, 4.0), 0.1, 2.0); for x in [-4.6f32, 4.6] { k.bx(p(x, 2.0, 0.0), p(0.8, 4.0, 3.4), 0.1, 2.0); } k.paint(0xE8B87A).bx(p(-3.0, 5.4, 0.0), p(1.2, 1.8, 1.0), 0.2, 2.0).ball(-3.0, 7.2, 0.0, 0.8, 4.0).cone(p(-2.8, 7.2, -0.6), p(-1.6, 7.3, -1.8), 0.16, 0.08, 6.0).shiny(0x9AA5B4, 0.7).bx(p(1.0, 4.9, -0.6), p(2.6, 0.5, 0.8), 0.1, 2.0).paint(0xE23B3B).limb(p(2.4, 5.0, -0.6), p(4.4, 5.0, -0.6), 0.28, 0.28, 7.0); for i in to(0.0, 5.0) { k.paint(0xF1DCC2).ell(p(i * 1.4 - 3.0, 0.2, -2.4), p(0.5, 0.16, 0.3), 2.0); } }),
		"puppettheatre" => d!(|k| { k.paint(0x7A2A5A).bx(p(0.0, 5.0, 1.0), p(12.0, 10.0, 3.0), 0.2, 2.0).paint(0x2B2140).bx(p(0.0, 6.2, -0.6), p(8.4, 5.4, 0.3), 0.1, 2.0).shiny(0xE23B3B, 0.2); for s in [-1.0f32, 1.0] { for i in to(0.0, 4.0) { k.limb(p(s * (4.6 - i * 0.7), 9.0, -0.9), p(s * (4.9 - i * 0.3), 3.6, -0.9), 0.5, 0.5, 7.0); } } for i in to(0.0, 9.0) { k.shiny(if i % 2.0 == 0.0 { 0xF7D04A } else { 0xE23B3B }, 0.3).cone(p(i * 1.4 - 5.6, 10.2, -0.8), p(i * 1.4 - 5.6, 8.4, -0.8), 0.8, 0.1, 5.0); } k.shiny(0xF7D04A, 0.6).bx(p(0.0, 3.2, -1.0), p(10.4, 0.6, 1.0), 0.12, 2.0); k.at(0.0, 11.8, 0.0, 0.0, 0.0, 0.0); props::star(k, 1.6, 0.4); k.origin(); }),
		"toytree" => d!(|k| { k.paint(0x8A5A34).limb(p(0.0, 0.0, 0.0), p(0.0, 9.0, 0.0), 1.3, 0.9, 10.0); let c = [0xE23B3B, 0x3F6FB5, 0xF7C52E, 0x8A5BC2, 0xFFFFFF]; for i in to(0.0, 4.0) { k.paint(0x3FA95A).cone(p(0.0, 6.0 + i * 3.0, 0.0), p(0.0, 11.0 + i * 3.0, 0.0), 5.2 - i * 1.1, 0.4, 14.0); for j in to(0.0, 7.0) { let a = j * PI * 2.0 / 7.0 + i; k.shiny(c[(i + j) as usize % 5], 0.7).ball((5.0 - i * 1.1) * cos(a), 6.2 + i * 3.0, (5.0 - i * 1.1) * sin(a), 0.6, 3.0); } } }),
		"bigfish" => { sway = 3.0; d!(|k| { k.shiny(0x2F5A7A, 0.4).cone(p(0.0, 0.0, 0.0), p(1.0, 12.0, 0.0), 3.0, 1.4, 14.0).cone(p(1.0, 11.0, 0.0), p(-5.0, 16.0, 0.0), 1.6, 0.4, 8.0).cone(p(1.0, 11.0, 0.0), p(7.0, 15.6, 0.0), 1.6, 0.4, 8.0); }) }
		"vines" => d!(|k| { let mut r = Seeded::new(3); k.paint(0x7A5230).limb(p(0.0, 0.0, 0.0), p(0.6, 30.0, 0.0), 2.2, 1.6, 12.0); for i in to(0.0, 7.0) { let y = 13.0 + i * 2.6; let x = r.range(-6.0, 6.0); k.paint(vary(&mut r, 0x3F8A3A, 0.2)).tube(&[p(0.4, y, -1.0), p(x * 0.6, y - 2.4, -1.6), p(x, y - 1.0, -1.4), p(x * 1.3, y - 7.0, -1.4)], 0.3, 0.2, 6.0); for q in to(0.0, 4.0) { k.ell(p(x * 1.25, y - 2.0 - q * 1.4, -1.6), p(0.8, 0.4, 0.2), 3.0); } } for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.paint(vary(&mut r, 0x3FA03A, 0.2)).ball(5.0 * cos(a), 30.0 + 1.5 * sin(a * 2.0), 3.0 * sin(a), 3.6, 3.0); } }),
		"ruins" => d!(|k| { let mut r = Seeded::new(5); for (x, h) in [(-6.0f32, 9.0f32), (-2.0, 6.0), (4.0, 11.0), (8.0, 4.0)] { for j in to(0.0, h / 1.8) { k.paint(vary(&mut r, 0xB8AE90, 0.12)).cone(p(x, j * 1.8, 0.0), p(x, j * 1.8 + 1.72, 0.0), 1.1, 1.05, 12.0); } k.paint(0x5DAE3A).ell(p(x, h + 0.2, 0.0), p(1.4, 0.5, 1.3), 3.0); } k.paint(0xB8AE90).bx(p(-4.0, 9.8, 0.0), p(7.0, 1.2, 2.6), 0.2, 2.0); }),
		"elephant" => {
			d!(|k| { k.paint(0x9AA0AE).ell(p(0.0, 8.0, 0.0), p(6.4, 5.2, 4.2), 7.0).ell(p(-6.4, 10.0, 0.0), p(3.2, 3.4, 2.8), 6.0); for (x, z) in [(-3.4f32, -2.0f32), (-3.4, 2.0), (3.6, -2.0), (3.6, 2.0)] { k.paint(0x8A90A0).limb(p(x, 5.4, z), p(x, 0.9, z), 1.5, 1.3, 11.0); } k.paint(0xFFFDF0).tube(&[p(-8.2, 7.8, -1.5), p(-9.6, 6.6, -1.9), p(-10.6, 7.2, -2.0)], 0.45, 0.1, 7.0).paint(0x23273A).ball(-8.6, 10.8, -1.9, 0.34, 3.0); });
			let trunk = b.part("proboscide", c, p(-9.0, 9.4, 0.0), |k| { k.paint(0x9AA0AE).tube(&[V3::ZERO, p(-1.3, -2.0, 0.0), p(-1.6, -4.0, 0.0)], 1.4, 0.86, 13.0).paint(0x7C8292); for i in to(1.0, 6.0) { let t = i / 6.0; let q = lerp(1.4, 0.9, t); let m = p(-1.6 * (t * 1.5).sin(), -3.9 * t, 0.0); k.tube(&[m + p(-q * 0.86, 0.1, -q * 0.52), m + p(-q * 0.2, -0.08, -q), m + p(q * 0.6, 0.04, -q * 0.82)], 0.06, 0.05, 4.0); } });
			let tip = b.part("punta della proboscide", trunk, p(-1.6, -4.0, 0.0), |k| { k.paint(0x9AA0AE).tube(&[V3::ZERO, p(-0.1, -2.0, 0.0), p(-0.9, -3.3, 0.0), p(-1.9, -3.5, 0.0)], 0.86, 0.5, 13.0).paint(0x7C8292); for i in to(0.0, 4.0) { let q = 0.84 - i * 0.08; k.tube(&[p(-q * 0.86, -0.3 - i * 0.55, -q * 0.52), p(-q * 0.2, -0.45 - i * 0.55, -q), p(q * 0.6, -0.35 - i * 0.55, -q * 0.82)], 0.05, 0.04, 4.0); } });
			b.act(trunk, Motion::Sway(7.0, 1.1, 0.0)).act(tip, Motion::Sway(15.0, 1.1, -0.9));
			let ear = b.part("orecchio d'elefante", c, p(-3.4, 11.4, -2.9), |k| { k.paint(0x8A90A0).ell(p(-1.6, -1.4, 0.0), p(2.6, 3.4, 0.5), 6.0).paint(0xD9A8B0).ell(p(-1.45, -1.6, -0.36), p(1.9, 2.6, 0.26), 5.0); });
			b.act(ear, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_y(9.0 + 13.0 * (t * 1.7).sin().max(-0.4))));
			let tail = b.part("coda d'elefante", c, p(6.2, 9.0, 0.0), |k| { k.paint(0x9AA0AE).tube(&[V3::ZERO, p(1.2, -2.4, 0.0), p(0.8, -4.0, 0.0)], 0.3, 0.2, 7.0).paint(0x4A4E5E); for i in upto(-2.0, 2.0) { k.cone(p(0.8, -4.0, 0.0), p(0.8 + i * 0.2, -5.1, 0.1 * i), 0.12, 0.02, 4.0); } });
			b.act(tail, Motion::Sway(13.0, 2.3, 0.0));
		}
		"willow" => { sway = 1.4; d!(|k| { let mut r = Seeded::new(2); k.paint(0x7A6040).tube(&[p(0.0, 0.0, 0.0), p(-0.6, 6.0, 0.0), p(0.4, 12.0, 0.0)], 1.7, 1.0, 11.0).paint(0x9ACB5A); for i in to(0.0, 7.0) { let a = i * PI * 2.0 / 7.0; k.ball(0.4 + 3.6 * cos(a), 13.6, 2.6 * sin(a), 2.6, 3.0); } for i in to(0.0, 26.0) { let a = i * PI * 2.0 / 26.0; let q = r.range(5.0, 6.8); k.paint(vary(&mut r, 0x9ACB5A, 0.14)).tube(&[p(0.4 + 0.7 * q * cos(a), 14.6, 0.5 * q * sin(a)), p(0.4 + q * cos(a), 12.0, 0.7 * q * sin(a)), p(0.4 + 1.08 * q * cos(a), r.range(3.4, 7.0), 0.75 * q * sin(a))], 0.5, 0.16, 5.0); } }) }
		"mole" => { b.man(c, Man { head: "mole", coat: 0x2B2836, legs: 0x5A6A8A, hold: "cane", ..MAN }, 6.0, 110.0); }
		"cabbages" => d!(|k| for i in to(0.0, 4.0) { let x = i * 2.7 - 4.0; for (q, c) in [(1.2f32, 0x5DAE4A), (0.95, 0x8FD06A), (0.7, 0xC5EBA0)] { for j in to(0.0, 6.0) { let a = j * PI / 3.0 + q * 3.0; k.paint(c).ell(p(x + q * 0.6 * cos(a), 0.75 + (1.2 - q) * 0.7, q * 0.6 * sin(a)), p(q * 0.62, q * 0.62, q * 0.62), 3.0); } } }),
		"firtree" => d!(|k| { k.paint(0x7A5230).rod(p(0.0, 0.0, 0.0), p(0.0, 5.0, 0.0), 1.0, 8.0); for i in to(0.0, 4.0) { k.paint(0x3F8A5A).cone(p(0.0, 3.6 + i * 3.4, 0.0), p(0.0, 9.6 + i * 3.4, 0.0), 5.4 - i * 1.1, 0.2, 12.0); } k.paint(0x3A2418).ell(p(0.0, 1.0, -1.1), p(0.9, 1.0, 0.3), 3.0); }),
		"carrots" => d!(|k| { let mut r = Seeded::new(1); for i in to(0.0, 9.0) { let (x, z) = (i * 1.4 - 5.6, (i % 2.0) * 1.4); k.paint(0xF2872E).cone(p(x, 0.8, z), p(x, -0.4, z), 0.55, 0.4, 8.0); for a in [-0.8f32, -0.3, 0.3, 0.8] { k.paint(vary(&mut r, 0x5DBB4A, 0.15)).cone(p(x, 0.7, z), p(x + a, 2.6, z), 0.2, 0.04, 4.0); } } }),
		"wateringcan" => d!(|k| { k.shiny(0x5DA88A, 0.6).lathe(&[v(0.0, 0.0), v(1.7, 0.0), v(1.6, 3.2), v(0.0, 3.3)], 18.0).tube(&[p(1.5, 0.8, 0.0), p(2.8, 2.4, 0.0), p(3.8, 3.8, 0.0)], 0.4, 0.3, 8.0).cone(p(3.7, 3.6, 0.0), p(4.3, 4.5, 0.0), 0.35, 0.8, 10.0).tube(&[p(-1.4, 0.8, 0.0), p(-2.8, 2.4, 0.0), p(-1.0, 4.6, 0.0), p(1.0, 3.4, 0.0)], 0.2, 0.2, 6.0); }),
		"fence" => d!(|k| { k.paint(0xFFFFFF); for i in to(0.0, 9.0) { let x = i * 1.7 - 6.8; k.bx(p(x, 2.2, 0.0), p(0.95, 4.4, 0.3), 0.08, 2.0).cone(p(x, 4.3, 0.0), p(x, 5.2, 0.0), 0.55, 0.05, 4.0); } k.bx(p(0.0, 1.3, 0.25), p(15.4, 0.5, 0.25), 0.06, 2.0).bx(p(0.0, 3.3, 0.25), p(15.4, 0.5, 0.25), 0.06, 2.0); }),
		"seaweed" => { sway = 5.0; d!(|k| { let mut r = Seeded::new(12); for i in to(0.0, 7.0) { let (x, h) = (i * 1.1 - 3.4, r.range(5.0, 12.0)); let c = vary(&mut r, 0x2FA86A, 0.25); k.paint(c).tube(&[p(x, 0.0, 0.0), p(x + 0.8, h * 0.3, 0.0), p(x - 0.6, h * 0.62, 0.0), p(x + 0.5, h, 0.0)], 0.5, 0.08, 7.0); for j in to(1.0, h) { let t = j / h; let q = x + 0.75 * (t * 5.2).sin(); let s = if j % 2.0 == 0.0 { 1.0 } else { -1.0 }; k.paint(vary(&mut r, 0x55CF8A, 0.2)).tube(&[p(q, j, -0.2), p(q + s * 0.5, j + 0.35, -0.3), p(q + s * 0.95, j + 0.3, -0.2)], 0.2, 0.03, 5.0); } } k.paint(0x7E8896); for x in [-3.0f32, -0.6, 2.4] { k.ell(p(x, 0.1, -0.7), p(0.7, 0.4, 0.5), 2.0); } }) }
		"coral" => d!(|k| { let mut r = Seeded::new(5); for (x, c) in [(-3.0f32, 0xF2607A), (0.4, 0xF7A24A), (3.6, 0xB56BE0)] { for i in to(0.0, 6.0) { let a = r.range(-0.9, 0.9); let h = r.range(2.4, 5.4); k.paint(vary(&mut r, c, 0.1)).tube(&[p(x, 0.0, 0.0), p(x + a * 1.2, h * 0.5, i * 0.2 - 0.5), p(x + a * 2.0, h, i * 0.3 - 0.8)], 0.55, 0.36, 7.0).paint(0xFFF1E0); for j in to(0.0, 5.0) { let a2 = j * PI * 0.4; k.ball(x + a * 2.0 + 0.24 * cos(a2), h + 0.3, i * 0.3 - 0.8 + 0.24 * sin(a2), 0.09, 1.0); } for j in to(1.0, 5.0) { let t = j / 5.0; k.ball(x + a * 2.0 * t + 0.1 * sin(j * 3.0), h * t, i * 0.24 - 0.55 - 0.5, 0.08, 1.0); } } } }),
		"nautilus" => { let q = b.joint(c, V3::ZERO); b.act(q, Motion::Bob(0.5, 0.8)); b.part("nautilus", q, V3::ZERO, |k| { k.shiny(0x5A7A86, 0.8).ell(V3::ZERO, p(17.0, 4.2, 4.2), 8.0).cone(p(15.0, 0.0, 0.0), p(22.0, 0.0, 0.0), 1.8, 0.1, 10.0).bx(p(-1.0, 4.6, 0.0), p(8.0, 2.6, 4.0), 0.8, 3.0).cone(p(-15.0, 0.0, 0.0), p(-19.0, 0.0, 0.0), 2.0, 0.6, 10.0).shiny(0xC98A3A, 0.8); for i in to(0.0, 12.0) { k.cone(p(13.0 - i * 1.5, 4.2 * sqrt(1.0 - ((13.0 - i * 1.5) / 17.0).powi(2)), 0.0), p(12.4 - i * 1.5, 1.0 + 4.6 * sqrt(1.0 - ((13.0 - i * 1.5) / 17.0).powi(2)), 0.0), 0.5, 0.04, 5.0); } for a in to(0.0, 4.0) { let q = a * PI / 2.0 + 0.6; k.ell(p(-19.6, 1.8 * cos(q), 1.8 * sin(q)), p(0.3, 1.5, 0.8), 3.0); } }); b.glow("oblo", q, V3::ZERO, |k| { k.paint(0xFFE98A); for x in [-7.0f32, 0.0, 7.0] { k.ell(p(x, 0.3, -4.2 * sqrt(1.0 - (x / 17.0) * (x / 17.0)) + 0.1), p(1.5, 1.5, 0.3), 5.0); } }); }
		"moonrock" => d!(|k| { let mut r = Seeded::new(9); for (x, s) in [(-3.0f32, 2.6f32), (0.8, 3.8), (4.4, 2.0)] { k.paint(vary(&mut r, 0xB5B8C9, 0.1)).ell(p(x, s * 0.4, 0.0), p(s, s * 1.1, s * 0.8), 2.0).paint(0x9A9DB2).ell(p(x - s * 0.2, s * 0.9, -s * 0.66), p(s * 0.3, s * 0.26, 0.2), 3.0); } }),
		"shell" => { let q = b.part("proiettile", c, p(0.0, 2.4, 0.0), |k| { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -50.0).shiny(0xC9D2DC, 0.9).lathe(&[v(0.0, -4.0), v(2.4, -4.0), v(2.4, 1.0), v(1.6, 3.6), v(0.0, 5.2)], 22.0).shiny(0xC98A3A, 0.8).lathe(&[v(2.42, -3.4), v(2.6, -3.1), v(2.42, -2.8)], 22.0).shiny(0x8FC3FF, 0.9).ell(p(0.0, 0.4, -2.3), p(0.9, 0.9, 0.3), 4.0).origin(); }); let _ = q; }
		"birch" => { sway = 1.0; d!(|k| { let mut r = Seeded::new(3); k.paint(0xF7F5F0).limb(p(0.0, 0.0, 0.0), p(0.6, 15.0, 0.0), 0.75, 0.4, 9.0).paint(0x3A3440); for i in to(0.0, 9.0) { k.bx(p(0.04 * i * 1.5 + r.range(-0.3, 0.3), 1.0 + i * 1.5, -0.62), p(0.8, 0.22, 0.2), 0.05, 1.0); } for i in to(0.0, 9.0) { let a = i * 2.4; k.paint(vary(&mut r, 0xEAF4FA, 0.05)).ball(0.5 + 2.8 * cos(a) * r.unit(), 14.0 + r.range(-2.4, 2.4), 1.8 * sin(a), 1.8, 3.0); } }) }
		"farmhouse" => d!(|k| { k.paint(0xB53A2E).bx(p(0.0, 5.0, 0.0), p(16.0, 10.0, 6.0), 0.1, 2.0).paint(0xFFFFFF); for x in [-7.9f32, 7.9] { k.bx(p(x, 5.0, -3.0), p(0.7, 10.0, 0.4), 0.05, 1.0); } for x in [-4.4f32, 4.4] { k.bx(p(x, 6.0, -3.1), p(2.8, 3.0, 0.3), 0.08, 1.0).shiny(0xFFE98A, 0.7).bx(p(x, 6.0, -3.2), p(2.1, 2.3, 0.3), 0.05, 1.0).paint(0xFFFFFF).bx(p(x, 6.0, -3.32), p(0.2, 2.4, 0.2), 0.02, 1.0).bx(p(x, 6.0, -3.32), p(2.2, 0.2, 0.2), 0.02, 1.0); } k.bx(p(0.0, 3.0, -3.1), p(3.0, 6.0, 0.3), 0.08, 1.0).paint(0x3F6F5A).bx(p(0.0, 2.8, -3.25), p(2.3, 5.4, 0.3), 0.05, 1.0); for s in [-1.0f32, 1.0] { k.at(s * 4.3, 12.4, 0.0, 0.0, 0.0, -s * 34.0).paint(0xFBFDFF).bx(V3::ZERO, p(11.4, 1.0, 7.4), 0.4, 3.0); } k.origin().paint(0xB53A2E).cone(p(0.0, 9.6, -2.7), p(0.0, 15.0, -2.7), 6.4, 0.2, 4.0).paint(0x8A8F9C).bx(p(4.6, 15.0, 0.6), p(1.6, 4.4, 1.6), 0.1, 1.0); }),
		"castle" => d!(|k| { for (x, w, h) in [(-10.0f32, 5.0f32, 20.0f32), (0.0, 12.0, 15.0), (10.0, 5.0, 24.0)] { k.paint(0x9A96A8).bx(p(x, h / 2.0, 0.0), p(w, h, 6.0), 0.1, 1.0); for i in to(0.0, round(w / 1.6)) { k.bx(p(x - w / 2.0 + 0.8 + i * 1.6, h + 0.6, -2.6), p(0.9, 1.4, 0.9), 0.06, 1.0); } } k.paint(0x4A5A8A); for (x, h) in [(-10.0f32, 20.6f32), (10.0, 24.6)] { k.cone(p(x, h, 0.6), p(x, h + 7.0, 0.6), 3.4, 0.1, 10.0); } k.shiny(0xFFD94A, 0.6); for (x, y) in [(-10.0f32, 14.0f32), (10.0, 18.0), (10.0, 12.0), (-3.0, 11.0), (3.0, 11.0)] { k.bx(p(x, y, -3.0), p(1.1, 2.0, 0.2), 0.4, 3.0); } k.paint(0x4A3440).bx(p(0.0, 3.4, -3.0), p(4.4, 6.8, 0.3), 0.8, 3.0); }),
		"moonsmile" => { let q = b.glow("luna che sorride", c, V3::ZERO, |k| { k.paint(0xFFF3B8).ell(V3::ZERO, p(9.0, 9.0, 2.0), 8.0).paint(0xF2DC8A).ell(p(-5.0, 4.0, -1.4), p(1.2, 1.2, 0.4), 3.0).ell(p(5.0, -4.6, -1.3), p(1.5, 1.4, 0.4), 3.0).paint(0x4A3B6B).ell(p(-2.8, 1.8, -2.0), p(0.7, 1.2, 0.3), 3.0).ell(p(2.8, 1.8, -2.0), p(0.7, 1.2, 0.3), 3.0).tube(&[p(-4.0, -2.0, -1.9), p(-2.0, -4.0, -2.0), p(2.0, -4.0, -2.0), p(4.0, -2.0, -1.9)], 0.35, 0.35, 6.0).paint(0xF7A8A0).ell(p(-4.8, -0.8, -1.7), p(1.0, 0.7, 0.3), 3.0).ell(p(4.8, -0.8, -1.7), p(1.0, 0.7, 0.3), 3.0); }); b.act(q, Motion::Rock(4.0, 0.7)); }
		"candyarch" => d!(|k| { for i in to(0.0, 16.0) { let a = i * PI / 16.0; let e = (i + 1.0) * PI / 16.0; k.shiny(if i % 2.0 == 0.0 { 0xE23B5A } else { 0xFFFFFF }, 0.6).limb(p(8.0 * cos(a), 6.0 + 8.0 * sin(a), 0.0), p(8.0 * cos(e), 6.0 + 8.0 * sin(e), 0.0), 0.95, 0.95, 9.0); } for s in [-1.0f32, 1.0] { for i in to(0.0, 4.0) { k.shiny(if i % 2.0 == 0.0 { 0xFFFFFF } else { 0xE23B5A }, 0.6).limb(p(s * 8.0, i * 1.5, 0.0), p(s * 8.0, i * 1.5 + 1.5, 0.0), 0.95, 0.95, 9.0); } } }),
		"palace" => d!(|k| { let cs = [0xF7B8D8, 0xB7C8F7, 0xF7E0A0]; for (i, (x, w, h)) in [(-11.0f32, 5.0f32, 18.0f32), (-5.0, 6.0, 26.0), (2.0, 7.0, 34.0), (9.0, 6.0, 24.0), (14.0, 4.0, 16.0)].into_iter().enumerate() { k.paint(cs[i % 3]).cone(p(x, 0.0, 0.0), p(x, h, 0.0), w / 2.0, w / 2.0 - 0.2, 18.0).shiny(0xF7C52E, 0.8).at(x, h, 0.0, 0.0, 0.0, 0.0).lathe(&[v(w * 0.46, 0.0), v(w * 0.62, w * 0.28), v(w * 0.5, w * 0.6), v(w * 0.16, w * 0.95), v(0.0, w * 1.35)], 18.0).origin().shiny(0xFFF6C2, 0.6); for j in to(1.0, h / 6.0) { k.bx(p(x, j * 6.0, -w / 2.0), p(w * 0.2, 2.0, 0.3), 0.3, 3.0); } } }),
		_ => return false,
	}
	b.part_if(&format!("dettagli {name}"), c, |k| detail::deco(k, name));
	if sway > 0.0 { b.act(c, Motion::Rock(sway, 1.2)); }
	true
}

/// Le scene del finale.
fn epilogue(b: &mut Maker, name: &str) {
	match name {
		"room" => {
			// la camera sale incontro a chi cade
			let r = b.joint(ROOT, V3::ZERO);
			b.act(r, Motion::Own(|n, k, w, _, _| n[k].pos.y = -75.0 * (1.0 - fall(w))));
			b.part("cameretta", r, V3::ZERO, |k| {
				k.paint(0xB58A5E); for i in to(0.0, 14.0) { k.paint(if i % 2.0 == 0.0 { 0xB58A5E } else { 0xA87C50 }).bx(p(0.0, -0.5, -9.0 + i * 1.8), p(96.0, 1.0, 1.75), 0.08, 1.0); }
				k.paint(0x9A6A3E).bx(p(0.0, -8.0, -9.6), p(96.0, 14.0, 0.8), 0.1, 1.0);
				for i in to(0.0, 24.0) { k.paint(if i % 2.0 == 0.0 { 0x8FB0D8 } else { 0xA3C2E6 }).bx(p(-46.0 + i * 4.0, 23.0, 16.5), p(4.0, 48.0, 1.0), 0.02, 1.0); }
				k.paint(0xFFFFFF).bx(p(0.0, 1.2, 15.8), p(96.0, 2.4, 0.6), 0.1, 1.0).bx(p(15.0, 19.0, 15.8), p(13.0, 15.0, 0.6), 0.2, 2.0).paint(0x1F2350).bx(p(15.0, 19.0, 15.5), p(11.4, 13.4, 0.4), 0.05, 1.0).paint(0xFFFFFF).bx(p(15.0, 19.0, 15.2), p(0.6, 13.4, 0.4), 0.05, 1.0).bx(p(15.0, 19.0, 15.2), p(11.4, 0.6, 0.4), 0.05, 1.0).paint(0xE88AB0);
				for s in [-1.0f32, 1.0] { for i in to(0.0, 4.0) { k.limb(p(15.0 + s * (6.6 - i * 0.7), 27.0, 14.8), p(15.0 + s * (7.6 - i * 0.4), 10.0, 14.8), 0.8, 0.7, 8.0); } }
				k.paint(0xC23B4A).ell(p(2.0, 0.1, 0.0), p(22.0, 0.16, 8.0), 6.0).paint(0xF7E0A0).ell(p(2.0, 0.16, 0.0), p(18.0, 0.16, 6.0), 6.0);
				k.paint(0xA9764C).bx(p(-19.0, 3.0, 4.0), p(5.0, 6.0, 5.0), 0.2, 2.0).shiny(0xF7D04A, 0.6).cone(p(-19.0, 6.0, 4.0), p(-19.0, 9.0, 4.0), 0.5, 0.3, 9.0);
				k.at(24.0, 2.0, -2.0, 0.0, 0.0, 0.0).paint(0xD9A873).ball(0.0, 0.0, 0.0, 2.0, 5.0).ball(0.0, 2.8, 0.0, 1.5, 5.0).ball(-1.1, 4.0, 0.0, 0.6, 3.0).ball(1.1, 4.0, 0.0, 0.6, 3.0).paint(0xF7E0C2).ball(0.0, 2.5, -1.2, 0.7, 3.0).paint(0x23273A).ball(-0.6, 3.2, -1.35, 0.18, 2.0).ball(0.6, 3.2, -1.35, 0.18, 2.0).ball(0.0, 2.7, -1.85, 0.2, 2.0).origin();
			});
			b.glow("lume e luna", r, V3::ZERO, |k| { k.paint(0xFFE9A0).cone(p(-19.0, 8.6, 4.0), p(-19.0, 11.8, 4.0), 2.4, 1.4, 16.0).paint(0xFFF6C2).ell(p(17.6, 22.0, 15.2), p(1.8, 1.8, 0.2), 5.0); for (x, y) in [(11.0f32, 23.0f32), (12.6, 16.0), (17.0, 15.0), (19.4, 17.4)] { k.ell(p(x, y, 15.2), p(0.2, 0.2, 0.1), 2.0); } });
			// le cose del sogno sfrecciano verso l'alto
			for i in 0..22 {
				let c = [0xFFF3A0, 0xFFFFFF, 0xF7B8D8][i % 3];
				let q = b.glow(&format!("stella che passa {}", i % 3), ROOT, p((i as f32 * 13.7) % 62.0 - 31.0, 0.0, 6.0 + (i as f32 * 5.3) % 26.0), |k| props::star(k.paint(c), 1.0, 0.3));
				b.m.nodes[q].scale = V3::all(0.5 + (i % 4) as f32 * 0.3);
				b.act(q, Motion::Own(|n, k, w, _, _| { let t = w.d.clock as f32; n[k].pos.y = (t * (16.0 + (k % 5) as f32 * 5.0) + k as f32 * 17.0) % 70.0 - 24.0; n[k].on = fall(w) < 0.95; n[k].rot = Q::rot_z(t * 60.0 + k as f32 * 40.0); }));
			}
			for i in 0..7 {
				let q = b.part("nube che passa", ROOT, p((i as f32 * 21.0) % 64.0 - 32.0, 0.0, 14.0 + i as f32 * 3.0), |k| { k.paint(0xE3C2F2); for (x, y, r) in [(-3.4f32, 0.0f32, 1.9f32), (-1.0, 0.8, 2.5), (1.6, 0.6, 2.3), (3.8, 0.0, 1.7)] { k.ball(x, y, 0.0, r, 4.0); } });
				b.act(q, Motion::Own(|n, k, w, _, _| { let t = w.d.clock as f32; n[k].pos.y = (t * 13.0 + k as f32 * 23.0) % 80.0 - 30.0; n[k].on = fall(w) < 0.95; }));
			}
		}
		"bed" => {
			let r = b.joint(ROOT, V3::ZERO);
			b.act(r, Motion::Own(|n, k, w, _, _| { n[k].pos.y = -75.0 * (1.0 - fall(w)); let q = sag(w); n[k].scale = v3(1.0 + q * 0.2, 1.0 - q, 1.0); }));
			b.part("letto", r, V3::ZERO, |k| {
				let wood = 0x8A4A2A;
				// spalliera curva, pediera, sponde, zampe tornite
				k.paint(wood).bx(p(HEADBOARD, 5.2, 2.0), p(0.9, 10.4, 11.0), 0.4, 3.0).at(HEADBOARD, 10.2, 2.0, 0.0, 90.0, 0.0).ell(V3::ZERO, p(4.6, 1.8, 0.45), 5.0).origin().bx(p(9.4, 3.8, 2.0), p(0.9, 7.6, 11.0), 0.4, 3.0).bx(p(-0.6, 2.4, -3.2), p(19.6, 1.8, 0.6), 0.2, 2.0).bx(p(-0.6, 2.4, 7.2), p(19.6, 1.8, 0.6), 0.2, 2.0);
				k.paint(0xA55E38).bx(p(HEADBOARD + 0.46, 7.4, 2.0), p(0.16, 4.4, 8.4), 0.08, 2.0).bx(p(9.4, 4.6, -3.56), p(0.5, 4.4, 0.16), 0.06, 2.0).bx(p(HEADBOARD, 5.8, -3.56), p(0.5, 6.4, 0.16), 0.06, 2.0);
				for x in [HEADBOARD, 9.4] { for z in [-3.4f32, 7.4] { let h = if x < 0.0 { 10.6 } else { 7.6 }; k.paint(wood).lathe_at_y(p(x, 0.0, z), &[v(0.0, 0.0), v(0.5, 0.0), v(0.62, 0.4), v(0.4, 0.8), v(0.66, 1.2), v(0.66, h), v(0.5, h + 0.3), v(0.0, h + 0.35)]).shiny(0xF7C52E, 0.7).ball(x, h + 0.95, z, 0.72, 4.0); } }
				// materasso, lenzuolo rimboccato, cuscino con l'orlo
				k.paint(0xF4F0FF).bx(p(-0.6, 4.0, 2.0), p(18.8, 1.8, 9.6), 0.7, 4.0).paint(0xDDE6FA); for i in to(0.0, 9.0) { k.bx(p(-9.0 + i * 2.1, 3.9, -2.86), p(0.12, 1.3, 0.1), 0.04, 1.0); }
				k.paint(0xFFFFFF).bx(p(-7.2, 5.2, 2.0), p(4.2, 1.3, 7.0), 0.62, 5.0).paint(0x8FC3FF).bx(p(-7.2, 5.2, -1.42), p(3.4, 0.16, 0.16), 0.06, 2.0).paint(0xFFFFFF).bx(p(-3.3, 5.24, 2.0), p(1.5, 0.8, 10.0), 0.36, 3.0);
			});
			b.part("coperta", r, V3::ZERO, |k| {
				let c = [0xE23B5A, 0xF7D04A, 0x5E94DB, 0x7AC27A];
				for i in to(0.0, 6.0) { for j in to(0.0, 4.0) {
					let q = (i + j * 3.0) as usize % 4;
					let (x, z) = (-1.8 + i * 1.95, -1.9 + j * 2.6);
					k.paint(c[q]).bx(p(x, 5.1, z), p(2.0, 1.0, 2.64), 0.34, 3.0).bx(p(x, 3.5, -3.45), p(2.0, 3.1, 0.7), 0.3, 2.0);
					// ricami: un bottone o una stellina su ogni pezza
					k.paint(c[(q + 1) % 4]); if (i + j) % 2.0 == 0.0 { k.ell(p(x, 5.62, z), p(0.4, 0.08, 0.4), 3.0); } else { k.bx(p(x, 5.62, z), p(0.8, 0.08, 0.2), 0.03, 1.0).bx(p(x, 5.62, z), p(0.2, 0.08, 0.8), 0.03, 1.0); }
				} k.paint(0xFFF6DE).bx(p(-1.8 + i * 1.95, 1.9, -3.5), p(1.9, 0.35, 0.5), 0.15, 2.0); }
			});
		}
		_ => {
			// il perno è il bacino: così cade, rimbalza e si mette seduto senza passare attraverso il letto
			let c = b.joint(ROOT, V3::ZERO);
			let inner = b.joint(c, p(0.0, -HIPS, 0.0));
			let (body, head) = b.man(inner, Man { head: "boy", coat: 0xF7F7FF, legs: SKIN, shoe: SKIN, skirt: true, ..MAN }, 8.4, 50.0);
			b.act(c, Motion::Own(|n, k, w, _, _| {
				let t = w.d.clock as f32;
				let e = |a: f32, b: f32| { let q = ((t - a) / (b - a)).clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) };
				let ground = 5.6 * (1.0 - sag(w)); // la coperta, che cede e torna su
				if t < LAND { // cade a capofitto girando su se stesso; arriva disteso sulla schiena, con la testa verso il cuscino
					let left = LAND - t;
					let q = (1.0 - left).max(0.0).powi(2);
					let a = 90.0 + if left < 1.0 { 100.0 * left } else { 100.0 + 200.0 * (left - 1.0) };
					let r = Q::rot_z(a);
					let center = p(BEDX - 1.7 + 3.0 * (t * 1.3).sin() * (1.0 - e(4.0, 5.2)), lerp(14.0, ground + 1.15, q), -1.0 + 2.6 * q);
					n[k].pos = center - r * p(0.0, 1.7, 0.0);
					n[k].rot = r;
				} else { // rimbalza due volte, resta disteso un momento, poi si tira su a sedere
					let b = t - LAND;
					let up = e(LAND + 2.2, LAND + 3.0);
					let hop = 2.6 * (b * 4.6).sin().abs() * (-b * 2.2).exp() * (1.0 - e(LAND + 1.4, LAND + 2.0));
					n[k].pos = p(lerp(BEDX, BEDX - 0.6, up), ground + lerp(1.15, 0.75, up) + hop, 1.6);
					n[k].rot = Q::rot_z(lerp(90.0, 6.0, up));
				}
			}));
			b.still(body).act(body, Motion::Own(|n, k, w, _, _| n[k].rot = Q::rot_y(lerp(50.0, 24.0, sits(w)))));
			for i in 0..2 {
				let (leg, arm, elbow) = (b.legs[i], b.arms[i], b.elbows[i]);
				// gambe: scalciano nel vuoto, poi restano stese davanti a lui
				b.still(leg).act(leg, Motion::Own(|n, k, w, _, t| {
					let (up, a) = (sits(w), air(w));
					let s = sign(n[k].pos.z);
					n[k].rot = Q::rot_y(-s * 9.0 * up) * Q::rot_z(a * (20.0 + 38.0 * (t * 11.0 + s * 1.6).sin()) + 84.0 * up);
					n[k + 1].rot = Q::rot_z(-a * (34.0 + 30.0 * (t * 11.0 + s * 1.6 + 1.2).sin()) - 8.0 * up);
					n[k + 2].rot = Q::rot_z(-16.0 * (1.0 - up));
				}));
				// braccia: annaspano, si aprono sul letto, si stropicciano gli occhi
				b.still(arm).act(arm, Motion::Own(|n, k, w, _, t| {
					let (up, a, s) = (sits(w), air(w), sign(n[k].pos.z));
					let r = rub(w);
					n[k].rot = Q::axis(V3::RIGHT, -s * lerp(lerp(70.0, 14.0, up), -4.0, r)) * Q::rot_z(a * (90.0 + 50.0 * (t * 9.0 + s).sin()) + 30.0 * up * (1.0 - r) + r * 74.0);
				}));
				b.still(elbow).act(elbow, Motion::Own(|n, k, w, _, t| { let r = rub(w); n[k].rot = Q::rot_z(12.0 + air(w) * 40.0 + sits(w) * 20.0 * (1.0 - r) + r * (78.0 + 9.0 * (t * 13.0).sin())); }));
			}
			// si guarda attorno
			b.still(head).act(head, Motion::Own(|n, k, w, _, _| { let t = w.d.clock as f32 - LAND - 5.4; n[k].rot = if t > 0.0 { Q::rot_y(26.0 * (t * 1.6).sin()) } else { Q::rot_z(-6.0 * sits(w)) }; }));
			let s = b.joint(ROOT, p(BEDX - 1.5, 9.0, -4.0));
			b.act(s, Motion::Own(|n, k, w, _, _| { let t = w.d.clock as f32 - LAND; n[k].on = t > 0.0 && t < 0.5; n[k].scale = V3::all(0.6 + t.max(0.0) * 3.0); }));
			for i in 0..8 { let a = i as f32 * PI / 4.0; b.glow("botto", s, p(3.4 * a.cos(), 2.6 * a.sin(), 0.0), |k| props::star(k.paint(0xFFD94A), 0.9, 0.3)); }
		}
	}
}
/// La spalliera del letto, dove arriva il bacino di Nemo, e l'altezza del bacino quando sta in piedi.
pub const HEADBOARD: f32 = -10.8;
const BEDX: f32 = -2.7;
const HIPS: f32 = 2.54;
/// Quanto cede il letto dopo il colpo.
fn sag(w: &World) -> f32 { let t = w.d.clock as f32 - LAND; if t > 0.0 { 0.32 * (t * 15.0).sin() * (-t * 3.5).exp() } else { 0.0 } }
/// Nemo si è messo a sedere (0..1); è ancora per aria (0..1).
fn sits(w: &World) -> f32 { let q = ((w.d.clock as f32 - LAND - 2.2) / 0.8).clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }
fn air(w: &World) -> f32 { ((LAND + 0.25 - w.d.clock as f32) / 0.25).clamp(0.0, 1.0) }
/// Si stropiccia gli occhi (0..1).
fn rub(w: &World) -> f32 { let t = w.d.clock as f32 - LAND; ((t - 2.6) / 0.5).clamp(0.0, 1.0) * (1.0 - ((t - 5.2) / 0.6).clamp(0.0, 1.0)) }
trait Turned { fn lathe_at_y(&mut self, c: V3, profile: &[V2]) -> &mut Self; }
impl Turned for MeshKit { fn lathe_at_y(&mut self, c: V3, profile: &[V2]) -> &mut Self { self.at(c.x, c.y, c.z, 0.0, 0.0, 0.0).lathe(profile, 14.0).origin() } }
/// Quando Nemo tocca il letto.
pub const LAND: f32 = 6.2;
/// Quanto è vicina la cameretta (0..1).
fn fall(w: &World) -> f32 { let q = ((w.d.clock as f32 - 3.4) / 2.4).clamp(0.0, 1.0); 1.0 - (1.0 - q).powi(3) }

/// Il modello di un oggetto dei quadri dopo il primo, messo alla profondità giusta: chi incrocia i giocatori ci passa dietro.
pub fn create(w: &World, i: usize, sh: &mut Shapes) -> Model {
	let mut m = build(w, i, sh);
	let o = &w.o[i];
	let crosses = w.d.n != EPILOGUE && match o.kind {
		Kind::End | Kind::Npc(_) | Kind::Gate { .. } | Kind::Panel(..) | Kind::Watcher | Kind::Hurdle { .. } | Kind::Prize { .. } | Kind::Toy(_) => true,
		Kind::Mover { solid, .. } => !solid,
		Kind::Still => o.tag == Tag::Enemy,
		_ => false,
	};
	// le scenografie stanno dietro anche ai nemici, che così non ci finiscono dentro
	if matches!(o.kind, Kind::Still) && o.tag != Tag::Enemy && o.z > 0.0 && w.d.n != EPILOGUE { m.behind(sh, SCENERY); }
	if crosses { m.behind(sh, LANE + match o.kind { Kind::Panel(..) => 0.8, Kind::Watcher => 4.0, _ => 0.0 }); } // i bicchieri si passano davanti, il giardiniere si gira con la zappa
	if matches!(o.kind, Kind::Cannon { .. } | Kind::Ride { .. }) { m.depth = PARKED; }
	m
}
fn build(w: &World, i: usize, sh: &mut Shapes) -> Model {
	let o = &w.o[i];
	let s = o.spr.as_ref().unwrap();
	let sheet = s.sheet.clone();
	let name = &sheet[2..];
	let (size, x, stage) = (s.size, o.pos.x - ZERO.x, w.d.n);
	let look_n = place(stage, o.pos.y - ZERO.y + if name == "ground" { size.y / 2.0 } else { 0.0 }, false);
	let mut b = Maker::new(o, sh, o.z);
	let seed = (x.abs() * 3.0 + o.pos.y.abs()) as i32;
	match &o.kind {
		_ if stage == EPILOGUE => { epilogue(&mut b, name); return b.done(); }
		Kind::End => { doorway(&mut b, look_n, false); return b.done(); }
		Kind::Npc(_) if name == "back" => { doorway(&mut b, look_n, true); return b.done(); }
		Kind::Gate { .. } => { if gate(&mut b, name, size) { return b.done(); } }
		Kind::Panel(k, _) => { panel(&mut b, name, *k); return b.done(); }
		Kind::Sign(_) => {
			b.m.depth = -5.6; // davanti al muro
			let n: i32 = name[4..].parse().unwrap_or(0);
			let c = b.joint(ROOT, V3::ZERO);
			b.act(c, Motion::Bob(0.35, 2.4));
			let q = b.part(&format!("oggetto {n}"), c, V3::ZERO, |k| toys::item(k, n));
			b.act(q, Motion::Own(|n, k, _, _, t| n[k].rot = Q::rot_y(24.0 * (t * 1.5).sin())));
			return b.done();
		}
		Kind::Prize { item, caged, .. } => { prize(&mut b, *item, *caged, progress(&w.d).1); return b.done(); }
		Kind::Toy(_) => { toy(&mut b, name); return b.done(); }
		Kind::Mover { solid: true, .. } => { if lift(&mut b, name, size.x) { return b.done(); } }
		Kind::Spring(..) => {
			let c = b.part("fungo a molla", ROOT, V3::ZERO, |k| { k.paint(0xF7EEDC).limb(p(0.0, 0.0, 0.0), p(0.0, 2.2, 0.0), 1.3, 1.1, 12.0).shiny(0x8A5BE0, 0.6).lathe(&[v(1.0, 1.7), v(4.0, 1.8), v(3.8, 2.8), v(2.2, 3.7), v(0.0, 4.0)], 26.0).paint(0xF7F0FF).ball(-1.6, 3.5, -1.8, 0.5, 3.0).ball(1.2, 3.7, -1.2, 0.45, 3.0).ball(2.8, 2.8, -2.0, 0.4, 3.0).ball(-0.2, 3.0, -3.2, 0.5, 3.0); });
			b.act(c, Motion::Own(|n, k, w, i, _| { let Kind::Spring(_, hit) = w.o[i].kind else { return }; let t = (w.now - hit) as f32; let q = if hit > 0.0 { 0.45 * (t * 22.0).sin() * (-t * 5.0).exp() } else { 0.0 }; n[k].scale = v3(1.0 - q * 0.4, 1.0 + q, 1.0 - q * 0.4); }));
			return b.done();
		}
		Kind::Watcher => {
			let c = b.joint(ROOT, V3::ZERO);
			b.man(c, Man { head: "beard", hat: "straw", coat: 0x8A5A34, legs: 0x5A6A8A, hold: "hoe", ..MAN }, 11.0, 20.0);
			b.act(c, Motion::Own(|n, k, w, _, t| { let s = watching(&w.d); let to = [150.0, 95.0, 125.0][s as usize]; n[k].rot = Q::rot_y(if s == 0 { to } else if s == 1 { 60.0 } else { 70.0 }) * Q::rot_z(if s == 0 { -10.0 + 9.0 * (t * 4.0).sin() } else { 0.0 }); }));
			b.glow("attento", ROOT, p(0.0, 14.4, 0.0), |k| { k.paint(0xFFC93A).tube(&[p(-0.8, 1.2, 0.0), p(-0.4, 1.9, 0.0), p(0.5, 1.8, 0.0), p(0.6, 0.9, 0.0), p(0.0, 0.3, 0.0), p(0.0, -0.2, 0.0)], 0.3, 0.3, 7.0).ball(0.0, -1.0, 0.0, 0.36, 3.0); });
			let n = b.m.nodes.len() - 1; b.act(n, Motion::Own(|n, k, w, _, _| n[k].on = watching(&w.d) == 1));
			let q = b.glow("alt", ROOT, p(0.0, 14.4, 0.0), |k| { k.paint(0xFF2A2A).cone(p(0.0, 0.0, 0.0), p(0.0, 2.8, 0.0), 0.3, 0.65, 9.0).ball(0.0, -0.9, 0.0, 0.5, 3.0); });
			b.act(q, Motion::Own(|n, k, w, _, t| { n[k].on = watching(&w.d) == 2; n[k].scale = V3::all(1.2 + 0.2 * (t * 14.0).sin()); }));
			return b.done();
		}
		Kind::Ride { .. } => {
			let c = b.joint(ROOT, V3::ZERO);
			if name == "goose" { goose(&mut b, c, 0xFFFFFF, 0xF1F1F8, true); return b.done(); }
			b.part("automobile", c, V3::ZERO, |k| {
				k.shiny(0xE2332E, 0.8).bx(p(0.0, 2.3, 0.0), p(8.4, 1.4, 3.4), 0.4, 3.0).bx(p(2.9, 3.4, 0.0), p(2.8, 1.8, 2.8), 0.5, 3.0).bx(p(-2.6, 3.8, 1.3), p(3.4, 2.4, 0.5), 0.2, 2.0).bx(p(-4.0, 4.4, 0.0), p(0.7, 3.4, 3.2), 0.3, 2.0).paint(0x6B3A28).bx(p(-2.4, 3.2, 0.0), p(2.8, 0.8, 2.8), 0.3, 2.0).shiny(0xF7D04A, 0.9).ball(4.5, 3.6, -1.1, 0.6, 4.0).ball(4.5, 3.6, 1.1, 0.6, 4.0).bx(p(4.4, 3.2, 0.0), p(0.3, 1.6, 1.4), 0.12, 2.0).tube(&[p(0.6, 3.4, 0.0), p(-0.2, 4.8, 0.0)], 0.12, 0.12, 6.0).tube(&[p(-0.5, 5.2, -0.8), p(-0.1, 4.6, 0.0), p(-0.5, 5.2, 0.8)], 0.14, 0.14, 6.0).shiny(0x2B2836, 0.5);
				for x in [-2.8f32, 2.8] { for z in [-1.9f32, 1.9] { k.tube(&[p(x - 1.9, 1.8, z), p(x - 0.9, 3.0, z), p(x + 0.9, 3.0, z), p(x + 1.9, 1.8, z)], 0.24, 0.24, 6.0); } }
			});
			for x in [-2.8f32, 2.8] { for z in [-1.9f32, 1.9] { let q = b.part("ruota d'auto", c, p(x, 1.4, z), |k| { k.paint(0x2B2836).cone(p(0.0, 0.0, -0.3), p(0.0, 0.0, 0.3), 1.4, 1.4, 22.0).shiny(0xF7D04A, 0.8).cone(p(0.0, 0.0, -0.36), p(0.0, 0.0, 0.36), 0.4, 0.4, 10.0).paint(0xF4EBDD); for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.rod(p(0.0, 0.0, -0.34), p(1.15 * cos(a), 1.15 * sin(a), -0.34), 0.08, 4.0); } }); b.act(q, Motion::Roll(1.4)); } }
			return b.done();
		}
		Kind::Cannon { .. } => {
			b.part("affusto", ROOT, V3::ZERO, |k| { k.paint(0x8A5A30).bx(p(-0.6, 1.8, 0.0), p(8.0, 1.6, 5.0), 0.3, 2.0).bx(p(0.0, 3.4, -2.4), p(2.4, 3.0, 0.8), 0.3, 2.0).bx(p(0.0, 3.4, 2.4), p(2.4, 3.0, 0.8), 0.3, 2.0).paint(0x2B2836); for x in [-3.0f32, 2.4] { for z in [-2.8f32, 2.8] { k.cone(p(x, 1.2, z - 0.3), p(x, 1.2, z + 0.3), 1.2, 1.2, 18.0); } } });
			let q = b.part("canna", ROOT, p(0.0, 4.0, 0.0), |k| { k.shiny(0x4A5468, 0.8).lathe(&[v(0.0, -4.0), v(1.6, -3.6), v(2.4, -2.4), v(2.4, 0.0), v(1.95, 6.8), v(2.3, 7.0), v(2.3, 7.8), v(1.7, 7.8), v(1.6, 5.0), v(0.0, 5.0)], 26.0).shiny(0xC98A3A, 0.9); for y in [-2.2f32, 0.6, 4.0] { let r = 2.44 - max(0.0, y) * 0.065; k.lathe(&[v(r - 0.06, y - 0.3), v(r + 0.16, y - 0.2), v(r + 0.16, y + 0.2), v(r - 0.06, y + 0.3)], 26.0); } k.ball(0.0, -4.3, 0.0, 0.7, 4.0); });
			b.act(q, Motion::Own(|n, k, w, _, _| n[k].rot = Q::rot_z(cannon_angle(&w.d) - 90.0)));
			return b.done();
		}
		_ => {}
	}
	match name {
		"ground" | "plat" | "wall" | "water" => {
			b.m.turns = false;
			match name {
				"ground" => { let m = (size.x / 16.0).round().max(1.0); let wide = size.x / m; for j in 0..m as i32 { let v = (seed + j * 5) % 3; let q = b.part(&format!("terra {look_n} {v} {}", size.y), ROOT, p((j as f32 + 0.5) * wide - size.x / 2.0, 0.0, 0.0), |k| land(k, look_n, 16.0, size.y, v)); b.m.nodes[q].scale = p(wide / 16.0, 1.0, 1.0); } }
				"plat" => { let v = seed % 3; b.part(&format!("ripiano {look_n} {} {v}", size.x), ROOT, V3::ZERO, |k| shelf(k, look_n, size.x, v)); }
				"wall" => { let l = look(look_n); let h = round(size.y); b.part(&format!("parete {look_n} {} {h}", size.x), ROOT, V3::ZERO, |k| if look_n == 1 { k.origin(); wall_hedge(k, size.x, h) } else { scenery::bricks(k, size.x, h, -3.4, 6.0, 2.4, max(2.0, round(h / 2.0)), l.brick, l.mortar, seed as f32, None) }); }
				_ => water(&mut b, look_n, size),
			}
			return b.done();
		}
		"ramp" => {
			b.m.turns = false;
			let (len, a) = (size.len(), size.y.atan2(size.x) / DEG);
			let q = b.part(&format!("rampa {look_n} {len:.1}"), ROOT, V3::ZERO, |k| slab(k, look_n, len));
			// i piedi poggiano piatti: il piano passa a metà fra punta e tacco
			b.turn(q, Q::rot_z(a));
			b.m.nodes[q].pos.y = 1.5 * (size.y / size.x).abs();
			return b.done();
		}
		"ladder" => { b.m.depth = 1.7; let f = s.frame; b.m.add(b.sh, &format!("scala{f}"), ROOT, V3::ZERO, Mat::Toon, |k| scenery::ladder(k, f as f32)); return b.done(); }
		"tornado" => {
			b.m.turns = false;
			for j in 0..9 { let f = j as f32 / 8.0; let r = lerp(1.6, size.x / 2.0 + 1.0, f); let q = b.part(&format!("vortice {j}"), ROOT, p(0.0, f * size.y, 1.5), |k| { for a in to(0.0, 11.0) { let q = a * PI * 2.0 / 11.0; k.paint(if a % 3.0 == 0.0 { 0xE4E8F0 } else { 0xB4BCCB }).ell(p(r * cos(q), 0.5 * sin(q * 2.0), r * 0.7 * sin(q)), p(r * 0.36, size.y * 0.035, r * 0.2), 3.0); } }); b.act(q, Motion::Own(|n, k, _, _, t| { let f = k as f32; n[k].rot = Q::rot_y(-(t * (420.0 - f * 22.0)) % 360.0); n[k].pos.x = 1.0 * (t * 3.0 + f * 0.7).sin(); })); }
			return b.done();
		}
		"surface" => { // la superficie del mare vista da sotto e da sopra: solo le onde, dietro ai giocatori
			b.m.turns = false;
			let m = (size.x / 8.0).round().max(1.0);
			for row in 0..3 { for j in 0..m as i32 {
				let q = b.part(&format!("pelo dell'acqua {row}"), ROOT, p((j as f32 + 0.5) * 8.0 - size.x / 2.0, 0.0, 4.4 + row as f32 * 4.0), |k| for i in to(0.0, 4.0) { k.shiny(0x6FC5E6, 0.9).ell(p(-3.0 + i * 2.0, 0.0, 0.0), p(1.35, 0.55, 1.6), 4.0).paint(0xF4FDFF).ell(p(-3.0 + i * 2.0, 0.45, -0.6), p(0.8, 0.14, 0.4), 3.0); });
				b.act(q, Motion::Own(|n, k, _, _, t| { n[k].pos.y += 0.3 * (t * 1.9 + n[k].pos.x * 0.35 + n[k].pos.z).sin(); n[k].pos.x += 0.35 * (t * 0.9 + n[k].pos.z).sin(); }));
			} }
			return b.done();
		}
		"stars" => {
			b.m.turns = false;
			for j in 0..12 { let q = b.glow(&format!("polvere {}", j % 3), ROOT, p((j as f32 * 5.3) % (size.x - 2.0) - size.x / 2.0 + 1.0, size.y, 1.0 + (j % 4) as f32), |k| props::star(k.paint([0xFFF3A0, 0xBFE9FF, 0xFFC2EC][j % 3]), 0.7, 0.2)); b.act(q, Motion::Own(|n, k, _, _, t| { let h = n[k].pos.y; let f = (t * 0.35 + k as f32 * 0.137).fract(); n[k].pos.y = h * f; n[k].scale = V3::all((f * PI).sin().max(0.01) * 1.3); n[k].rot = Q::rot_z(t * 90.0 + k as f32 * 30.0); })); }
			return b.done();
		}
		"moon" => {
			let c = b.joint(ROOT, V3::ZERO);
			b.act(c, Motion::Rock(3.0, 0.8));
			b.glow("Luna", c, V3::ZERO, |k| { k.paint(0xF7EFC8).ell(V3::ZERO, p(9.0, 9.0, 4.0), 8.0).paint(0xE3D7A0); for (x, y, r) in [(-5.4f32, 4.4f32, 1.4f32), (5.6, 4.0, 1.0), (-5.6, -4.4, 1.2), (5.0, -5.4, 1.5), (0.0, 7.2, 0.9)] { k.ell(p(x, y, -3.96 * sqrt(1.0 - (x * x + y * y) / 81.0)), p(r, r, 0.3), 4.0); } k.paint(0x5A5030).ell(p(-2.8, 1.8, -3.6), p(0.75, 1.1, 0.4), 4.0).ell(p(2.8, 1.8, -3.6), p(0.75, 1.1, 0.4), 4.0).tube(&[p(-3.0, -2.6, -3.6), p(-1.4, -3.9, -3.7), p(1.4, -3.9, -3.7), p(3.0, -2.6, -3.6)], 0.35, 0.35, 7.0).paint(0xF2C9A0).ell(p(0.0, -0.4, -4.0), p(0.8, 1.1, 0.7), 4.0); });
			return b.done();
		}
		_ => {}
	}
	let npc = matches!(o.kind, Kind::Npc(_));
	if matches!(o.kind, Kind::Still) && arrange(&mut b, name, o) { return b.done(); }
	let known = figure(&mut b, name, npc, size, stage);
	if !known { eprintln!("quadro {stage}: manca il modello {name}"); #[cfg(test)] panic!("manca il modello {name}"); }
	b.done()
}
fn wall_hedge(k: &mut MeshKit, w: f32, h: f32) { let mut r = Seeded::new(h as i32); k.paint(0x2F7A3A).bx(p(0.0, 0.0, 1.0), p(w - 0.6, h, 8.0), 0.3, 1.0); let rows = round(h / 1.8); for j in to(0.0, rows) { for i in to(0.0, 4.0) { let s = r.range(1.0, 1.5); k.paint(vary(&mut r, 0x4FA84A, 0.18)).ell(p((i + r.unit()) * (w - 1.4) / 4.0 - (w - 1.4) / 2.0, (j + 0.5) * h / rows - h / 2.0, -3.0), p(s, s, 0.8), 2.0); } } }
fn water(b: &mut Maker, n: usize, size: V2) {
	let (c, foam) = match n { 10 => (0xC9A5E8, 0xF7E0F7), 81 | 82 => (0x2A2560, 0x5A4FA8), 5 => (0x3F9A8A, 0xBFE8D0), 2 => (0x2FA8D8, 0xE8FAFF), 9 => (0x3F7FB5, 0xE8F6FF), _ => (0x4A9FE0, 0xE0F4FF) };
	let w = size.x;
	b.part(&format!("acqua {n} {w}"), ROOT, V3::ZERO, |k| { k.shiny(c, 0.7).bx(p(0.0, -11.0, 6.0), p(w, 21.0, 20.0), 0.1, 1.0); });
	let m = (w / 8.0).round().max(1.0);
	for row in 0..3 { for j in 0..m as i32 {
		let q = b.part(&format!("onda {n} {row}"), ROOT, p((j as f32 + 0.5) * w / m - w / 2.0, -0.6 - 0.2 * row as f32 * 0.0, -3.4 + row as f32 * 5.0), |k| if n == 10 { for (x, r) in [(-3.0f32, 2.0f32), (-0.6, 2.5), (1.8, 2.2), (3.6, 1.7)] { k.paint(if row == 1 { c } else { foam }).ell(p(x, -1.2, 0.0), p(r, r * 0.7, r), 4.0); } } else { for i in to(0.0, 4.0) { k.shiny(c, 0.8).ell(p(-3.0 + i * 2.0, -0.2, 0.0), p(1.3, 0.75, 1.6), 4.0); if n > 80 { k.paint(0xFFFFFF).ball(-3.0 + i * 2.0, 0.55, -0.5 - (i % 2.0) * 0.4, 0.16, 2.0); } else if i % 2.0 == 0.0 { k.paint(foam).ell(p(-2.6 + i * 2.0, 0.38, -0.7), p(1.0, 0.2, 0.4), 3.0); } } });
		b.m.nodes[q].scale.x = w / m / 8.0;
		b.act(q, Motion::Own(|n, k, _, _, t| { n[k].pos.y += 0.3 * (t * 1.9 + n[k].pos.x * 0.35 + n[k].pos.z).sin(); n[k].pos.x += 0.35 * (t * 0.9 + n[k].pos.z).sin(); }));
	} }
}
