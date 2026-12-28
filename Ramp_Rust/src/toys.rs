//! I pezzi con cui sono fatti i modelli dei quadri dopo il primo: teste, corpi, oggetti. Tutto guarda verso +x e poggia a quota 0.
#![allow(clippy::all)]
use crate::math::*;
use crate::meshkit::*;
use crate::props;

pub const SKIN: i32 = 0xFFD2A6;
const DARK: i32 = 0x23273A;

/// Due occhi: bianco, iride, pupilla e riflesso. La pelle attorno ha il colore usato per ultimo.
pub fn eyes(k: &mut MeshKit, x: f32, y: f32, gap: f32, r: f32) {
	let iris = k.iris;
	for z in [-1.0f32, 1.0] { k.mark(p(x, y, z * gap), r); }
	for z in [-1.0f32, 1.0] {
		let g = z * gap * 0.94;
		k.paint(0xFFFFFF).ell(p(x, y, z * gap), p(r * 0.65, r, r * 0.85), 4.0).shiny(iris, 0.5).ell(p(x + r * 0.42, y, g), p(r * 0.27, r * 0.62, r * 0.5), 3.0).paint(DARK).ell(p(x + r * 0.56, y, g), p(r * 0.18, r * 0.4, r * 0.32), 3.0).paint(0xFFFFFF).ell(p(x + r * 0.7, y + r * 0.2, g - r * 0.13), p(r * 0.07, r * 0.13, r * 0.11), 2.0);
	}
}
/// Le palpebre chiuse per gli occhi già disegnati.
pub fn lids(k: &mut MeshKit, marks: &[(V3, f32, crate::math::Col4)]) {
	for &(c, r, skin) in marks { k.paint(skin).ell(c, p(r * 0.86, r * 1.07, r * 0.95), 4.0).paint(0x4A3340).tube(&[c + p(r * 0.5, -r * 0.3, -r * 0.75), c + p(r * 0.84, -r * 0.42, 0.0), c + p(r * 0.5, -r * 0.3, r * 0.75)], 0.03, 0.03, 4.0); }
}
/// Testa umana di raggio 1,15.
pub fn face(k: &mut MeshKit, skin: i32) { look(k, skin, 0x7A4A2A, false) }
/// Pelle, colore delle sopracciglia, e se è uno di cui non fidarsi.
fn look(k: &mut MeshKit, skin: i32, brow: i32, mean: bool) {
	k.paint(skin).ell(V3::ZERO, p(1.12, 1.14, 1.1), 6.0).ell(p(0.2, -0.5, 0.0), p(0.86, 0.66, 0.84), 4.0);
	k.ell(p(1.16, -0.12, 0.0), p(0.24, 0.2, 0.2), 4.0); for z in [-1.0f32, 1.0] { k.ell(p(1.06, -0.18, z * 0.15), p(0.14, 0.11, 0.1), 2.0); }
	for z in [-1.0f32, 1.0] { k.paint(skin).ell(p(-0.05, -0.06, z * 1.1), p(0.2, 0.3, 0.13), 3.0).paint(tone(skin, 0.82)).ell(p(0.01, -0.07, z * 1.2), p(0.1, 0.18, 0.05), 2.0); }
	k.paint(vary_red(skin)); for z in [-1.0f32, 1.0] { k.ell(p(0.86, -0.34, z * 0.6), p(0.14, 0.14, 0.2), 2.0); }
	k.paint(skin);
	eyes(k, 0.94, 0.16, 0.4, 0.3);
	k.paint(brow);
	for z in [-1.0f32, 1.0] { if mean { k.tube(&[p(1.13, 0.4, z * 0.14), p(1.04, 0.54, z * 0.42), p(0.84, 0.68, z * 0.7)], 0.085, 0.05, 5.0); } else { k.tube(&[p(1.05, 0.56, z * 0.18), p(1.0, 0.63, z * 0.42), p(0.84, 0.54, z * 0.7)], 0.06, 0.045, 5.0); } }
	k.paint(0xA8463E);
	if mean { k.tube(&[p(0.96, -0.66, -0.36), p(1.04, -0.55, -0.16), p(1.05, -0.54, 0.0), p(1.04, -0.55, 0.16), p(0.96, -0.66, 0.36)], 0.05, 0.05, 5.0); }
	else { k.tube(&[p(0.98, -0.42, -0.4), p(1.04, -0.54, -0.2), p(1.05, -0.58, 0.0), p(1.04, -0.54, 0.2), p(0.98, -0.42, 0.4)], 0.05, 0.05, 5.0).paint(tone(skin, 0.88)).ell(p(1.0, -0.7, 0.0), p(0.08, 0.05, 0.16), 2.0); }
}
/// La pelle un po' arrossata delle guance.
fn vary_red(c: i32) -> i32 { let g = |s: i32, f: f32| (((c >> s & 255) as f32 * f) as i32).min(255) << s; g(16, 1.02) | g(8, 0.84) | g(0, 0.82) }
/// Testa d'animale: colore, muso (lunghezza, raggio, colore), orecchie (0 a punta, 1 tonde, 2 lunghe, 3 nessuna) e loro grandezza.
pub fn snout(k: &mut MeshKit, c: i32, muzzle: (f32, f32, i32), ears: i32, size: f32) {
	let (len, r, light) = muzzle;
	k.paint(c).ell(V3::ZERO, p(1.1, 1.05, 1.05), 6.0);
	// guance, muso col labbro, bocca
	k.paint(light); for z in [-1.0f32, 1.0] { k.ell(p(0.5, -0.4, z * 0.46), p(0.52, 0.46, 0.44), 3.0); }
	k.limb(p(0.55, -0.28, 0.0), p(0.8 + len, -0.36, 0.0), r * 1.25, r * 0.8, 12.0);
	k.paint(0x5A3038).tube(&[p(0.5, -0.4 - r * 0.62, -r * 1.12), p(0.72 + len, -0.44 - r * 0.56, -r * 0.42), p(0.8 + len + r * 0.5, -0.4 - r * 0.42, 0.0), p(0.72 + len, -0.44 - r * 0.56, r * 0.42), p(0.5, -0.4 - r * 0.62, r * 1.12)], 0.05, 0.05, 5.0);
	if len < 0.15 { k.shiny(0xF08A9A, 0.6).ell(p(0.8 + len + r * 0.76, -0.16, 0.0), p(0.12, 0.11, 0.17), 3.0); } else { k.shiny(DARK, 0.7).ell(p(0.85 + len + r * 0.7, -0.22, 0.0), p(0.18, 0.17, 0.23), 3.0).paint(0xFFFFFF).ball(0.98 + len + r * 0.7, -0.12, -0.08, 0.045, 1.0); }
	k.paint(tone(light, 0.72)); for z in [-1.0f32, 1.0] { for (x, y) in [(0.0, 0.0), (0.16, -0.1), (-0.05, -0.17)] { k.ball(0.74 + len * 0.8 + x, -0.34 + y, z * r * 0.88, 0.035, 1.0); } }
	k.paint(c);
	eyes(k, 0.82, 0.3, 0.42, 0.27);
	k.paint(tone(c, 0.72)); let up = if k.mean { [0.52, 0.66, 0.72] } else { [0.72, 0.74, 0.58] }; for z in [-1.0f32, 1.0] { k.tube(&[p(0.98, up[0], z * 0.2), p(0.88, up[1], z * 0.46), p(0.7, up[2], z * 0.7)], 0.07, 0.04, 5.0); }
	// ciuffo sulla fronte e sulle guance
	k.paint(tone(c, 1.1)); for z in [-0.22f32, 0.0, 0.22] { k.cone(p(0.25, 0.94, z), p(0.05 + abs(z), 1.36 - abs(z), z * 1.8), 0.17, 0.02, 5.0); }
	k.paint(light); for z in [-1.0f32, 1.0] { for i in to(0.0, 3.0) { k.cone(p(0.1, -0.2 - i * 0.2, z * 0.92), p(-0.35, -0.45 - i * 0.25, z * 1.24), 0.17, 0.02, 5.0); } }
	for z in [-1.0f32, 1.0] {
		k.paint(c);
		match ears {
			0 => { k.cone(p(-0.15, 0.7, z * 0.62), p(-0.25, 0.9 + size, z * 0.85), 0.42, 0.03, 9.0).paint(0xFFC2B8).cone(p(0.03, 0.75, z * 0.62), p(-0.1, 0.72 + size, z * 0.82), 0.27, 0.02, 7.0); }
			1 => { k.ell(p(-0.1, 0.85, z * 0.8), p(size * 0.4, size, size), 4.0).paint(0xFFC2B8).ell(p(0.1, 0.85, z * 0.8), p(size * 0.3, size * 0.65, size * 0.65), 3.0); }
			2 => { k.limb(p(-0.2, 0.8, z * 0.4), p(-0.5, 0.9 + size, z * 0.6), 0.32, 0.2, 10.0).paint(0xFFC2B8).limb(p(-0.02, 1.0, z * 0.4), p(-0.32, 0.8 + size, z * 0.58), 0.18, 0.1, 7.0); }
			_ => {}
		}
	}
}
/// Le teste, per nome.
pub fn head(k: &mut MeshKit, kind: &str) {
	match kind {
		"man" => face(k, SKIN),
		"girl" | "queen" | "braids" => {
			let (hair, line, ribbon) = match kind { "queen" => (0x5A2418, 0x3E160E, 0), "braids" => (0xA4552A, 0x7A3A1A, 0xE23B3B), _ => (0xF2C14E, 0xD9A233, 0x5E94DB) };
			k.iris = if kind == "girl" { 0x3F7FD8 } else { 0x5D7A2E };
			look(k, SKIN, line, kind == "queen");
			if kind == "queen" { k.shiny(0xD8344A, 0.5).ell(p(1.03, -0.56, 0.0), p(0.08, 0.1, 0.2), 3.0); }
			// capelli con la riga, frangia, boccoli e fiocco
			k.shiny(hair, 0.25).ell(p(-0.35, 0.3, 0.0), p(1.05, 1.1, 1.22), 5.0);
			for i in upto(-3.0, 3.0) { k.limb(p(0.35, 1.12 - abs(i) * 0.07, i * 0.2), p(0.88 - abs(i) * 0.06, 0.66 - abs(i) * 0.05, i * 0.3), 0.22, 0.11, 7.0); }
			if kind == "braids" { // trecce con i fiocchi
				for z in [-1.0f32, 1.0] { for i in to(0.0, 5.0) { k.shiny(if i % 2.0 == 0.0 { hair } else { line }, 0.25).ell(p(-0.1 + 0.05 * i, -0.35 - i * 0.36, z * (1.18 + 0.03 * i)), p(0.3, 0.27, 0.27), 3.0); } k.paint(ribbon).ell(p(0.12, -2.0, z * 1.32), p(0.2, 0.12, 0.2), 3.0).cone(p(0.14, -2.0, z * 1.32), p(0.5, -1.86, z * 1.4), 0.05, 0.2, 6.0).cone(p(0.14, -2.0, z * 1.32), p(-0.2, -1.86, z * 1.4), 0.05, 0.2, 6.0).shiny(hair, 0.25).cone(p(0.14, -2.1, z * 1.32), p(0.2, -2.5, z * 1.36), 0.16, 0.04, 6.0); }
				return;
			}
			for z in [-1.0f32, 1.0] { k.tube(&[p(-0.35, 0.4, z * 0.98), p(-0.45, -0.4, z * 1.16), p(-0.62, -1.1, z * 1.0), p(-0.4, -1.65, z * 1.08)], 0.42, 0.3, 9.0).ball(-0.32, -1.75, z * 1.06, 0.34, 3.0); }
			k.paint(line); for z in [-1.0f32, 1.0] { k.tube(&[p(-0.05, 0.2, z * 1.2), p(-0.2, -0.5, z * 1.5), p(-0.35, -1.3, z * 1.36)], 0.05, 0.05, 4.0); }
			if kind == "queen" { return; }
			k.paint(ribbon).tube(&[p(0.12, 0.3, -1.22), p(0.0, 1.05, -0.8), p(-0.05, 1.42, 0.0), p(0.0, 1.05, 0.8), p(0.12, 0.3, 1.22)], 0.12, 0.12, 6.0);
			for s in [-1.0f32, 1.0] { k.cone(p(-0.05, 1.45, s * 0.08), p(-0.05, 1.68, s * 0.72), 0.08, 0.32, 8.0); } k.paint(0x3F6FB5).ball(-0.05, 1.46, 0.0, 0.16, 3.0);
		}
		"beard" => {
			look(k, SKIN, 0xD8D2C6, false);
			k.paint(0xE9E4DA).ell(p(0.5, -0.8, 0.0), p(0.6, 0.6, 0.85), 4.0).ell(p(-0.4, 0.1, 0.0), p(0.85, 0.95, 1.18), 5.0);
			for i in upto(-3.0, 3.0) { k.limb(p(0.8 - abs(i) * 0.1, -0.75, i * 0.24), p(0.78 - abs(i) * 0.16, -1.55 + abs(i) * 0.13, i * 0.2), 0.24, 0.06, 6.0); }
			for z in [-1.0f32, 1.0] { k.tube(&[p(1.14, -0.34, z * 0.08), p(1.12, -0.42, z * 0.36), p(0.95, -0.62, z * 0.66)], 0.13, 0.05, 6.0); }
		}
		"blackbeard" => {
			look(k, 0xE8B07E, 0x2A2230, true);
			k.paint(0x2A2230).ell(p(0.5, -0.85, 0.0), p(0.72, 0.8, 1.0), 4.0).ell(p(-0.35, 0.2, 0.0), p(0.9, 1.0, 1.2), 5.0);
			for i in upto(-3.0, 3.0) { k.limb(p(0.85 - abs(i) * 0.1, -0.85, i * 0.28), p(0.95 - abs(i) * 0.18, -1.95 + abs(i) * 0.2, i * 0.26), 0.27, 0.05, 6.0); }
			for z in [-1.0f32, 1.0] { k.tube(&[p(1.2, -0.34, z * 0.06), p(1.2, -0.44, z * 0.4), p(1.0, -0.28, z * 0.8)], 0.14, 0.04, 6.0); }
			k.shiny(0xF7C52E, 0.9); for a in to(0.0, 8.0) { let (a, b) = (a * PI / 4.0, (a + 1.0) * PI / 4.0); k.rod(p(-0.02, -0.5 + 0.17 * cos(a), -1.17 + 0.17 * sin(a)), p(-0.02, -0.5 + 0.17 * cos(b), -1.17 + 0.17 * sin(b)), 0.045, 4.0); }
		}
		"hook" => {
			k.iris = 0x3F7FD8;
			look(k, 0xF3C79C, 0x2A2230, true);
			k.shiny(0x2A2230, 0.3).ell(p(-0.35, 0.2, 0.0), p(0.95, 1.05, 1.2), 5.0);
			for z in [-1.0f32, 1.0] {
				// boccoli a spirale, baffi arricciati, pizzetto
				for (y, x) in [(-0.3f32, -0.1f32), (-0.75, -0.2), (-1.2, -0.12), (-1.62, 0.0)] { k.ell(p(x, y, z * 1.16), p(0.36, 0.28, 0.32), 3.0); }
				k.tube(&[p(1.2, -0.32, z * 0.06), p(1.24, -0.42, z * 0.5), p(1.12, -0.3, z * 0.95), p(1.1, -0.05, z * 1.08), p(1.16, 0.05, z * 0.95)], 0.1, 0.035, 6.0);
			}
			k.cone(p(0.95, -0.85, 0.0), p(1.1, -1.5, 0.0), 0.2, 0.02, 6.0);
		}
		"witch" => { k.iris = 0xE8B92E; look(k, 0x9CCB6A, 0x3B3546, true); k.paint(0x7FAE50).ball(1.35, -0.02, -0.24, 0.1, 2.0).ball(0.95, -0.75, -0.5, 0.08, 2.0).paint(0x3B3546); for z in [-1.0f32, 1.0] { for i in to(0.0, 4.0) { k.tube(&[p(-0.1 - i * 0.22, 0.2, z * 1.05), p(-0.2 - i * 0.2, -0.8, z * 1.3), p(0.1 - i * 0.25, -1.75 + i * 0.12, z * 1.2)], 0.2, 0.04, 5.0); } } k.paint(0x9CCB6A).cone(p(1.1, -0.1, 0.0), p(2.1, -0.4, 0.0), 0.3, 0.05, 8.0).cone(p(0.7, -0.9, 0.0), p(1.4, -1.25, 0.0), 0.35, 0.05, 8.0).paint(0x3B3546).ell(p(-0.5, -0.1, 0.0), p(0.75, 1.2, 1.2), 4.0); }
		"tin" => {
			k.shiny(0xB9C4CE, 0.8).lathe(&[v(0.0, -1.1), v(1.0, -1.05), v(1.08, 0.0), v(1.0, 0.8), v(0.0, 0.85)], 18.0).cone(p(1.0, -0.1, 0.0), p(1.6, -0.12, 0.0), 0.16, 0.1, 8.0);
			k.shiny(0x8E9AA6, 0.8).cone(p(0.0, 0.8, 0.0), p(0.0, 1.9, 0.0), 1.05, 0.12, 14.0).bx(p(0.85, -0.7, 0.0), p(0.5, 0.35, 1.0), 0.1, 2.0);
			eyes(k, 0.92, 0.25, 0.42, 0.27);
			k.shiny(0x7C8894, 0.8).lathe(&[v(1.05, 0.72), v(1.12, 0.78), v(1.05, 0.86)], 20.0); for i in to(0.0, 9.0) { let a = i * PI * 2.0 / 9.0; k.ball(1.1 * cos(a), 0.6, 1.1 * sin(a), 0.07, 2.0).ball(1.04 * cos(a), -0.9, 1.04 * sin(a), 0.07, 2.0); }
			for z in [-1.0f32, 1.0] { k.cone(p(0.0, 0.05, z * 1.0), p(0.0, 0.05, z * 1.25), 0.3, 0.24, 12.0); }
			k.paint(0x4A5460).tube(&[p(1.0, -0.42, -0.4), p(1.08, -0.52, 0.0), p(1.0, -0.42, 0.4)], 0.05, 0.05, 5.0);
		}
		"straw" => { look(k, 0xF0D9A0, 0x8A5A30, false); k.paint(0x8A5A30); for i in to(0.0, 7.0) { let q = i / 3.0 - 1.0; k.rod(p(0.93 - 0.18 * q * q, 0.88 - 0.05 * q * q, q * 0.62), p(0.99 - 0.18 * q * q, 0.72 - 0.05 * q * q, q * 0.62), 0.035, 4.0); } k.paint(0xE0B040); for i in to(0.0, 9.0) { let a = i * 0.7; k.cone(p(0.3 * cos(a), -0.9, 0.9 * sin(a)), p(0.7 * cos(a), -1.6, 1.4 * sin(a)), 0.12, 0.02, 4.0); } }
		"wood" => { k.iris = 0x3F7FD8; look(k, 0xE8B87A, 0x8A5A30, false); k.paint(0xCF9A5C); for z in [-1.0f32, 1.0] { k.tube(&[p(0.6, -0.55, z * 0.86), p(0.75, -0.95, z * 0.6)], 0.035, 0.035, 4.0); } k.paint(0x2B2430).ell(p(-0.35, 0.35, 0.0), p(0.92, 0.95, 1.14), 4.0); k.paint(0xE8B87A).cone(p(1.1, -0.1, 0.0), p(2.6, -0.02, 0.0), 0.17, 0.09, 8.0); }
		"ogre" => { k.paint(0xFFF6DE); for z in [-1.0f32, 1.0] { k.cone(p(1.0, -0.62, z * 0.3), p(1.2, -0.2, z * 0.34), 0.11, 0.02, 5.0); } look(k, 0xE59A6A, 0x7A2A1A, true); k.paint(0x7A2A1A).ell(p(0.6, -0.95, 0.0), p(0.9, 1.1, 1.15), 4.0).ell(p(-0.4, 0.3, 0.0), p(1.0, 1.1, 1.3), 4.0).bx(p(1.05, 0.55, 0.0), p(0.3, 0.2, 1.6), 0.08, 2.0); }
		"moonman" => { k.paint(0xB7E07A).ell(V3::ZERO, p(1.0, 1.25, 1.0), 5.0); eyes(k, 0.75, 0.2, 0.45, 0.4); k.paint(0x8DBB52); for z in [-1.0f32, 1.0] { k.tube(&[p(0.0, 1.1, z * 0.4), p(0.1, 1.8, z * 0.6), p(0.4, 2.1, z * 0.7)], 0.1, 0.07, 5.0).ball(0.45, 2.15, z * 0.7, 0.2, 2.0); } }
		"diver" => { k.shiny(0xC98A3A, 0.8).ball(0.0, 0.0, 0.0, 1.35, 6.0).shiny(0x9FE3F2, 0.9).ell(p(1.0, 0.05, 0.0), p(0.45, 0.7, 0.75), 4.0).shiny(0x8A5A20, 0.7); for z in [-1.0f32, 1.0] { k.ell(p(0.2, 0.1, z * 1.2), p(0.45, 0.45, 0.25), 3.0); } }
		"clown" => { look(k, 0xFFFFFF, 0x3F6FB5, false); k.paint(0x5EC2E8); for z in [-1.0f32, 1.0] { k.cone(p(0.9, 0.5, z * 0.42), p(0.72, 0.95, z * 0.46), 0.14, 0.02, 5.0); } k.shiny(0xE23B3B, 0.4).tube(&[p(0.92, -0.34, -0.52), p(1.02, -0.6, -0.26), p(1.05, -0.66, 0.0), p(1.02, -0.6, 0.26), p(0.92, -0.34, 0.52)], 0.12, 0.12, 6.0); k.shiny(0xFF3B3B, 0.7).ball(1.25, -0.12, 0.0, 0.36, 3.0).paint(0xFF8A1E); for z in [-1.0f32, 1.0] { k.ball(-0.1, 0.4, z * 1.2, 0.6, 3.0); } k.ball(-0.5, 0.9, 0.0, 0.6, 3.0); }
		"boyhat" => { // i capelli che escono da sotto il cappello
			look(k, SKIN, 0x4A2F22, false);
			k.shiny(0x4A2F22, 0.2).ell(p(-0.32, 0.12, 0.0), p(0.9, 0.86, 1.13), 5.0);
			for z in [-1.0f32, 1.0] { k.limb(p(0.35, 0.4, z * 0.98), p(0.42, -0.1, z * 1.04), 0.16, 0.05, 6.0); }
			for i in upto(-2.0, 2.0) { k.limb(p(0.8, 0.48, i * 0.2), p(1.0 - abs(i) * 0.05, 0.62 - abs(i) * 0.05, i * 0.24), 0.1, 0.05, 5.0); }
		}
		"boy" => {
			look(k, SKIN, 0x4A2F22, false);
			k.shiny(0x4A2F22, 0.2).ell(p(-0.3, 0.35, 0.0), p(1.0, 1.0, 1.18), 5.0);
			// ciocche una per una
			for i in to(0.0, 9.0) { let a = i * PI * 2.0 / 9.0; k.tube(&[p(0.25 * cos(a) - 0.1, 1.28, 0.3 * sin(a)), p(0.62 * cos(a) - 0.05, 1.3, 0.72 * sin(a)), p(0.92 * cos(a) - 0.05, 0.92, 1.05 * sin(a))], 0.26, 0.09, 6.0); }
			for (z, d) in [(-0.45f32, 0.12f32), (-0.1, -0.1), (0.3, -0.2)] { k.tube(&[p(0.2, 1.3, z * 0.6), p(0.8, 1.12, z), p(1.0, 0.72, z + d)], 0.24, 0.05, 6.0); }
			k.paint(0xE59A72); for z in [-1.0f32, 1.0] { for (x, y, q) in [(1.02f32, -0.12f32, 0.42f32), (0.98, -0.2, 0.56), (0.92, -0.08, 0.66)] { k.ball(x, y, z * q, 0.035, 1.0); } }
		}
		"fox" => { k.mean = true; k.iris = 0xE8A82E; snout(k, 0xE8792B, (0.75, 0.42, 0xFFF1DE), 0, 0.8); }
		"wolf" => { k.mean = true; k.iris = 0xF2C53A; snout(k, 0x8B8F9C, (0.8, 0.45, 0xC9CBD3), 0, 0.7); k.paint(0xFFFFFF); for z in [-1.0f32, 1.0] { k.cone(p(1.45, -0.56, z * 0.22), p(1.5, -0.92, z * 0.22), 0.09, 0.01, 4.0); } }
		"weasel" => { k.mean = true; snout(k, 0xA8662F, (0.45, 0.4, 0xFFF1DE), 1, 0.38); bristles(k, 0.45); },
		"stoat" => { k.mean = true; snout(k, 0xD9C19A, (0.45, 0.4, 0xFFFFFF), 1, 0.38); bristles(k, 0.45); },
		"rat" => { snout(k, 0x7E7A86, (0.7, 0.4, 0xB8B4BE), 1, 0.55); bristles(k, 0.7); },
		"blackrat" => { k.mean = true; k.iris = 0xE23B3B; snout(k, 0x3A3743, (0.75, 0.4, 0x6B6775), 1, 0.55); bristles(k, 0.75); },
		"mouse" => { snout(k, 0xB98D62, (0.45, 0.36, 0xF1DCC2), 1, 0.7); bristles(k, 0.45); },
		"mole" => snout(k, 0x3D3A48, (0.6, 0.45, 0xF0A8A0), 3, 0.0),
		"bear" => snout(k, 0x8A5A34, (0.4, 0.55, 0xD9A873), 1, 0.45),
		"rabbit" => { snout(k, 0xC89B6C, (0.2, 0.45, 0xF4E3CC), 2, 1.5); teeth(k); bristles(k, 0.2); },
		"whiterabbit" => { k.iris = 0xE86A8A; snout(k, 0xFFFFFF, (0.2, 0.45, 0xFFE9E4), 2, 1.6); teeth(k); bristles(k, 0.2); },
		"cat" => { k.iris = 0x5DAE4A; snout(k, 0xD98A3C, (0.0, 0.42, 0xFFF1DE), 0, 0.6); whiskers(k); }
		"whitecat" => { k.iris = 0x4FB4F2; snout(k, 0xFBFBFF, (0.0, 0.42, 0xFFFFFF), 0, 0.6); whiskers(k); }
		"blackcat" => { k.iris = 0xF2C53A; snout(k, 0x4A4654, (0.0, 0.42, 0x8C8896), 0, 0.6); whiskers(k); }
		"tiger" => {
			k.mean = true; k.iris = 0xF2C53A; snout(k, 0xF39A2B, (0.3, 0.6, 0xFFF1DE), 1, 0.4);
			whiskers(k);
			k.paint(0x2B2430);
			for z in [-1.0f32, 1.0] { for i in to(0.0, 3.0) { k.limb(p(0.35 - i * 0.4, 0.95 - i * 0.05, z * 0.25), p(0.3 - i * 0.45, 0.55, z * 0.9), 0.1, 0.05, 5.0); } }
		}
		"lion" => { k.paint(0xB5651D); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.ball(-0.35, 1.05 * sin(a), 1.1 * cos(a), 0.6, 3.0); } snout(k, 0xE8B04A, (0.3, 0.55, 0xFFE9C2), 1, 0.35); }
		"monkey" => {
			snout(k, 0x8A5A34, (0.12, 0.62, 0xF0C79A), 1, 0.5);
			k.paint(0xF0C79A).ell(p(0.55, 0.3, 0.0), p(0.5, 0.45, 0.8), 3.0);
			eyes(k, 0.98, 0.32, 0.36, 0.25);
		}
		"donkey" => { snout(k, 0x9A94A3, (0.85, 0.55, 0xE6E1EA), 2, 1.3); k.paint(0x4A4654).limb(p(-0.3, 1.0, 0.0), p(-1.0, 0.0, 0.0), 0.3, 0.25, 6.0); }
		"toad" => {
			k.paint(0x7FA84A).ell(p(0.0, -0.15, 0.0), p(1.25, 0.95, 1.35), 5.0).paint(0xE8E2A0).ell(p(0.35, -0.5, 0.0), p(1.0, 0.55, 1.1), 4.0).paint(0x4F6E2A).tube(&[p(0.85, -0.35, -0.95), p(1.32, -0.25, 0.0), p(0.85, -0.35, 0.95)], 0.07, 0.07, 5.0).paint(0x7FA84A);
			for z in [-1.0f32, 1.0] { k.ball(0.35, 0.75, z * 0.6, 0.42, 3.0); }
			eyes(k, 0.6, 0.8, 0.6, 0.32);
		}
		"cricket" => { k.paint(0x8DBB4A).ell(V3::ZERO, p(1.0, 1.05, 0.95), 5.0); eyes(k, 0.75, 0.15, 0.42, 0.33); k.paint(0x4F6E2A).tube(&[p(1.0, -0.45, -0.3), p(1.05, -0.55, 0.0), p(1.0, -0.45, 0.3)], 0.05, 0.05, 5.0); for z in [-1.0f32, 1.0] { k.tube(&[p(0.2, 0.9, z * 0.3), p(0.4, 1.9, z * 0.7), p(1.0, 2.5, z * 0.9)], 0.06, 0.04, 5.0); } }
		"crow" => bird_head(k, 0x2E2C3A, 0xF2A72E),
		_ => face(k, SKIN),
	}
}
/// Baffi per i musi lunghi.
fn bristles(k: &mut MeshKit, len: f32) { k.paint(0xF4F4F8); for z in [-1.0f32, 1.0] { for i in to(0.0, 3.0) { k.rod(p(0.8 + len, -0.36, z * 0.25), p(0.55 + len, -0.62 + i * 0.32, z * 1.35), 0.022, 4.0); } } }
fn teeth(k: &mut MeshKit) { k.paint(0xFFFFFF); for z in [-0.1f32, 0.1] { k.bx(p(1.28, -0.68, z), p(0.1, 0.32, 0.17), 0.04, 2.0); } }
fn whiskers(k: &mut MeshKit) { k.paint(0xF4F4F8); for z in [-1.0f32, 1.0] { for y in [-0.45, -0.3, -0.15] { k.rod(p(0.85, y, z * 0.3), p(0.75, y * 1.4 + 0.1, z * 1.6), 0.025, 4.0); } } }
fn bird_head(k: &mut MeshKit, c: i32, beak: i32) {
	k.paint(c).ball(0.0, 0.0, 0.0, 1.0, 5.0).shiny(beak, 0.4).cone(p(0.75, -0.02, 0.0), p(2.0, -0.25, 0.0), 0.36, 0.04, 8.0).cone(p(0.7, -0.28, 0.0), p(1.7, -0.36, 0.0), 0.26, 0.03, 8.0).paint(c);
	eyes(k, 0.7, 0.25, 0.42, 0.28);
}
pub fn hat(k: &mut MeshKit, kind: &str) {
	crate::detail::hat(k, kind);
	match kind {
		"top" => { k.shiny(0x2B2836, 0.3).lathe(&[v(1.55, 0.72), v(1.6, 0.8), v(0.95, 0.86), v(0.9, 2.2), v(1.0, 2.35), v(0.0, 2.38)], 18.0).paint(0xD8344A).lathe(&[v(0.97, 0.88), v(0.97, 1.2)], 18.0); }
		"cone" => { k.paint(0x2F2A3D).lathe(&[v(1.7, 0.6), v(1.72, 0.7), v(0.95, 0.85), v(0.5, 2.1), v(0.0, 3.3)], 16.0).paint(0x8A5BC2).lathe(&[v(0.98, 0.84), v(0.85, 1.2)], 16.0); }
		"straw" => { k.paint(0xE8C04E).lathe(&[v(1.8, 0.55), v(1.8, 0.66), v(0.95, 0.75), v(0.75, 1.5), v(0.0, 1.62)], 16.0).paint(0xC0392B).lathe(&[v(0.98, 0.74), v(0.92, 1.0)], 16.0); }
		"bandana" => { k.paint(0xD8344A).lathe(&[v(1.2, 0.3), v(1.12, 0.75), v(0.75, 1.1), v(0.0, 1.22)], 18.0).limb(p(-1.0, 0.4, 0.2), p(-1.7, 0.0, 0.4), 0.3, 0.1, 6.0); }
		"pirate" => { k.paint(0x2B2836).ell(p(0.0, 0.9, 0.0), p(1.0, 0.75, 1.0), 4.0).tube(&[p(0.3, 1.1, -1.7), p(0.75, 0.85, 0.0), p(0.3, 1.1, 1.7)], 0.45, 0.45, 8.0).tube(&[p(0.3, 1.1, 1.7), p(-1.2, 1.0, 0.0), p(0.3, 1.1, -1.7)], 0.45, 0.45, 8.0).paint(0xFFFFFF).ball(1.15, 1.0, 0.0, 0.25, 3.0).paint(0xF7D04A).tube(&[p(-0.3, 1.2, 0.6), p(-0.6, 2.4, 1.0), p(-1.4, 2.5, 1.3)], 0.22, 0.05, 6.0); }
		"soldier" => { k.shiny(0x2F62B8, 0.3).lathe(&[v(1.18, 0.45), v(1.12, 0.6), v(1.05, 2.0), v(1.15, 2.1), v(0.0, 2.15)], 18.0).shiny(0xF7D04A, 0.6).ball(1.05, 1.3, 0.0, 0.25, 3.0).paint(0x23273A).bx(p(1.15, 0.55, 0.0), p(0.8, 0.12, 1.5), 0.05, 2.0); }
		"bicorne" => { k.paint(0x2B2836).ell(p(0.0, 0.95, 0.0), p(0.7, 0.95, 1.9), 5.0).paint(0xF7D04A).ball(0.65, 1.0, 0.0, 0.22, 3.0); }
		"crown" => { k.shiny(0xF7C52E, 0.8).lathe(&[v(1.0, 0.65), v(1.08, 1.2), v(0.98, 1.2), v(0.92, 0.7)], 18.0); for i in to(0.0, 7.0) { let a = i * PI * 2.0 / 7.0; k.cone(p(1.03 * cos(a), 1.15, 1.03 * sin(a)), p(1.12 * cos(a), 1.75, 1.12 * sin(a)), 0.2, 0.03, 5.0); } }
		"bonnet" => bonnet(k),
		"feather" => { k.paint(0x3F9A4A).lathe(&[v(1.35, 0.45), v(1.3, 0.62), v(1.05, 0.7), v(0.8, 1.3), v(0.0, 1.6)], 16.0).cone(p(0.6, 0.7, 0.0), p(2.0, 0.75, 0.0), 0.7, 0.05, 8.0).paint(0xE23B3B).tube(&[p(-0.4, 0.9, -0.9), p(-1.1, 1.7, -1.0), p(-1.9, 2.0, -1.0)], 0.2, 0.05, 6.0); }
		"paper" => { k.paint(0xFFF6DE).cone(p(-0.1, 0.55, 0.0), p(-0.3, 2.9, 0.0), 1.2, 0.05, 14.0).paint(0xE23B3B).lathe(&[v(1.2, 0.5), v(1.26, 0.6), v(1.12, 0.85)], 14.0); }
		"gnome" => { k.paint(0xE23B3B).lathe(&[v(1.18, 0.4), v(1.1, 0.9), v(0.7, 1.6)], 14.0).tube(&[p(0.0, 1.4, 0.0), p(-0.4, 2.2, 0.0), p(-1.1, 2.6, 0.0)], 0.7, 0.12, 8.0).paint(0xFFFFFF).ball(-1.2, 2.6, 0.0, 0.26, 3.0); }
		"cap" => { k.paint(0x3F6FB5).lathe(&[v(1.2, 0.42), v(1.1, 0.85), v(0.6, 1.2), v(0.0, 1.25)], 18.0).bx(p(1.25, 0.45, 0.0), p(1.0, 0.13, 1.6), 0.4, 3.0); }
		"captain" => { k.paint(0x23305E).lathe(&[v(1.1, 0.5), v(1.25, 0.95), v(1.2, 1.15), v(0.0, 1.25)], 18.0).shiny(0xF7D04A, 0.6).lathe(&[v(1.13, 0.5), v(1.16, 0.65)], 18.0).paint(0x15161C).bx(p(1.2, 0.48, 0.0), p(0.8, 0.12, 1.5), 0.4, 3.0); }
		"nightcap" => { k.paint(0xF4F4FF).lathe(&[v(1.18, 0.35), v(1.1, 0.8), v(0.7, 1.2), v(0.4, 1.4)], 16.0).tube(&[p(0.0, 1.3, 0.0), p(-0.7, 1.6, 0.0), p(-1.4, 1.1, 0.0)], 0.5, 0.15, 8.0).paint(0x8FC3FF).ball(-1.5, 0.9, 0.0, 0.28, 3.0); }
		_ => {}
	}
}
fn bonnet(k: &mut MeshKit) {
	k.paint(0xFFFFFF).lathe(&[v(1.35, 0.35), v(1.5, 0.45), v(1.2, 0.7), v(1.25, 1.2), v(0.8, 1.75), v(0.0, 1.9)], 18.0);
	for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.ball(1.4 * cos(a), 0.42, 1.4 * sin(a), 0.22, 2.0); }
	k.paint(0x8FC3FF).lathe(&[v(1.24, 0.66), v(1.27, 0.95)], 18.0);
}

/// Oggetti che si trovano nelle casse, centrati nell'origine e grandi circa 4.
pub fn item(k: &mut MeshKit, i: i32) {
	crate::detail::item(k, i);
	match i {
		1 => props::rock(k), 2 => props::coin(k), 3 => props::can_plain(k), 4 => props::umbrella(k), 6 => props::barrel(k), 7 => props::bomb(k),
		8 => { // chiave d'oro
			k.shiny(0xF7C52E, 0.9).rod(p(0.0, -1.8, 0.0), p(0.0, 0.6, 0.0), 0.2, 10.0).bx(p(0.5, -1.6, 0.0), p(0.8, 0.3, 0.3), 0.06, 2.0).bx(p(0.4, -1.0, 0.0), p(0.6, 0.3, 0.3), 0.06, 2.0);
			for a in to(0.0, 12.0) { let (a, b) = (a * PI / 6.0, (a + 1.0) * PI / 6.0); k.limb(p(0.75 * cos(a), 1.2 + 0.75 * sin(a), 0.0), p(0.75 * cos(b), 1.2 + 0.75 * sin(b), 0.0), 0.22, 0.22, 7.0); }
		}
		9 => { // mazza-fenicottero
			k.paint(0xFF8FB0).tube(&[p(0.6, 1.2, 0.0), p(0.1, 1.5, 0.0), p(-0.2, 1.0, 0.0), p(0.1, 0.3, 0.0), p(-0.1, -0.3, 0.0)], 0.22, 0.26, 8.0).ell(p(-0.3, -0.7, 0.0), p(0.9, 0.62, 0.6), 4.0);
			k.rod(p(-0.4, -1.1, -0.1), p(-0.5, -2.0, -0.1), 0.08, 5.0).rod(p(-0.1, -1.1, 0.1), p(0.0, -2.0, 0.1), 0.08, 5.0).ball(0.65, 1.2, 0.0, 0.38, 3.0).paint(0x2B2836).cone(p(0.95, 1.1, 0.0), p(1.6, 0.75, 0.0), 0.2, 0.05, 6.0).paint(0xFFFFFF).ball(0.75, 1.35, -0.3, 0.12, 2.0);
		}
		10 => { // polvere di fata
			k.shiny(0xBFE9FF, 0.9).lathe(&[v(0.0, -1.7), v(1.1, -1.6), v(1.3, -0.7), v(0.9, 0.3), v(0.45, 0.7), v(0.5, 1.1), v(0.0, 1.1)], 16.0).paint(0xC98A4A).cone(p(0.0, 1.0, 0.0), p(0.0, 1.6, 0.0), 0.42, 0.5, 10.0);
			for (x, y) in [(-0.5, -0.8), (0.4, -1.1), (0.2, -0.3), (1.3, 0.9), (-1.2, 0.8), (0.9, 1.7)] { k.at(x, y, -1.3, 0.0, 0.0, 0.0); props::star(k.paint(0xFFD94A), 0.36, 0.12); k.origin(); }
		}
		11 => { // sveglia
			k.shiny(0xE8392E, 0.7).cone(p(0.0, 0.0, 0.5), p(0.0, 0.0, -0.4), 1.5, 1.5, 24.0).paint(0xFFFFFF).cone(p(0.0, 0.0, -0.3), p(0.0, 0.0, -0.5), 1.25, 1.25, 24.0).paint(0x6B7686); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.rod(p(1.0 * cos(a), 1.0 * sin(a), -0.52), p(1.14 * cos(a), 1.14 * sin(a), -0.52), if i % 3.0 == 0.0 { 0.06 } else { 0.03 }, 4.0); }
			k.shiny(0xF7C52E, 0.8).ball(0.0, 0.0, -0.62, 0.13, 3.0).tube(&[p(-0.5, 1.8, 0.0), p(0.0, 2.2, 0.0), p(0.5, 1.8, 0.0)], 0.08, 0.08, 5.0).paint(DARK).limb(p(0.0, 0.0, -0.6), p(0.0, 0.85, -0.6), 0.08, 0.05, 5.0).limb(p(0.0, 0.0, -0.6), p(0.6, -0.2, -0.6), 0.08, 0.05, 5.0);
			for s in [-1.0f32, 1.0] { k.shiny(0xF7C52E, 0.8).ell(p(s * 0.85, 1.55, 0.0), p(0.6, 0.42, 0.5), 4.0).paint(DARK).limb(p(s * 0.9, -1.2, 0.0), p(s * 1.3, -1.8, 0.0), 0.16, 0.12, 6.0); }
		}
		12 => { // secchio d'acqua
			k.shiny(0xA9B4C2, 0.7).lathe(&[v(0.0, -1.7), v(1.1, -1.7), v(1.6, 0.6), v(1.45, 0.6), v(1.4, 0.3)], 20.0).shiny(0x4FB4F2, 0.9).lathe(&[v(1.46, 0.35), v(0.0, 0.42)], 20.0).shiny(0x6E7886, 0.6).tube(&[p(-1.5, 0.5, 0.0), p(-1.1, 1.5, 0.0), p(0.0, 1.9, 0.0), p(1.1, 1.5, 0.0), p(1.5, 0.5, 0.0)], 0.09, 0.09, 6.0);
			k.shiny(0x4FB4F2, 0.9).ell(p(1.5, -0.2, -0.4), p(0.2, 0.4, 0.2), 3.0);
		}
		13 => { // oliatore
			k.shiny(0xD8344A, 0.7).lathe(&[v(0.0, -1.7), v(1.3, -1.7), v(1.3, -0.7), v(0.5, 0.2), v(0.3, 0.4), v(0.0, 0.4)], 18.0).shiny(0xA9B4C2, 0.8).tube(&[p(0.0, 0.3, 0.0), p(0.5, 1.2, 0.0), p(1.7, 1.7, 0.0)], 0.2, 0.08, 8.0).shiny(0xA9B4C2, 0.8).tube(&[p(-1.2, -0.9, 0.0), p(-1.8, -0.3, 0.0), p(-0.9, 0.1, 0.0)], 0.12, 0.12, 6.0).shiny(0x3A2A10, 0.9).ell(p(1.9, 1.3, 0.0), p(0.14, 0.25, 0.14), 3.0);
		}
		14 => { // pepe
			k.shiny(0xE8ECF2, 0.8).lathe(&[v(0.0, -1.7), v(1.0, -1.7), v(0.85, 0.4), v(0.95, 0.5), v(0.8, 1.2), v(0.0, 1.45)], 16.0).paint(0x4A4654).lathe(&[v(1.0, -1.0), v(0.94, -0.2)], 16.0).paint(DARK);
			for (x, y) in [(0.0, 1.5), (0.35, 1.4), (-0.35, 1.4), (1.3, 1.0), (1.6, 0.4), (-1.3, 1.2), (-1.5, 0.3), (1.2, 1.7)] { k.ball(x, y, -0.3, 0.12, 2.0); }
		}
		15 => { // fiore rosso
			k.paint(0x7A5230).limb(p(-0.7, -1.8, 0.0), p(0.0, 0.0, 0.0), 0.2, 0.28, 8.0);
			for (c, s) in [(0xFF3D14, 1.0), (0xFF8A1E, 0.75), (0xFFD94A, 0.45)] { k.at(0.1, -0.2, -(1.0 - s) * 0.9, 0.0, 0.0, 0.0); props::flame(k, c, 0.85 * s, 2.3 * s); k.origin(); }
		}
		16 => { k.shiny(0xFFD93A, 0.4); for i in to(0.0, 3.0) { let a = i * 0.45 - 0.45; k.tube(&[p(0.0, 1.5, i * 0.2 - 0.2), p(-0.9 + a, 0.8, i * 0.2 - 0.2), p(-1.0 + a * 1.6, -0.5, i * 0.2 - 0.2), p(-0.3 + a * 1.8, -1.5, i * 0.2 - 0.2)], 0.38, 0.22, 8.0); } k.paint(0x6B4A22).limb(p(0.0, 1.5, 0.0), p(0.3, 1.9, 0.0), 0.22, 0.15, 6.0); }
		17 => { k.at(0.0, -1.1, 0.0, -12.0, 0.0, 0.0); bonnet(k); k.origin(); }
		18 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -30.0).paint(0x8A5A30).limb(p(0.0, -1.9, 0.0), p(0.0, 1.3, 0.0), 0.22, 0.62, 10.0).paint(0xB98652).ball(0.45, 1.0, -0.4, 0.18, 2.0).ball(-0.35, 0.5, -0.4, 0.16, 2.0).paint(0x5E3A1C).cone(p(0.0, -1.7, 0.0), p(0.0, -1.0, 0.0), 0.3, 0.33, 10.0).origin(); }
		19 => { // pesce rosso
			k.shiny(0xFF8A1E, 0.6).ell(p(0.3, 0.0, 0.0), p(1.3, 0.8, 0.55), 5.0).cone(p(-0.8, 0.0, 0.0), p(-1.9, 0.0, 0.0), 0.25, 0.9, 8.0).shiny(0xFFB95A, 0.5).ell(p(0.2, 0.85, 0.0), p(0.6, 0.35, 0.12), 3.0).ell(p(0.1, -0.3, -0.55), p(0.4, 0.22, 0.12), 3.0);
			k.paint(0xFFFFFF).ball(1.05, 0.2, -0.42, 0.24, 3.0).paint(DARK).ball(1.13, 0.2, -0.6, 0.12, 2.0);
		}
		20 => { // giacchetta blu
			k.paint(0x3F7FD8).lathe(&[v(1.25, -1.6), v(1.1, -0.5), v(1.05, 0.6), v(0.75, 1.2), v(0.45, 1.3)], 16.0);
			for s in [-1.0f32, 1.0] { k.limb(p(s * 0.85, 0.85, 0.0), p(s * 1.7, -0.5, -0.1), 0.42, 0.34, 9.0); }
			k.paint(0x2C5CA6).limb(p(0.0, 1.0, -1.0), p(0.0, -1.5, -1.25), 0.07, 0.07, 5.0).shiny(0xF7C52E, 0.8);
			for y in [0.5, -0.2, -0.9] { k.ball(0.3, y, -1.12 - (0.5 - y) * 0.09, 0.15, 2.0); }
		}
		21 => { // arpione
			k.at(0.0, 0.0, 0.0, 0.0, 0.0, -40.0).paint(0xA9764C).rod(p(0.0, -2.0, 0.0), p(0.0, 0.9, 0.0), 0.14, 8.0).shiny(0xC9D2DC, 0.9).cone(p(0.0, 0.8, 0.0), p(0.0, 2.2, 0.0), 0.35, 0.02, 8.0).cone(p(-0.2, 1.1, 0.0), p(-0.75, 0.5, 0.0), 0.18, 0.02, 6.0).cone(p(0.2, 1.1, 0.0), p(0.75, 0.5, 0.0), 0.18, 0.02, 6.0);
			k.paint(0xF4EBDD); for i in to(0.0, 4.0) { k.lathe(&[v(0.15, -0.9 + i * 0.22), v(0.24, -0.8 + i * 0.22), v(0.15, -0.7 + i * 0.22)], 8.0); } k.origin();
		}
		22 => { // polvere da sparo
			k.paint(0x9A5A2E).lathe(&[v(0.0, -1.6), v(1.1, -1.6), v(1.4, 0.0), v(1.1, 1.4), v(0.0, 1.4)], 16.0).shiny(0x4A4654, 0.6);
			for y in [-1.0, 0.8] { k.lathe(&[v(1.2, y - 0.15), v(1.4, y), v(1.2, y + 0.15)], 16.0); }
			k.paint(0xFFF1DE).bx(p(0.0, -0.1, -1.36), p(1.5, 0.9, 0.12), 0.1, 2.0).paint(0xD8344A).pixels(&["#.#.#", ".#.#.", "#.#.#"], -0.5, 0.25, 0.2, -1.5, -1.4).paint(0xF4EBDD).tube(&[p(0.0, 1.4, 0.0), p(0.3, 1.8, 0.0), p(0.8, 1.7, 0.0)], 0.08, 0.06, 5.0).paint(0xFFD94A).ball(0.85, 1.7, 0.0, 0.2, 2.0);
		}
		23 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -50.0).shiny(0xC98A4A, 0.6).lathe(&[v(0.0, -2.0), v(0.3, -2.0), v(0.26, 1.2), v(0.34, 1.4), v(0.3, 2.0), v(0.0, 2.0)], 12.0).paint(0x3A2110); for y in to(0.0, 6.0) { k.ball(0.0, -1.5 + y * 0.42, -0.26, 0.11, 2.0); } k.shiny(0xF7C52E, 0.8).lathe(&[v(0.28, -1.8), v(0.36, -1.7), v(0.28, -1.6)], 12.0).origin(); }
		24 => { // pannocchia
			k.at(0.0, 0.0, 0.0, 0.0, 0.0, -18.0).shiny(0xFFD02E, 0.4);
			for r in to(0.0, 9.0) { for a in to(0.0, 9.0) { let y = -1.2 + r * 0.33; let q = 0.72 * (1.0 - ((r - 3.0) / 8.0).powi(2)); let a = (a + (r % 2.0) * 0.5) * PI * 2.0 / 9.0; k.ell(p(q * cos(a), y, q * sin(a)), p(0.26, 0.2, 0.26), 2.0); } }
			k.paint(0x7CB342); for s in [-1.0f32, 1.0] { k.tube(&[p(0.0, -1.9, 0.0), p(s * 0.9, -1.0, -0.2), p(s * 1.15, 0.5, -0.3)], 0.45, 0.06, 7.0); } k.origin();
		}
		25 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -20.0).shiny(0xF7C52E, 0.9).rod(p(0.0, -2.0, 0.0), p(0.0, 0.6, 0.0), 0.15, 9.0).ball(0.0, -2.0, 0.0, 0.25, 3.0).att(p(-0.2, 1.1, 0.0), euler(0.0, 0.0, 0.0)); k.at(0.4, 1.15, 0.0, 0.0, 0.0, -20.0); props::star(k.shiny(0xFFE86B, 0.8), 1.1, 0.4); k.origin(); }
		26 => { // pietra di luna: un cristallo pallido con uno spicchio che brilla
			k.shiny(0xBFD8F7, 0.95).cone(p(0.0, 0.2, 0.0), p(0.0, 1.9, 0.0), 1.15, 0.05, 6.0).cone(p(0.0, 0.2, 0.0), p(0.0, -1.7, 0.0), 1.15, 0.05, 6.0).shiny(0x8FA9E0, 0.9).cone(p(-0.95, -0.7, 0.2), p(-1.5, 0.7, 0.2), 0.5, 0.04, 6.0).cone(p(0.95, -0.7, 0.2), p(1.55, 0.4, 0.2), 0.45, 0.04, 6.0);
			k.paint(0xFFF3A0).tube(&[p(0.35, 0.95, -1.05), p(-0.35, 0.65, -1.2), p(-0.5, 0.1, -1.22), p(-0.3, -0.45, -1.18), p(0.4, -0.7, -1.02)], 0.2, 0.12, 7.0);
		}
		_ => props::bomb(k),
	}
}
