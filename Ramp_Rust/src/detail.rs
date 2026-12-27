//! I particolari che si aggiungono alle forme grandi: venature, chiodi, squame, cuciture, finestre.
//! Le scenografie si guardano da davanti (z negativa); nei varchi girati verso chi arriva il davanti è z positiva.
#![allow(clippy::all)]
use crate::math::*;
use crate::meshkit::*;
use crate::props;

/// Solchi della corteccia lungo un tronco dritto, più qualche nodo e le radici.
fn bark(k: &mut MeshKit, color: i32, a: V3, b: V3, ra: f32, rb: f32, roots: bool) {
	let mut r = Seeded::new((b.y * 7.0) as i32);
	for i in upto(-3.0, 3.0) {
		let q = i * 0.42 - PI / 2.0;
		let (s, e) = (r.range(0.02, 0.4), r.range(0.55, 0.96));
		let at = |t: f32, w: f32| { let c = lerp3(a, b, t); let u = lerp(ra, rb, t) * 1.0; c + p(u * cos(q + w), 0.0, u * sin(q + w)) };
		k.paint(tone(color, 0.72)).tube(&[at(s, 0.0), at((s * 2.0 + e) / 3.0, 0.07), at((s + e * 2.0) / 3.0, -0.07), at(e, 0.02)], 0.09, 0.03, 4.0);
	}
	let n = lerp3(a, b, 0.62); let u = lerp(ra, rb, 0.62);
	k.paint(tone(color, 0.6)).ell(n + p(u * 0.3, 0.0, -u * 0.95), p(u * 0.3, u * 0.42, 0.12), 3.0).paint(tone(color, 0.85)).ell(n + p(u * 0.3, 0.0, -u * 1.0), p(u * 0.17, u * 0.27, 0.12), 3.0);
	if roots { k.paint(tone(color, 0.94)); for (x, z) in [(-1.0f32, -0.5f32), (-0.35, -1.0), (0.5, -0.95), (1.0, -0.3)] { k.tube(&[a + p(x * ra * 0.6, ra * 0.8, z * ra * 0.6), a + p(x * ra * 1.2, ra * 0.25, z * ra * 1.15), a + p(x * ra * 1.75, -0.05, z * ra * 1.6)], ra * 0.3, 0.06, 6.0); } }
}
/// Foglioline sparse sulla parte visibile di una chioma ellittica.
fn leaves(k: &mut MeshKit, c: V3, r: V3, n: usize, size: f32, color: i32, seed: i32) {
	let mut s = Seeded::new(seed);
	for _ in 0..n {
		let d = p(s.range(-1.0, 1.0), s.range(-0.7, 1.0), s.range(-1.0, 0.1)).norm();
		k.paint(vary(&mut s, color, 0.22)).att(c + d.mul_each(r), Q::from_to(V3::UP, (d + p(0.0, 0.0, -0.5)).norm()) * Q::rot_y(s.range(0.0, 360.0))).ell(V3::ZERO, p(size, size * 0.16, size * 0.5), 2.0);
	}
	k.origin();
}
/// Ciuffi d'erba e sassolini al piede delle cose.
fn foot(k: &mut MeshKit, w: f32, z: f32, color: i32, seed: i32) {
	let mut s = Seeded::new(seed);
	for _ in 0..(w * 1.6) as i32 {
		let x = s.range(-w, w);
		for q in upto(-1.0, 1.0) { k.paint(vary(&mut s, color, 0.16)).cone(p(x + q * 0.12, 0.0, z), p(x + q * 0.42, s.range(0.6, 1.25), z - 0.1), 0.1, 0.01, 4.0); }
	}
	k.paint(0xB4B4BC); for _ in 0..3 { let x = s.range(-w, w); k.ell(p(x, 0.08, z - 0.4), p(s.range(0.2, 0.4), 0.18, 0.25), 2.0); }
}
/// Fila di chiodi o bulloni.
fn studs(k: &mut MeshKit, a: V3, b: V3, n: usize, r: f32) { for i in 0..n { let q = lerp3(a, b, i as f32 / (n.max(2) - 1) as f32); k.ball(q.x, q.y, q.z, r, 2.0); } }
/// Fiore a cinque petali rivolto a chi guarda.
fn bloom(k: &mut MeshKit, c: V3, r: f32, petal: i32, heart: i32) {
	k.paint(petal); for i in to(0.0, 5.0) { let a = i * PI * 0.4; k.ell(c + p(r * 0.62 * cos(a), r * 0.62 * sin(a), 0.0), p(r * 0.46, r * 0.46, r * 0.2), 2.0); }
	k.paint(heart).ball(c.x, c.y, c.z - r * 0.16, r * 0.3, 2.0);
}
fn window(k: &mut MeshKit, x: f32, y: f32, z: f32, w: f32, h: f32, frame: i32) {
	k.paint(frame); for s in [-1.0f32, 1.0] { k.bx(p(x + s * w / 2.0, y, z), p(0.22, h + 0.3, 0.3), 0.05, 1.0); }
	k.bx(p(x, y + h / 2.0, z), p(w + 0.5, 0.24, 0.34), 0.05, 1.0).bx(p(x, y - h / 2.0, z - 0.08), p(w + 0.8, 0.26, 0.55), 0.06, 1.0).bx(p(x, y, z), p(0.12, h, 0.2), 0.02, 1.0).bx(p(x, y, z), p(w, 0.12, 0.2), 0.02, 1.0);
}

/// Particolari di una scenografia; falso se non ce ne sono.
pub fn deco(k: &mut MeshKit, name: &str) -> bool {
	match name {
		"bigmushroom" => {
			k.paint(0xD9BFA0); for i in to(0.0, 30.0) { let a = i * PI / 15.0; k.rod(p(0.3 + 0.9 * cos(a), 6.02, 0.9 * sin(a)), p(0.2 + 3.9 * cos(a), 5.94, 3.9 * sin(a)), 0.05, 3.0); }
			k.paint(0xFFF8EA).at(0.22, 4.7, 0.0, 0.0, 0.0, 0.0).lathe(&[v(1.75, -0.6), v(1.5, -0.1), v(0.95, 0.35)], 18.0).lathe(&[v(0.95, 0.3), v(1.7, -0.62)], 18.0).origin();
			k.paint(0xDCC9AC); for i in upto(-2.0, 2.0) { k.tube(&[p(i * 0.36, 0.4, -1.12 + abs(i) * 0.12), p(i * 0.33 + 0.1, 2.2, -1.08 + abs(i) * 0.12), p(i * 0.3 + 0.16, 3.7, -0.98 + abs(i) * 0.12)], 0.04, 0.02, 4.0); }
			k.paint(0xFFFFFF).ball(3.7, 3.0, -2.0, 0.24, 2.0).ball(2.6, 3.3, -1.6, 0.2, 2.0);
			// una coccinella sul cappello
			k.shiny(0x23273A, 0.6).ball(-0.95, 8.35, -3.3, 0.24, 2.0).shiny(0xFFB02E, 0.7).ell(p(-1.3, 8.45, -3.1), p(0.42, 0.34, 0.34), 3.0).paint(0x23273A).ball(-1.2, 8.6, -3.4, 0.09, 1.0).ball(-1.5, 8.45, -3.4, 0.09, 1.0);
			foot(k, 2.2, -1.4, 0x6FC24A, 3);
		}
		"teatable" => {
			k.paint(0xE9E4F2); for i in to(0.0, 22.0) { let a = i * PI / 11.0; k.limb(p(5.02 * cos(a), 1.95, 5.02 * sin(a)), p(4.62 * cos(a), 4.1, 4.62 * sin(a)), 0.2, 0.06, 5.0); }
			for x in [-2.8f32, 0.0, 2.6] { k.shiny(0xFFFFFF, 0.7).at(x, 4.32, -1.0, 0.0, 0.0, 0.0).lathe(&[v(0.4, 0.0), v(1.3, 0.12), v(1.32, 0.18), v(0.0, 0.12)], 18.0).origin().paint(0x8A4A1C).ell(p(x, 5.22, -1.0), p(0.8, 0.06, 0.8), 3.0).shiny(0xD5DCE6, 0.9).rod(p(x + 1.0, 4.5, -1.6), p(x + 0.2, 4.5, -2.1), 0.05, 4.0).ell(p(x + 1.1, 4.52, -1.55), p(0.2, 0.06, 0.13), 2.0); }
			k.paint(0xFFFFFF); for i in to(0.0, 10.0) { let a = i * PI / 5.0; k.ball(1.0 + 1.45 * cos(a), 5.5, 1.6 + 1.45 * sin(a), 0.2, 2.0); }
			// la teiera, lo zucchero, lo schienale con il cuore
			k.shiny(0xB48BE8, 0.8).at(4.0, 4.35, 0.6, 0.0, 0.0, 0.0).lathe(&[v(0.0, 0.0), v(0.7, 0.0), v(1.05, 0.7), v(0.75, 1.4), v(0.35, 1.55), v(0.0, 1.6)], 18.0).ball(0.0, 1.75, 0.0, 0.17, 2.0).tube(&[p(0.9, 0.5, 0.0), p(1.5, 0.8, 0.0), p(1.7, 1.4, 0.0)], 0.22, 0.12, 7.0).tube(&[p(-0.7, 1.2, 0.0), p(-1.5, 1.2, 0.0), p(-1.4, 0.5, 0.0), p(-0.9, 0.35, 0.0)], 0.1, 0.1, 6.0).origin();
			k.paint(0xFFFFFF).bx(p(-1.4, 4.55, -2.2), p(0.4, 0.4, 0.4), 0.05, 1.0).bx(p(-1.0, 4.52, -2.6), p(0.36, 0.36, 0.36), 0.05, 1.0).paint(0x6B3FA8).rod(p(-8.2, 7.3, -0.4), p(-8.2, 7.3, 2.4), 0.24, 6.0).bx(p(-7.0, 2.75, 1.0), p(2.3, 0.2, 2.3), 0.1, 2.0);
		}
		"mermaidrock" => {
			let line = [p(0.0, 7.6, -0.6), p(1.4, 7.4, -1.2), p(2.8, 6.0, -1.4), p(3.6, 4.4, -1.4)];
			for i in to(0.0, 12.0) { let t = i / 12.0 * 2.99; let j = t as usize; let c = lerp3(line[j], line[j + 1], t - j as f32); let q = 0.95 - t * 0.17; let d = (line[j + 1] - line[j]).norm(); let u = p(-d.y, d.x, 0.0); for s in upto(-1.0, 1.0) { k.shiny(if (i + s) % 2.0 == 0.0 { 0x7BE3C0 } else { 0x2F9C7E }, 0.9).ell(c + u * (s * q * 0.62) + p(0.0, 0.0, -q * (1.0 - abs(s) * 0.26)), p(q * 0.24, q * 0.24, 0.09), 2.0); } }
			for s in [-1.0f32, 1.0] { k.shiny(0xC98BE8, 0.6).ell(p(-0.1 + s * 0.36, 9.3, -1.28), p(0.36, 0.34, 0.22), 3.0).paint(0x9A5BC2); for i in upto(-1.0, 1.0) { k.rod(p(-0.1 + s * 0.36, 9.02, -1.42), p(-0.1 + s * 0.36 + i * 0.2, 9.5, -1.46), 0.03, 4.0); } }
			k.paint(0x6F7482).tube(&[p(-3.6, 3.6, -1.9), p(-2.4, 2.6, -2.5), p(-2.6, 1.2, -2.8)], 0.07, 0.03, 4.0).tube(&[p(1.0, 5.0, -2.3), p(1.8, 3.6, -2.7), p(1.4, 2.4, -2.9)], 0.07, 0.03, 4.0);
			k.paint(0x4FA05A); for (x, y, z) in [(-3.4f32, 4.9f32, -1.2f32), (-2.6, 5.7, -1.3), (4.6, 3.8, -1.3), (-4.6, 2.6, -0.9)] { k.ell(p(x, y, z), p(0.9, 0.22, 0.6), 3.0); }
			k.at(-1.6, 3.4, -2.75, 0.0, 0.0, 14.0); props::star(k.paint(0xF2872E), 0.8, 0.22); k.origin().paint(0xE9DFC8); for (x, y) in [(3.2f32, 1.6f32), (3.7, 1.9), (3.6, 1.2), (-3.6, 1.6), (-3.2, 1.2)] { k.cone(p(x, y, -2.2), p(x, y, -2.75), 0.24, 0.12, 7.0); }
		}
		"palm" => {
			k.paint(0x7E5232); for i in to(1.0, 17.0) { let t = i / 17.0; let y = 14.2 * t; let x = 3.6 * t * t * 0.96 + 0.05; let q = lerp(0.95, 0.62, t); k.at(x, y, 0.0, 0.0, 0.0, -26.0 * t).lathe(&[v(q * 0.96, -0.1), v(q * 1.09, 0.1), v(q * 0.96, 0.14)], 11.0); }
			k.origin();
			for i in to(0.0, 8.0) { let a = i * PI / 4.0; let (c, s) = (cos(a), sin(a)); let at = |t: f32| p(3.6 + 6.6 * t * c, 14.6 + 4.6 * t - 6.7 * t * t, 5.6 * t * s); let side = p(-s, 0.0, c); for j in to(1.0, 9.0) { let t = j / 9.0; for z in [-1.0f32, 1.0] { let q = at(t); k.paint(if (i + j) % 2.0 == 0.0 { 0x3F9A34 } else { 0x7DCE55 }).cone(q, q + side * (z * 1.5 * (1.15 - t * 0.6)) + p(c * 0.6, -0.8, s * 0.6), 0.2, 0.02, 4.0); } } }
			k.paint(0x5A3418); for (x, y) in [(3.0f32, 13.8f32), (4.2, 13.7)] { for q in [-0.18f32, 0.0, 0.18] { k.ball(x + q, y + abs(q) * 0.8 - 0.05, -1.32, 0.07, 1.0); } }
			foot(k, 1.8, -1.0, 0x8FC25A, 5);
		}
		"mast" => {
			k.paint(0x6B4426); for y in [3.6f32, 8.0, 12.0, 22.0, 28.0, 36.0] { k.at(0.0, y, 0.0, 0.0, 0.0, 0.0).lathe(&[v(0.6, -0.2), v(0.72, 0.0), v(0.6, 0.2)], 12.0); }
			// coffa, sartie, cime che tengono la vela
			k.origin().paint(0x9A683C).at(0.0, 34.4, 0.0, 0.0, 0.0, 0.0).lathe(&[v(0.5, 0.0), v(1.7, 0.2), v(2.0, 1.8), v(1.8, 1.8), v(1.5, 0.5)], 14.0).paint(0x5E3A1C).lathe(&[v(1.95, 0.8), v(2.08, 0.95), v(2.0, 1.1)], 14.0).origin();
			k.paint(0xC9B48A); for s in [-1.0f32, 1.0] { for q in [6.0f32, 7.4, 8.8] { k.rod(p(s * q, 3.2, 0.6), p(s * 0.6, 32.0, 0.6), 0.07, 4.0); } for i in to(1.0, 12.0) { let t = i / 13.0; k.rod(p(s * lerp(6.0, 0.6, t), lerp(3.2, 32.0, t), 0.6), p(s * lerp(8.8, 0.6, t), lerp(3.2, 32.0, t), 0.6), 0.05, 4.0); } }
			for x in [-9.0f32, -6.0, -3.0, 0.0, 3.0, 6.0, 9.0] { k.at(x, 15.0, 0.0, 0.0, 0.0, 90.0).lathe(&[v(0.42, -0.14), v(0.52, 0.0), v(0.42, 0.14)], 8.0); } k.origin();
			// il fasciame con i chiodi, la bocca del cannone, le palle pronte
			k.paint(0x5A341C); for y in [0.8f32, 1.6, 2.4] { k.bx(p(0.0, y, -1.5), p(29.6, 0.1, 0.12), 0.02, 1.0); } k.shiny(0xC9B48A, 0.6); for y in [0.4f32, 2.0] { studs(k, p(-13.0, y, -1.54), p(13.0, y, -1.54), 14, 0.11); }
			k.shiny(0x4A4E5E, 0.8).cone(p(-8.0, 3.78, -4.1), p(-8.0, 3.8, -4.5), 0.85, 0.85, 12.0).paint(0x8A5A34).cone(p(-9.0, 3.2, -1.6), p(-9.0, 3.2, -1.2), 0.7, 0.7, 12.0); k.shiny(0x2B2D3A, 0.8); for (x, y) in [(-5.6f32, 3.6f32), (-4.7, 3.6), (-5.15, 4.35)] { k.ball(x, y, -1.0, 0.46, 3.0); }
		}
		"appletree" => {
			bark(k, 0x7A5230, V3::ZERO, p(0.0, 7.0, 0.0), 1.7, 1.2, true);
			k.paint(0x5A3A20); for s in [-1.0f32, 1.0] { k.tube(&[p(s * 0.25, 5.1, -1.5), p(s * 0.6, 5.35, -1.5), p(s * 1.0, 5.15, -1.35)], 0.12, 0.05, 5.0); } k.paint(0x9A6A40).limb(p(0.0, 4.4, -1.4), p(0.05, 3.8, -1.75), 0.2, 0.28, 6.0);
			leaves(k, p(0.0, 11.4, 0.4), p(5.6, 3.6, 3.5), 70, 0.62, 0x5DAE3A, 7);
			for i in to(0.0, 9.0) { let a = i * 2.1; let (x, y) = (4.2 * cos(a), 10.6 + 2.4 * sin(i * 1.7)); k.paint(0x5E3A1C).rod(p(x, y + 0.45, -2.2), p(x + 0.1, y + 0.85, -2.2), 0.06, 4.0).paint(0x8FD05A).ell(p(x + 0.32, y + 0.75, -2.3), p(0.32, 0.08, 0.16), 2.0).shiny(0xFFFFFF, 0.8).ball(x - 0.2, y + 0.2, -2.66, 0.1, 1.0); }
		}
		"poppies" => {
			let mut r = Seeded::new(6);
			for i in to(0.0, 16.0) { let (x, z, h) = (i * 0.75 - 6.0, r.range(-1.6, 2.0), r.range(1.6, 3.2));
				k.shiny(0xFF6A52, 0.3); for j in to(0.0, 5.0) { let a = j * PI * 0.4 + i; k.ell(p(x + 0.1 + 0.55 * cos(a), h + 0.12, z + 0.55 * sin(a)), p(0.42, 0.34, 0.42), 2.0); }
				k.paint(0xF7D04A); for j in to(0.0, 5.0) { let a = j * PI * 0.4; k.ball(x + 0.1 + 0.26 * cos(a), h + 0.52, z - 0.3 + 0.26 * sin(a), 0.07, 1.0); }
				let s = if i % 2.0 == 0.0 { 1.0 } else { -1.0 }; k.paint(0x3F9A34).tube(&[p(x, h * 0.25, z), p(x + s * 0.45, h * 0.5, z - 0.1), p(x + s * 0.9, h * 0.42, z - 0.2)], 0.14, 0.02, 4.0);
			}
		}
		"cornfield" => foot(k, 8.0, -1.8, 0x7CB342, 9),
		"workbench" => {
			k.paint(0x7E5232); for z in [-1.2f32, -0.2, 0.9] { k.bx(p(0.0, 4.61, z), p(10.8, 0.03, 0.06), 0.01, 1.0); } for i in to(0.0, 3.0) { k.tube(&[p(i * 3.4 - 4.8, 4.2, -2.02), p(i * 3.4 - 3.6, 4.3, -2.03), p(i * 3.4 - 2.4, 4.16, -2.02)], 0.04, 0.02, 4.0); }
			k.paint(0x93633C).bx(p(0.0, 1.4, 0.0), p(9.0, 0.6, 0.5), 0.08, 2.0); k.shiny(0x5A5E6B, 0.7); for x in [-4.6f32, 4.6] { studs(k, p(x - 0.2, 3.5, -1.74), p(x + 0.2, 3.5, -1.74), 2, 0.09); }
			// il burattino a metà: occhi, bocca, perno del collo
			k.paint(0x23273A).ball(-2.86, 7.4, -0.72, 0.12, 2.0).ball(-2.45, 7.4, -0.58, 0.12, 2.0).tube(&[p(-3.1, 6.85, -0.72), p(-2.8, 6.75, -0.76), p(-2.4, 6.85, -0.6)], 0.05, 0.05, 4.0).paint(0xC98A4A).cone(p(-3.0, 6.2, 0.0), p(-3.0, 6.6, 0.0), 0.3, 0.3, 8.0).paint(0xE8B87A).limb(p(-2.3, 5.9, -0.2), p(-1.3, 4.8, -0.9), 0.24, 0.18, 7.0).ball(-1.25, 4.8, -0.95, 0.24, 2.0);
			// barattolo di vernice col pennello, sega appesa, trucioli arricciati
			k.shiny(0xA9B4C2, 0.8).cone(p(-0.6, 4.6, -0.6), p(-0.6, 5.5, -0.6), 0.5, 0.5, 14.0).shiny(0x3FA95A, 0.8).cone(p(-0.6, 5.48, -0.6), p(-0.6, 5.54, -0.6), 0.44, 0.44, 12.0).paint(0x8A5A30).rod(p(-0.5, 5.4, -0.6), p(0.1, 6.7, -0.7), 0.07, 5.0);
			k.shiny(0xC9D2DC, 0.8).bx(p(1.6, 2.9, -1.4), p(3.4, 0.7, 0.08), 0.03, 1.0).paint(0xC0392B).bx(p(3.7, 2.95, -1.4), p(1.0, 1.0, 0.2), 0.3, 3.0); k.shiny(0xC9D2DC, 0.8); for i in to(0.0, 14.0) { k.cone(p(i * 0.24, 2.6, -1.4), p(i * 0.24, 2.4, -1.4), 0.1, 0.01, 3.0); }
			k.paint(0xF7E2C0); for i in to(0.0, 6.0) { let x = i * 1.7 - 4.2; k.tube(&[p(x, 0.1, -2.5), p(x + 0.3, 0.4, -2.5), p(x + 0.1, 0.62, -2.5), p(x - 0.15, 0.42, -2.45), p(x + 0.06, 0.28, -2.4)], 0.06, 0.04, 4.0); }
		}
		"puppettheatre" => {
			k.shiny(0xF7D04A, 0.7); for s in [-1.0f32, 1.0] { k.bx(p(s * 5.4, 6.0, -0.7), p(0.45, 7.0, 0.4), 0.1, 2.0).ball(s * 5.4, 9.8, -0.8, 0.5, 3.0).tube(&[p(s * 4.9, 5.6, -1.5), p(s * 3.9, 5.2, -1.6), p(s * 3.1, 5.5, -1.4)], 0.14, 0.14, 5.0); } studs(k, p(-5.6, 0.7, -0.6), p(5.6, 0.7, -0.6), 15, 0.16);
			// pannelli dipinti, luci della ribalta, due burattini in scena
			for x in [-3.8f32, 0.0, 3.8] { k.paint(0x9A3A74).bx(p(x, 1.8, -0.56), p(3.2, 1.7, 0.14), 0.1, 2.0); k.at(x, 1.8, -0.72, 0.0, 0.0, 0.0); props::star(k.shiny(0xF7D04A, 0.6), 0.65, 0.12); k.origin(); }
			for i in to(0.0, 7.0) { let x = i * 1.5 - 4.5; k.shiny(0xC98A3A, 0.6).cone(p(x, 3.4, -1.45), p(x, 3.8, -1.45), 0.34, 0.24, 8.0).shiny(0xFFF6C2, 0.9).ball(x, 3.85, -1.4, 0.2, 2.0); }
			for (x, c) in [(-1.3f32, 0x3FA95A), (1.2, 0x5E94DB)] { k.paint(c).limb(p(x, 4.2, -0.9), p(x, 5.4, -0.9), 0.5, 0.3, 8.0).paint(0xE8B87A).ball(x, 6.0, -0.95, 0.48, 3.0).paint(0x23273A).ball(x - 0.16, 6.06, -1.4, 0.07, 1.0).ball(x + 0.16, 6.06, -1.4, 0.07, 1.0).paint(0xF7D04A).cone(p(x, 6.35, -0.95), p(x, 7.0, -0.95), 0.38, 0.02, 8.0).paint(0xF4F0E0).rod(p(x - 0.5, 5.2, -0.95), p(x - 0.4, 8.8, -0.85), 0.025, 3.0).rod(p(x + 0.5, 5.2, -0.95), p(x + 0.4, 8.8, -0.85), 0.025, 3.0); }
		}
		"toytree" => {
			bark(k, 0x8A5A34, V3::ZERO, p(0.0, 7.0, 0.0), 1.3, 1.0, false);
			for i in to(0.0, 4.0) { let q = 5.2 - i * 1.1; for j in to(0.0, 18.0) { let a = j * PI / 9.0 + i * 0.3; k.paint(if j % 2.0 == 0.0 { 0x2F8A4A } else { 0x55BE6E }).cone(p(q * 0.9 * cos(a), 6.35 + i * 3.0, q * 0.9 * sin(a)), p(q * 1.08 * cos(a), 5.75 + i * 3.0, q * 1.08 * sin(a)), 0.5, 0.04, 5.0); }
				k.shiny(0xF7D04A, 0.8); let mut line = vec![]; for j in to(0.0, 15.0) { let a = PI + j * PI / 14.0; let dip = 0.35 * (j * 1.8).sin().abs(); let u = q * (0.72 + dip * 0.2) + 0.24; line.push(p(u * cos(a), 7.5 + i * 3.0 - dip, u * sin(a))); } k.tube(&line, 0.09, 0.09, 4.0); }
			k.at(0.0, 20.8, 0.0, 0.0, 0.0, 0.0); props::star(k.shiny(0xFFE24A, 0.9), 1.5, 0.45); k.origin();
		}
		"bigfish" => {
			k.shiny(0xC9DCE8, 0.4); for i in upto(-2.0, 2.0) { k.tube(&[p(i * 0.8, 0.4, -2.85 + abs(i) * 0.3), p(i * 0.62 + 0.5, 5.0, -2.35 + abs(i) * 0.24), p(i * 0.42 + 0.9, 9.4, -1.7 + abs(i) * 0.16)], 0.09, 0.04, 4.0); }
			for s in [-1.0f32, 1.0] { k.shiny(0x3F7396, 0.4).att(p(1.0 + s * 3.4, 13.9, 0.0), Q::rot_z(s * 38.0)).ell(V3::ZERO, p(3.9, 1.7, 0.7), 5.0).ell(p(s * 2.4, 0.5, 0.0), p(2.2, 1.2, 0.5), 4.0).shiny(0x24485F, 0.4); for i in to(0.0, 5.0) { k.tube(&[p(s * (i * 0.95 - 1.4), -0.9, -0.62), p(s * (i * 1.1 - 1.2), 0.2, -0.76), p(s * (i * 1.3 - 1.1), 1.2, -0.52)], 0.07, 0.03, 4.0); } k.origin(); }
			k.paint(0xE9E2D0); for (x, y) in [(-1.4f32, 3.2f32), (-0.9, 3.8), (1.9, 6.0), (1.5, 6.6)] { k.cone(p(x, y, -2.0), p(x, y, -2.6), 0.32, 0.16, 7.0); }
		}
		"vines" => {
			bark(k, 0x7A5230, V3::ZERO, p(0.4, 20.0, 0.0), 2.2, 1.8, true);
			// funghi a mensola, muschio, liana che si avvolge
			for (x, y, q) in [(-1.7f32, 4.4f32, 1.0f32), (-1.6, 5.6, 0.7), (1.9, 8.2, 0.9)] { k.paint(0xF2A24A).ell(p(x, y, -1.0), p(q, q * 0.28, q * 0.9), 4.0).paint(0xFFE3B8).ell(p(x, y - 0.1, -1.05), p(q * 0.9, q * 0.24, q * 0.84), 3.0); }
			let mut line = vec![]; for i in to(0.0, 26.0) { let a = i * 0.5; line.push(p(0.25 + 2.2 * cos(a), i * 1.0, 2.2 * sin(a))); } k.paint(0x4F9A3A).tube(&line, 0.2, 0.14, 6.0);
			for i in to(0.0, 26.0) { let a = i * 0.5; if sin(a) < 0.2 { let q = p(0.25 + 2.35 * cos(a), i, 2.45 * sin(a)); k.paint(if i % 2.0 == 0.0 { 0x5DBB4A } else { 0x3F8A3A }).ell(q + p(0.4, 0.2, -0.1), p(0.6, 0.3, 0.1), 2.0); } }
			for (x, y) in [(-1.3f32, 9.0f32), (1.2, 13.6)] { bloom(k, p(x, y, -2.3), 0.8, 0xF26AA8, 0xFFE24A); }
			foot(k, 3.4, -1.9, 0x4FA83A, 4);
		}
		"ruins" => {
			for (x, h) in [(-6.0f32, 9.0f32), (-2.0, 6.0), (4.0, 11.0), (8.0, 4.0)] {
				k.paint(0x9A9074); for i in upto(-3.0, 3.0) { let a = i * 0.4 - PI / 2.0; k.rod(p(x + 1.08 * cos(a), 0.2, 1.08 * sin(a)), p(x + 1.06 * cos(a), h - 0.4, 1.06 * sin(a)), 0.05, 3.0); }
				k.paint(0xCFC5A6).bx(p(x, 0.3, 0.0), p(2.8, 0.6, 2.8), 0.12, 2.0).at(x, h * 0.86, 0.0, 0.0, 0.0, 0.0).lathe(&[v(1.1, 0.0), v(1.4, 0.3), v(1.1, 0.6)], 14.0).origin();
				k.paint(0x4F9A3A).tube(&[p(x - 0.6, h, -1.1), p(x - 0.8, h - 1.4, -1.25), p(x - 0.4, h - 2.8, -1.2)], 0.12, 0.05, 5.0); for i in to(0.0, 4.0) { k.ell(p(x - 0.7 + 0.1 * i, h - 0.5 - i * 0.6, -1.35), p(0.3, 0.2, 0.08), 2.0); }
			}
			// fregio con i volti e un capitello caduto
			k.paint(0x8A8068); for i in to(0.0, 5.0) { let x = -6.6 + i * 1.3; k.ell(p(x, 9.8, -1.35), p(0.42, 0.42, 0.14), 3.0).paint(0x5E5744).ball(x - 0.14, 9.9, -1.5, 0.07, 1.0).ball(x + 0.14, 9.9, -1.5, 0.07, 1.0).paint(0x8A8068); }
			k.at(1.0, 0.9, -1.4, 0.0, 30.0, 82.0).paint(0xB8AE90).lathe(&[v(0.0, -1.0), v(0.9, -1.0), v(0.9, 0.4), v(1.2, 0.9), v(0.0, 0.9)], 12.0).origin(); foot(k, 9.0, -1.8, 0x5DAE3A, 8);
		}
		"elephant" => {
			k.paint(0xE9DFD0); for x in [-3.4f32, 3.6] { for i in upto(-1.0, 1.0) { k.ell(p(x + i * 0.75, 0.45, -3.2 + abs(i) * 0.25), p(0.36, 0.36, 0.2), 3.0); } }
			k.paint(0x7C8292);
			for (x, y) in [(-3.4f32, 3.2f32), (-3.4, 2.6), (3.6, 3.2), (3.6, 2.6)] { k.tube(&[p(x - 1.0, y, -2.9), p(x, y - 0.15, -3.42), p(x + 1.0, y, -2.9)], 0.05, 0.05, 4.0); } k.tube(&[p(-9.2, 11.5, -1.9), p(-8.6, 11.75, -2.05), p(-8.0, 11.4, -2.1)], 0.12, 0.06, 5.0);
			k.paint(0xFFFFFF).ball(-8.72, 10.92, -2.2, 0.1, 1.0);
			// gualdrappa ricamata
			k.paint(0xC0392B).ell(p(0.6, 9.3, 0.0), p(3.2, 4.1, 4.3), 7.0).paint(0xF7D04A); for i in to(0.0, 9.0) { let a = PI * 0.12 + i * PI * 0.095; k.ball(0.6 + 3.2 * cos(PI + a), 9.3 - 2.2 * sin(a), -3.75 + 1.4 * abs(cos(a)) * 0.6, 0.2, 2.0); } k.at(0.6, 10.2, -4.3, 0.0, 0.0, 0.0); props::star(k.shiny(0xF7D04A, 0.7), 1.0, 0.18); k.origin();
		}
		"willow" => {
			bark(k, 0x7A6040, V3::ZERO, p(-0.55, 5.6, 0.0), 1.7, 1.4, true);
			leaves(k, p(0.4, 13.8, 0.0), p(6.0, 2.7, 4.4), 60, 0.5, 0xA8D868, 5);
			let mut r = Seeded::new(21); for i in to(0.0, 20.0) { let x = i * 0.6 - 5.6; for _ in 0..4 { let y = r.range(5.6, 12.0); k.paint(vary(&mut r, 0xA8D868, 0.2)).att(p(x + r.range(-0.2, 0.2), y, -3.6 + abs(x) * 0.35), Q::rot_z(r.range(-110.0, -70.0))).ell(V3::ZERO, p(0.42, 0.13, 0.08), 2.0); } } k.origin();
			foot(k, 3.0, -1.6, 0x7CC25A, 6);
		}
		"firtree" => {
			bark(k, 0x7A5230, V3::ZERO, p(0.0, 4.0, 0.0), 1.0, 1.0, true);
			for i in to(0.0, 4.0) { let q = 5.4 - i * 1.1; for j in to(0.0, 20.0) { let a = j * PI / 10.0 + i * 0.2; for (u, y) in [(0.98f32, 0.0f32), (0.62, 2.1)] { k.paint(if (j + i) % 2.0 == 0.0 { 0x2F744A } else { 0x57A874 }).cone(p(q * u * 0.9 * cos(a), 3.95 + y + i * 3.4, q * u * 0.9 * sin(a)), p(q * u * 1.12 * cos(a), 3.2 + y + i * 3.4, q * u * 1.12 * sin(a)), 0.42, 0.03, 4.0); } } }
			k.paint(0x8A5A34); for (x, y, z) in [(-3.4f32, 3.0f32, -3.2f32), (2.4, 3.0, -4.0), (-1.4, 6.5, -3.6), (2.6, 6.4, -2.8), (0.4, 9.8, -2.9)] { k.ell(p(x, y, z), p(0.32, 0.62, 0.32), 3.0); }
			// la tana: cornice, porticina, lanterna
			k.paint(0xC98A4A).tube(&[p(-0.95, 0.1, -1.35), p(-0.9, 1.5, -1.38), p(0.0, 2.2, -1.4), p(0.9, 1.5, -1.38), p(0.95, 0.1, -1.35)], 0.17, 0.17, 6.0).shiny(0xFFE98A, 0.9).ball(1.35, 1.9, -1.3, 0.25, 3.0).paint(0x3B3546).rod(p(1.35, 2.1, -1.3), p(1.0, 2.5, -1.2), 0.05, 4.0);
		}
		"carrots" => { for i in to(0.0, 9.0) { let (x, z) = (i * 1.4 - 5.6, (i % 2.0) * 1.4); k.paint(0x7A4A2A).ell(p(x, 0.0, z), p(0.95, 0.32, 0.8), 3.0).paint(0xC9661E); for y in [0.45f32, 0.66] { k.at(x, y, z, 0.0, 0.0, 0.0).lathe(&[v(0.5, -0.03), v(0.57, 0.0), v(0.5, 0.03)], 9.0); } k.origin().paint(0x7DD45A); for a in [-0.55f32, 0.0, 0.55] { for j in to(1.0, 4.0) { let t = j / 4.0; k.ell(p(x + a * t, 0.7 + 1.9 * t, z - 0.12), p(0.24, 0.1, 0.06), 2.0); } } } }
		"cabbages" => { for i in to(0.0, 4.0) { let x = i * 2.7 - 4.0; k.paint(0xE6F7D0); for a in upto(-2.0, 2.0) { k.tube(&[p(x + a * 0.16, 0.3, -1.42 + abs(a) * 0.08), p(x + a * 0.36, 0.9, -1.4 + abs(a) * 0.1), p(x + a * 0.62, 1.35, -1.12 + abs(a) * 0.14)], 0.04, 0.02, 4.0); } k.shiny(0xDFF6FF, 0.9).ball(x + 0.6, 1.25, -1.2, 0.09, 1.0); } }
		"wateringcan" => {
			k.shiny(0x3F7F66, 0.7); for y in [0.25f32, 1.6, 3.0] { k.at(0.0, y, 0.0, 0.0, 0.0, 0.0).lathe(&[v(1.6, -0.12), v(1.8, 0.0), v(1.6, 0.12)], 18.0); } k.origin().shiny(0xCFE3EE, 0.8); studs(k, p(-1.1, 0.9, -1.36), p(1.1, 0.9, -1.36), 4, 0.09);
			bloom(k, p(0.0, 2.35, -1.68), 0.62, 0xFFF3C2, 0xF7A24A); k.paint(0x23483A); for i in to(0.0, 7.0) { let a = i * PI / 3.0; let q = if i == 6.0 { 0.0 } else { 0.45 }; k.att(p(4.32, 4.52, 0.0), Q::from_to(V3::UP, p(0.6, 0.9, 0.0).norm())).ball(q * cos(a), 0.02, q * sin(a), 0.09, 1.0); } k.origin();
			k.shiny(0x8FD8FF, 0.9); for (x, y) in [(5.0f32, 4.2f32), (5.5, 3.4), (5.2, 2.6), (5.9, 2.2), (5.6, 1.2)] { k.ell(p(x, y, 0.0), p(0.12, 0.24, 0.12), 2.0); } k.paint(0x6B4A2A).ell(p(1.0, 0.0, -0.4), p(3.0, 0.14, 1.8), 3.0);
		}
		"fence" => {
			for i in to(0.0, 9.0) { let x = i * 1.7 - 6.8; k.shiny(0x8A8F9C, 0.6).ball(x, 1.35, -0.18, 0.1, 2.0).ball(x, 3.3, -0.18, 0.1, 2.0).paint(0xDCDCE6).bx(p(x - 0.18, 2.4, -0.16), p(0.05, 2.6, 0.04), 0.01, 1.0).bx(p(x + 0.2, 1.7, -0.16), p(0.05, 1.7, 0.04), 0.01, 1.0); }
			let mut line = vec![]; for i in to(0.0, 18.0) { line.push(p(i * 0.62 - 7.6, 0.4 + i * 0.16 + 0.7 * sin(i * 0.9), if i % 2.0 == 0.0 { -0.4 } else { 0.1 })); } k.paint(0x4F9A3A).tube(&line, 0.12, 0.06, 5.0);
			for i in to(0.0, 17.0) { let q = line[i as usize]; k.paint(if i % 2.0 == 0.0 { 0x5DBB4A } else { 0x3F8A3A }).ell(p(q.x + 0.2, q.y + 0.3, -0.45), p(0.36, 0.24, 0.08), 2.0); if i % 4.0 == 1.0 { bloom(k, p(q.x, q.y + 0.1, -0.6), 0.5, 0xF26A8A, 0xFFE24A); } }
			foot(k, 7.4, -0.4, 0x7CC25A, 2);
		}
		"nautilus" => {
			let r = |x: f32| 4.2 * sqrt(max(0.0, 1.0 - (x / 17.0).powi(2)));
			for x in [-12.5f32, -10.0, -3.6, 3.6, 10.0, 12.5] { let q = r(x); k.shiny(0x456470, 0.8).at(x, 0.0, 0.0, 0.0, 0.0, 90.0).lathe(&[v(q * 0.99, -0.12), v(q + 0.09, 0.0), v(q * 0.99, 0.12)], 26.0).origin().shiny(0xC98A3A, 0.8); for i in to(0.0, 7.0) { let a = i * 0.4 - 1.2; k.ball(x + 0.4, r(x + 0.4) * sin(a), -r(x + 0.4) * cos(a), 0.12, 1.0); } }
			for x in [-7.0f32, 0.0, 7.0] { let z = -r(x) - 0.1; k.shiny(0xC98A3A, 0.9); let mut ring = vec![]; for i in to(0.0, 17.0) { let a = i * PI / 8.0; ring.push(p(x + 1.6 * cos(a), 0.3 + 1.6 * sin(a), z)); } k.tube(&ring, 0.24, 0.24, 6.0); for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.ball(x + 1.6 * cos(a), 0.3 + 1.6 * sin(a), z - 0.24, 0.1, 1.0); } k.paint(0x5E4A1C).rod(p(x, -1.1, z - 0.2), p(x, 1.7, z - 0.2), 0.08, 4.0).rod(p(x - 1.4, 0.3, z - 0.2), p(x + 1.4, 0.3, z - 0.2), 0.08, 4.0); }
			// plancia con il fanale, portello, timoni
			k.shiny(0xFFE98A, 0.9).ball(3.0, 5.0, 0.0, 0.8, 4.0).shiny(0xC98A3A, 0.8).ell(p(-1.0, 6.0, 0.0), p(1.1, 0.3, 1.1), 4.0); studs(k, p(-4.4, 3.7, -2.05), p(2.4, 3.7, -2.05), 9, 0.11); k.shiny(0x3F5C68, 0.7).at(-14.0, 0.0, 0.0, 0.0, 0.0, 0.0).bx(p(0.0, 3.0, 0.0), p(2.6, 4.0, 0.4), 0.18, 3.0).bx(p(0.0, 0.0, -3.0), p(2.4, 0.4, 3.4), 0.18, 3.0).origin();
		}
		"moonrock" => {
			let mut r = Seeded::new(17); for (x, s) in [(-3.0f32, 2.6f32), (0.8, 3.8), (4.4, 2.0)] { for _ in 0..5 { let d = p(r.range(-0.8, 0.8), r.range(-0.1, 0.8), -1.0).norm(); let c = p(x, s * 0.4, 0.0) + d.mul_each(p(s, s * 1.1, s * 0.8)) * 0.97; let q = r.range(0.14, 0.34) * s.sqrt(); k.att(c, Q::from_to(V3::UP, d)).paint(0xD2D5E4).lathe(&[v(q * 1.3, 0.0), v(q, 0.12), v(q * 0.72, 0.0)], 10.0).paint(0x85889E).ell(p(0.0, 0.0, 0.0), p(q * 0.75, 0.05, q * 0.75), 2.0); } }
			k.origin(); for _ in 0..12 { let s = r.range(0.15, 0.42); k.paint(vary(&mut r, 0xA9ACC0, 0.12)).ell(p(r.range(-6.5, 7.0), s * 0.5, r.range(-3.6, -2.2)), p(s, s * 0.75, s), 1.0); }
			for (x, y, h) in [(2.9f32, 0.4f32, 1.5f32), (3.3, 0.3, 1.0), (2.5, 0.3, 0.9)] { k.shiny(0x8FD8FF, 0.9).cone(p(x, y, -2.6), p(x + (x - 2.9) * 0.6, y + h, -2.7), 0.26, 0.03, 6.0); }
		}
		"shell" => {
			k.at(0.0, 2.4, 0.0, 0.0, 0.0, -50.0); for y in [-1.4f32, 0.98] { k.shiny(0x9AA5B4, 0.9).lathe(&[v(2.38, y - 0.07), v(2.46, y), v(2.38, y + 0.07)], 24.0); } k.shiny(0x7E8896, 0.8); for y in [-2.3f32, -1.7, 1.3] { for i in to(0.0, 9.0) { let a = PI + (i + 0.5) * PI / 9.0; let q = if y > 1.0 { 2.28 } else { 2.42 }; k.ball(q * cos(a), y, q * sin(a), 0.1, 1.0); } }
			k.shiny(0xC98A3A, 0.9); let mut ring = vec![]; for i in to(0.0, 17.0) { let a = i * PI / 8.0; ring.push(p(1.0 * cos(a), 0.4 + 1.0 * sin(a), -2.42)); } k.tube(&ring, 0.17, 0.17, 6.0).shiny(0xFFFFFF, 0.9).ell(p(-0.35, 0.75, -2.62), p(0.22, 0.14, 0.05), 2.0).paint(0x6B4A2A); for i in to(0.0, 3.0) { k.tube(&[p(i * 0.6 - 0.9, -3.8, -2.2), p(i * 0.6 - 0.7, -3.3, -2.5), p(i * 0.6 - 1.0, -2.9, -2.5)], 0.08, 0.03, 4.0); } k.origin();
		}
		"birch" => {
			k.paint(0xE9E4DC); for (y, s) in [(9.0f32, -1.0f32), (10.4, 1.0), (11.8, -1.0)] { k.tube(&[p(y * 0.04, y, -0.1), p(y * 0.04 + s * 1.3, y + 1.4, -0.4), p(y * 0.04 + s * 2.4, y + 2.0, -0.6)], 0.24, 0.07, 6.0); }
			k.paint(0x3A3440); for (x, y) in [(0.3f32, 4.6f32), (0.0, 7.4)] { k.ell(p(x, y, -0.62), p(0.24, 0.34, 0.1), 3.0); } leaves(k, p(0.6, 14.2, 0.0), p(3.6, 3.2, 2.6), 34, 0.42, 0xF7FBFF, 9);
			k.shiny(0xD8F0FF, 0.9); for i in to(0.0, 7.0) { k.cone(p(i * 0.8 - 1.9, 11.3 + (i % 3.0) * 0.4, -1.4), p(i * 0.8 - 1.9, 10.2 + (i % 2.0) * 0.5, -1.4), 0.12, 0.01, 5.0); } k.paint(0xFFFFFF).ell(p(0.0, 0.0, -0.3), p(2.0, 0.5, 1.4), 3.0);
		}
		"farmhouse" => {
			k.paint(0x962C22); for i in to(0.0, 15.0) { k.bx(p(i * 1.06 - 7.4, 5.0, -3.02), p(0.07, 9.8, 0.08), 0.01, 1.0); }
			for x in [-4.4f32, 4.4] { k.paint(0x3F6F5A).bx(p(x - 1.8, 6.0, -3.2), p(0.8, 3.0, 0.2), 0.06, 1.0).bx(p(x + 1.8, 6.0, -3.2), p(0.8, 3.0, 0.2), 0.06, 1.0).paint(0xC98A4A).bx(p(x, 4.2, -3.6), p(3.0, 0.7, 0.8), 0.1, 2.0).paint(0xFFFFFF).ell(p(x, 4.6, -3.6), p(1.5, 0.32, 0.45), 3.0); }
			k.shiny(0xF7C52E, 0.8).ball(0.8, 2.8, -3.5, 0.18, 2.0).paint(0x2F5444).bx(p(0.0, 4.2, -3.42), p(1.7, 1.6, 0.08), 0.05, 1.0).bx(p(0.0, 1.6, -3.42), p(1.7, 2.2, 0.08), 0.05, 1.0).paint(0xB8B4C4).bx(p(0.0, 0.2, -4.0), p(3.6, 0.4, 1.6), 0.1, 1.0).shiny(0xFFE98A, 0.9).ball(2.1, 5.2, -3.5, 0.3, 3.0).paint(0x3B3546).rod(p(2.1, 5.4, -3.5), p(2.1, 5.9, -3.2), 0.07, 4.0);
			window(k, 0.0, 11.6, -3.4, 1.8, 1.8, 0xFFFFFF); k.shiny(0xFFE98A, 0.7).bx(p(0.0, 11.6, -3.3), p(1.8, 1.8, 0.1), 0.02, 1.0);
			k.paint(0xFFFFFF).ell(p(4.6, 17.3, 0.6), p(1.1, 0.4, 1.1), 3.0).shiny(0xD8F0FF, 0.9); for i in to(0.0, 14.0) { let x = i * 1.36 - 8.8; let y = 15.4 - abs(x) * 0.7; k.cone(p(x, y - 0.4, -3.8), p(x, y - 1.2 - (i % 3.0) * 0.35, -3.8), 0.15, 0.01, 5.0); } k.paint(0x6E7280); for y in [13.6f32, 14.6, 15.6] { k.bx(p(4.6, y, -0.22), p(1.6, 0.07, 0.08), 0.01, 1.0); }
		}
		"castle" => {
			let mut r = Seeded::new(12); for (x, w, h) in [(-10.0f32, 5.0f32, 20.0f32), (0.0, 12.0, 15.0), (10.0, 5.0, 24.0)] { for _ in 0..(w * h / 6.0) as i32 { let (a, b) = (r.range(-w / 2.0 + 0.8, w / 2.0 - 0.8), round(r.range(1.0, h - 1.0))); k.paint(vary(&mut r, 0x9A96A8, 0.13)).bx(p(x + a, b, -3.02), p(1.3, 0.8, 0.2), 0.08, 1.0); } k.paint(0x86829A).bx(p(x, h - 0.2, -2.8), p(w + 0.5, 0.5, 1.0), 0.1, 1.0); }
			for (x, y) in [(-10.0f32, 14.0f32), (10.0, 18.0), (10.0, 12.0), (-3.0, 11.0), (3.0, 11.0)] { window(k, x, y, -3.12, 1.2, 2.1, 0x6F6B80); }
			// grata del portone, catene, stendardi
			k.paint(0x7E5232); for i in upto(-2.0, 2.0) { k.bx(p(i * 0.8, 3.2, -3.22), p(0.16, 6.2, 0.12), 0.03, 1.0); } for y in [1.4f32, 3.2, 5.0] { k.bx(p(0.0, y, -3.24), p(4.0, 0.16, 0.12), 0.03, 1.0); } k.paint(0xB5B1C4); for i in to(0.0, 9.0) { let a = i * PI / 8.0; k.bx(p(2.6 * cos(a), 5.0 + 2.4 * sin(a), -3.2), p(0.9, 0.9, 0.5), 0.15, 2.0); }
			for x in [-4.8f32, 4.8] { k.paint(0xC0392B).bx(p(x, 8.0, -3.25), p(1.5, 4.0, 0.1), 0.03, 1.0).cone(p(x, 6.1, -3.25), p(x, 5.2, -3.25), 0.7, 0.02, 4.0); k.at(x, 8.4, -3.36, 0.0, 0.0, 0.0); props::star(k.shiny(0xF7D04A, 0.6), 0.55, 0.1); k.origin(); }
			for (x, h) in [(-10.0f32, 27.4f32), (10.0, 31.4)] { k.paint(0x5E5A70).rod(p(x, h, 0.6), p(x, h + 2.6, 0.6), 0.1, 5.0).paint(0xC0392B).cone(p(x, h + 2.0, 0.6), p(x + 2.2, h + 1.8, 0.6), 0.6, 0.03, 4.0).paint(0x3A4874); for i in to(1.0, 5.0) { let q = 3.4 * (1.0 - i / 5.6); k.at(x, h - 6.8 + i * 1.25, 0.6, 0.0, 0.0, 0.0).lathe(&[v(q, -0.1), v(q + 0.14, 0.0), v(q, 0.1)], 12.0); } k.origin(); } k.paint(0xFFFFFF); for i in to(0.0, 7.0) { k.ell(p(i * 1.7 - 5.1, 16.3, -2.6), p(0.7, 0.24, 0.6), 2.0); }
		}
		"candyarch" => {
			// zucchero sull'arco, lecca-lecca, caramelle ai piedi
			let mut r = Seeded::new(14); let c = [0xF7D04A, 0x5BB8E8, 0x7DD45A, 0xB56BE0]; for i in to(0.0, 46.0) { let a = r.range(0.0, PI); let q = r.range(7.4, 8.6); k.shiny(c[i as usize % 4], 0.6).ell(p(q * cos(a), 6.0 + q * sin(a), -0.86), p(0.2, 0.09, 0.09), 1.0); }
			for (x, h, c) in [(-5.4f32, 4.4f32, 0xF26AA8), (5.6, 3.6, 0x5BB8E8), (-10.4, 3.2, 0xF7A24A)] { k.paint(0xFFFFFF).rod(p(x, 0.0, -0.6), p(x, h, -0.6), 0.14, 6.0).shiny(c, 0.8).ell(p(x, h + 1.2, -0.6), p(1.35, 1.35, 0.4), 5.0).paint(0xFFFFFF); let mut line = vec![]; for i in to(0.0, 22.0) { let a = i * 0.55; line.push(p(x + 0.055 * i * cos(a), h + 1.2 + 0.055 * i * sin(a), -1.04 + 0.012 * i)); } k.tube(&line, 0.1, 0.1, 5.0); }
			for (x, c) in [(-6.6f32, 0xE23B5A), (6.8, 0x7DD45A), (9.8, 0xF7D04A)] { k.shiny(c, 0.8).ball(x, 0.55, -1.6, 0.55, 3.0).cone(p(x - 0.45, 0.55, -1.6), p(x - 1.1, 0.75, -1.6), 0.08, 0.38, 6.0).cone(p(x + 0.45, 0.55, -1.6), p(x + 1.1, 0.4, -1.6), 0.08, 0.38, 6.0); }
			k.paint(0xFFFFFF); for s in [-1.0f32, 1.0] { k.ell(p(s * 8.0, 0.1, 0.0), p(1.9, 0.5, 1.5), 3.0); }
		}
		"palace" => {
			for (x, w, h) in [(-11.0f32, 5.0f32, 18.0f32), (-5.0, 6.0, 26.0), (2.0, 7.0, 34.0), (9.0, 6.0, 24.0), (14.0, 4.0, 16.0)] {
				for y in [0.6f32, h * 0.52, h - 0.6] { k.shiny(0xF7C52E, 0.7).at(x, y, 0.0, 0.0, 0.0, 0.0).lathe(&[v(w * 0.48, -0.25), v(w * 0.53, 0.0), v(w * 0.48, 0.25)], 20.0); } k.origin();
				for j in to(1.0, h / 6.0) { let y = j * 6.0; let z = -w / 2.0 - 0.12; k.shiny(0xFFFFFF, 0.4).tube(&[p(x - w * 0.14, y - 1.1, z), p(x - w * 0.14, y + 0.8, z), p(x, y + 1.5, z), p(x + w * 0.14, y + 0.8, z), p(x + w * 0.14, y - 1.1, z)], 0.13, 0.13, 5.0).bx(p(x, y - 1.2, z - 0.15), p(w * 0.42, 0.26, 0.6), 0.08, 1.0); }
				// spicchi della cupola, guglia e bandierina
				k.shiny(0xE0A81E, 0.8); for i in to(0.0, 7.0) { let a = PI + (i + 0.5) * PI / 7.0; let at = |q: f32, y: f32| p(x + q * w * cos(a), h + y * w, q * w * sin(a)); k.tube(&[at(0.47, 0.0), at(0.635, 0.28), at(0.515, 0.6), at(0.17, 0.95), at(0.02, 1.3)], 0.1, 0.05, 4.0); } k.ball(x, h + w * 1.4, 0.0, w * 0.07, 3.0).rod(p(x, h + w * 1.35, 0.0), p(x, h + w * 1.75, 0.0), 0.08, 4.0).paint(0xE23B8A).cone(p(x, h + w * 1.68, 0.0), p(x + w * 0.36, h + w * 1.64, 0.0), w * 0.1, 0.02, 4.0);
			}
		}
		_ => return false,
	}
	true
}

/// Particolari di un varco, nello stesso spazio del pezzo grande.
pub fn gate(k: &mut MeshKit, name: &str) -> bool {
	match name {
		"littledoor" => { for (x, y) in [(-2.2f32, 1.2f32), (-2.25, 3.4), (-2.15, 5.4), (2.2, 2.2), (2.25, 4.6)] { k.paint(0x4F9A3A).ell(p(x + 0.3, y + 0.25, -1.62), p(0.36, 0.2, 0.1), 2.0).ell(p(x - 0.3, y - 0.2, -1.62), p(0.36, 0.2, 0.1), 2.0); bloom(k, p(x, y, -1.72), 0.44, 0xF26A8A, 0xFFE24A); } k.shiny(0xF7C52E, 0.8).ball(0.0, 7.6, -0.6, 0.42, 3.0); studs(k, p(-2.0, 6.9, -1.66), p(2.0, 6.9, -1.66), 6, 0.13); }
		"whale" => {
			// solchi della gola, cicatrici, denti di cane di mare, pinna, palpebra
			k.shiny(0xA9C2D4, 0.3); for i in to(0.0, 7.0) { let y = 4.0 - i * 0.5; let z = 1.2 + 5.24 * sqrt(max(0.0, 1.0 - ((y - 3.6) / 3.86).powi(2))); k.tube(&[p(2.0 - i * 0.2, y, z * 0.76), p(-0.8, y - 0.1, z * 0.96 + 0.1), p(-3.0, y - 0.05, z + 0.03), p(-5.6, y + 0.2, z * 0.92 + 0.08)], 0.09, 0.05, 4.0); }
			k.shiny(0x2F5A80, 0.5).at(-4.8, 4.3, 6.6, 20.0, 0.0, 34.0).ell(p(-1.4, 0.0, 0.3), p(2.9, 1.1, 0.4), 5.0).origin().paint(0x2C4F70).tube(&[p(0.7, 9.4, 5.9), p(1.6, 9.75, 6.1), p(2.5, 9.2, 5.6)], 0.24, 0.14, 6.0).paint(0xFFFFFF).ball(2.25, 8.85, 6.72, 0.15, 2.0);
			k.shiny(0x6A98BE, 0.6); let mut r = Seeded::new(9); for _ in 0..16 { let d = p(r.range(-1.0, 0.5), r.range(0.1, 0.9), 1.0).norm(); k.ell(p(-3.5, 7.4, 1.5) + d.mul_each(p(8.0, 6.6, 5.6)) * 0.99, p(r.range(0.2, 0.55), r.range(0.15, 0.4), 0.12), 2.0); }
			k.paint(0xF0E9D8); for (x, y) in [(-7.4f32, 9.4f32), (-6.8, 9.9), (-7.1, 8.9), (2.7, 11.0), (2.1, 11.5)] { let z = 1.5 + 5.6 * sqrt(max(0.0, 1.0 - ((x + 3.5) / 8.0).powi(2) - ((y - 7.4) / 6.6).powi(2))); k.cone(p(x, y, z - 0.1), p(x, y, z + 0.4), 0.38, 0.18, 7.0); }
			k.paint(0xFFFFFF); for i in to(0.0, 6.0) { let t = i / 6.0; k.cone(p(lerp(-0.4, 3.2, t), 5.05 - 0.3 * t, lerp(6.6, 3.6, t * t)), p(lerp(-0.4, 3.2, t), 4.3 - 0.3 * t, lerp(6.62, 3.7, t * t)), 0.24, 0.03, 5.0); }
		}
		"dragon" => {
			let mut r = Seeded::new(3); let green = 0x4FB87A;
			for i in to(0.0, 7.0) { for j in to(0.0, 5.0) { let a = -0.35 + j * 0.36; let x = -4.9 + i * 1.0 + (j % 2.0) * 0.5; let u = sqrt(max(0.0, 1.0 - ((x + 1.6) / 4.2).powi(2))); if u > 0.4 { k.shiny(if r.unit() > 0.5 { 0x6BD193 } else { 0x3A9A62 }, 0.7).att(p(x, 3.6 + 3.4 * u * sin(a), 2.8 * u * cos(a)), Q::euler(-a * 57.3, 0.0, 0.0)).ell(V3::ZERO, p(0.44, 0.34, 0.12), 2.0); } } } k.origin();
			for i in to(0.0, 9.0) { let t = i / 8.0; let y = lerp(4.4, 11.0, t); let x = 0.8 + 1.5 * (t * 1.9).sin() + 1.2 * (1.0 - t * 0.35) - 0.25 * t; k.paint(if i % 2.0 == 0.0 { 0xF7E9A0 } else { 0xE8D37C }).ell(p(x, y, 0.0), p(0.75, 0.5, 1.25 - t * 0.35), 3.0); }
			k.paint(0xF7F0D8); for (x, z) in [(1.6f32, 2.3f32), (-3.0, 2.4), (1.6, -2.3), (-3.0, -2.4)] { for q in [-0.42f32, 0.0, 0.42] { k.cone(p(x + 0.5, 0.3, z + q), p(x + 1.25, 0.05, z + q * 1.2), 0.22, 0.02, 5.0); } }
			k.shiny(tone(green, 0.8), 0.5).cone(p(-10.5, 3.9, 3.0), p(-11.4, 5.6, 3.4), 0.75, 0.03, 4.0).cone(p(-10.5, 3.9, 3.0), p(-9.6, 5.2, 3.2), 0.6, 0.03, 4.0);
			// collana di Morfeo con la stella
			k.shiny(0xF7C52E, 0.8).at(1.9, 9.4, 0.0, 0.0, 0.0, 6.0).lathe(&[v(1.35, -0.2), v(1.62, 0.0), v(1.35, 0.2)], 18.0).origin(); k.at(3.45, 8.7, 0.2, 0.0, 90.0, 0.0); props::star(k.shiny(0xFFE24A, 0.9), 0.62, 0.2); k.origin();
		}
		"templedoor" => {
			// il volto di pietra: naso, denti, sopracciglia, orecchini; bassorilievi sui blocchi
			k.paint(0x9A9074).limb(p(0.0, 8.2, -2.9), p(0.0, 7.0, -3.2), 0.32, 0.55, 8.0); for s in [-1.0f32, 1.0] { k.limb(p(s * 0.35, 9.0, -2.95), p(s * 1.6, 9.4, -2.6), 0.24, 0.16, 6.0).ell(p(s * 2.6, 7.4, -2.0), p(0.5, 1.0, 0.5), 3.0).shiny(0xF7C52E, 0.8).ball(s * 2.65, 6.2, -2.3, 0.36, 3.0).paint(0x9A9074); } k.paint(0xF1EAD2); for i in upto(-2.0, 2.0) { k.bx(p(i * 0.46, 6.15, -2.96), p(0.36, 0.4, 0.2), 0.06, 1.0); }
			for i in upto(-3.0, 3.0) { let a = PI / 2.0 + i * 0.32; k.paint(if i % 2.0 == 0.0 { 0xC8743A } else { 0x7FA06A }).cone(p(2.4 * cos(a), 7.8 + 2.9 * sin(a), -2.1), p(3.3 * cos(a), 7.8 + 4.0 * sin(a), -2.2), 0.5, 0.08, 5.0); }
			for y in [1.4f32, 4.2] { for x in [-1.7f32, 1.7] { let mut line = vec![]; for i in to(0.0, 14.0) { let a = i * 0.6; let q = 0.09 + i * 0.062; line.push(p(x + q * cos(a), y + q * sin(a), -2.06)); } k.paint(0x8A8068).tube(&line, 0.09, 0.09, 4.0); } } foot(k, 3.4, -2.4, 0x5DAE3A, 5);
		}
		"toylandgate" => { for s in [-1.0f32, 1.0] { for i in to(0.0, 7.0) { k.shiny(0xF7D04A, 0.7).ball(s * 2.3, 1.0 + i * 1.9, -2.05, 0.2, 2.0); } k.shiny(0xF7D04A, 0.7).ell(p(s * 2.2, 14.95, 0.0), p(0.3, 0.3, 0.3), 2.0); } for (x, y, c) in [(-1.2f32, 3.8f32, 0x5BB8E8), (1.2, 3.8, 0x7DD45A), (0.0, 1.9, 0xF26AA8), (0.0, 12.0, 0xF7A24A)] { k.shiny(c, 0.7).ell(p(x, y, -2.1), p(0.75, 0.75, 0.2), 4.0).paint(0xFFFFFF).ell(p(x, y, -2.26), p(0.34, 0.34, 0.1), 3.0); } k.paint(0x23273A).ball(-0.5, 8.35, -2.72, 0.17, 2.0).ball(0.5, 8.35, -2.72, 0.17, 2.0).tube(&[p(-0.6, 7.6, -2.7), p(0.0, 7.3, -2.74), p(0.6, 7.6, -2.7)], 0.08, 0.08, 5.0); }
		"tollgate" => {
			let mut r = Seeded::new(6); for _ in 0..16 { k.paint(vary(&mut r, 0xD9BFA0, 0.12)).bx(p(r.range(-1.8, 1.8), round(r.range(1.0, 9.0)), 2.98), p(1.0, 0.5, 0.14), 0.06, 1.0); } window(k, 0.0, 6.0, 2.8, 2.3, 2.3, 0xFFFFFF);
			k.paint(0x6E2C2C); for i in to(0.0, 5.0) { let q = 3.0 * (1.0 - i * 0.19); k.bx(p(0.0, 10.1 + i * 0.7, 5.0 - q * 1.02), p(q * 2.0, 0.16, 0.3), 0.05, 1.0); } k.paint(0x3B3546).rod(p(-1.9, 8.6, 2.9), p(-1.9, 8.6, 1.9), 0.09, 4.0).shiny(0xFFE98A, 0.9).ball(-1.9, 8.2, 1.9, 0.36, 3.0);
			k.shiny(0x5A5E6B, 0.7).bx(p(0.0, 3.4, -0.75), p(1.7, 1.0, 0.5), 0.2, 2.0).ball(0.0, 3.4, -1.3, 0.3, 3.0); studs(k, p(-0.5, 0.6, -0.76), p(0.5, 0.6, -0.76), 2, 0.12);
		}
		"whitecat" => { k.paint(0xDCDCE8); for i in to(0.0, 5.0) { let y = 2.0 + i * 1.0; let q = 3.02 - i * 0.32; for s in [-1.0f32, 1.0] { k.tube(&[p(-q * 0.55, y, s * q * 0.84), p(-q * 0.15, y - 0.25, s * q * 1.0), p(q * 0.25, y - 0.1, s * q * 0.96)], 0.12, 0.03, 4.0); } } k.paint(0xFFFFFF); for i in to(0.0, 9.0) { let a = i * 0.32 - 1.28; k.cone(p(1.35 * cos(a), 6.6, 1.35 * sin(a)), p(2.2 * cos(a), 5.3 - (i % 2.0) * 0.5, 2.0 * sin(a)), 0.36, 0.03, 5.0); } k.paint(0xB8B8C8); for z in [-0.9f32, 0.9] { for q in [-0.28f32, 0.0, 0.28] { k.rod(p(3.35, 0.65, z + q), p(3.6, 0.35, z + q), 0.04, 4.0); } } }
		"scarecrow" => { k.paint(0x7A9AC8).bx(p(0.5, 5.6, -1.62), p(0.95, 0.95, 0.14), 0.05, 1.0).paint(0xC0392B).bx(p(-0.6, 4.4, -1.78), p(0.8, 0.8, 0.14), 0.05, 1.0).paint(0x5E3A1C); for i in upto(-1.0, 1.0) { k.rod(p(0.5 + i * 0.3, 6.0, -1.74), p(0.5 + i * 0.3, 6.25, -1.68), 0.035, 3.0).rod(p(-0.6 + i * 0.26, 4.74, -1.88), p(-0.6 + i * 0.26, 4.98, -1.82), 0.035, 3.0); } k.paint(0x8A5A30).at(0.0, 3.6, 0.0, 0.0, 0.0, 0.0).lathe(&[v(1.86, -0.14), v(2.02, 0.0), v(1.86, 0.14)], 14.0).origin().tube(&[p(0.2, 3.6, -1.95), p(0.4, 3.0, -2.05), p(0.3, 2.4, -2.0)], 0.1, 0.06, 5.0).paint(0xE0B040); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.cone(p(1.8 * cos(a), 3.1, 1.8 * sin(a)), p(2.1 * cos(a), 2.1 - (i % 3.0) * 0.2, 2.1 * sin(a)), 0.2, 0.02, 4.0); } k.shiny(0x2B2836, 0.4).ell(p(-3.0, 8.5, 0.0), p(0.75, 0.55, 0.5), 4.0).ball(-2.35, 9.0, 0.0, 0.4, 3.0).cone(p(-3.5, 8.5, 0.0), p(-4.5, 8.2, 0.0), 0.3, 0.12, 5.0).paint(0xF7A24A).cone(p(-2.05, 9.0, 0.0), p(-1.5, 8.9, 0.0), 0.15, 0.02, 5.0).paint(0xFFFFFF).ball(-2.2, 9.12, -0.32, 0.11, 2.0); }
		_ => return false,
	}
	true
}

/// Particolari di un mezzo largo `w`.
pub fn lift(k: &mut MeshKit, name: &str, w: f32) -> bool {
	let half = w / 2.0;
	match name {
		"saucer" => { for i in to(0.0, 18.0) { let a = i * PI / 9.0; k.shiny(if i % 2.0 == 0.0 { 0xF26A8A } else { 0xF7D04A }, 0.7).ell(p(4.05 * cos(a), 0.98, 1.0 + 4.05 * sin(a)), p(0.3, 0.05, 0.3), 2.0).ball(4.55 * cos(a), 0.2, 1.0 + 4.55 * sin(a), 0.17, 2.0); } }
		"rowboat" | "boat" => {
			let c = if name == "boat" { 0x1F7440 } else { 0xB02626 };
			k.paint(c); for y in [-0.35f32, -0.85] { k.bx(p(0.0, y, -2.62), p(w - 2.8, 0.09, 0.14), 0.03, 1.0); } k.paint(0x8A5A30).bx(p(0.0, 0.98, -2.5), p(w - 1.2, 0.22, 0.4), 0.1, 2.0); k.shiny(0xF7D04A, 0.7); studs(k, p(-half + 1.8, 0.3, -2.88), p(half - 1.8, 0.3, -2.88), 7, 0.11);
			k.paint(0x9A6A3C); for z in [-1.0f32, 0.4, 1.8, 3.2] { k.bx(p(0.0, 1.0, z), p(w - 1.6, 0.03, 0.07), 0.01, 1.0); } if name == "rowboat" { k.paint(0xE23B3B).ell(p(2.75, -1.7, -4.05), p(0.75, 0.38, 0.12), 3.0).shiny(0x8A8F9C, 0.7).ball(-0.1, 0.95, -2.95, 0.24, 2.0); } else { k.paint(0xFFFFFF).ell(p(half - 1.6, 0.3, -2.9), p(0.8, 0.8, 0.2), 4.0).paint(c).ell(p(half - 1.6, 0.3, -3.02), p(0.4, 0.4, 0.14), 3.0); }
			k.paint(0xE8D8B0).tube(&[p(half + 0.9, 1.4, 1.0), p(half + 1.2, 0.6, 0.4), p(half + 0.6, -0.4, 0.0)], 0.12, 0.1, 5.0);
		}
		"raft" => { for i in to(0.0, 6.0) { let z = -2.6 + i * 1.5; for s in [-1.0f32, 1.0] { k.paint(0xE0B98A).cone(p(s * half, 0.25, z), p(s * (half + 0.05), 0.25, z), 0.6, 0.6, 9.0).paint(0xB98652).cone(p(s * (half + 0.05), 0.25, z), p(s * (half + 0.08), 0.25, z), 0.32, 0.32, 9.0); } k.paint(0x7E5232).ell(p(-half + 2.8 + i * 0.9, 0.96, z), p(0.4, 0.05, 0.2), 2.0); } k.paint(0xC9B48A); for x in [-half + 1.6, half - 1.6] { for i in to(0.0, 5.0) { k.bx(p(x + (i - 2.0) * 0.08, 0.98, -2.6 + i * 1.5), p(0.72, 0.2, 0.24), 0.08, 1.0); } k.tube(&[p(x, 0.9, -3.4), p(x + 0.3, 0.1, -3.55), p(x + 0.1, -0.5, -3.4)], 0.12, 0.05, 5.0); } k.paint(0x7E5232); for x in [-2.4f32, 0.2, 2.2] { k.tube(&[p(x - 0.9, 0.3, -3.34), p(x, 0.42, -3.35), p(x + 0.9, 0.26, -3.34)], 0.05, 0.02, 4.0); } }
		"log" => { k.paint(0x6B4326); for i in to(0.0, 5.0) { let a = -1.0 + i * 0.42; let (y, z) = (-0.4 + 1.5 * sin(a), 1.0 - 1.5 * cos(a)); k.tube(&[p(-half + 0.3, y, z), p(-half * 0.3, y + 0.07, z), p(half * 0.3, y - 0.07, z), p(half - 0.4, y, z)], 0.07, 0.04, 4.0); } k.paint(0xB98652); for q in [1.0f32, 0.62, 0.3] { k.at(half + 0.09, -0.4, 1.0, 0.0, 0.0, 90.0).lathe(&[v(q - 0.06, 0.0), v(q, 0.05), v(q + 0.06, 0.0)], 14.0); } k.origin().paint(0x8A5A34).tube(&[p(-half * 0.5, 0.6, -0.1), p(-half * 0.5 - 0.6, 1.2, -1.1), p(-half * 0.5 - 0.6, 1.7, -1.5)], 0.34, 0.16, 7.0).paint(0x5DBB4A).ell(p(-half * 0.5 - 0.3, 1.9, -1.6), p(0.5, 0.14, 0.26), 2.0).paint(0xF2872E); for (x, q) in [(1.4f32, 0.5f32), (2.2, 0.36)] { k.ell(p(x, -0.2, -0.5), p(q, q * 0.3, q * 0.8), 3.0); } }
		"hotairbasket" => {
			k.paint(0xA9713A); for y in [-0.6f32, -0.2, 0.2, 0.6] { for i in to(0.0, w) { let x = i - half + 0.5; k.bx(p(x, y, -2.06 - 0.08 * ((i + y * 2.5) % 2.0).abs()), p(0.86, 0.26, 0.16), 0.07, 1.0); } } k.paint(0x7A4A22).rod(p(-half, 1.0, -2.0), p(half, 1.0, -2.0), 0.24, 7.0).rod(p(-half, -1.0, -2.0), p(half, -1.0, -2.0), 0.2, 7.0);
			for x in [-half + 1.4, half - 1.4] { k.paint(0xE8D8B0).rod(p(x, 0.9, -2.3), p(x, -0.6, -2.5), 0.06, 4.0).paint(0xD9B77A).ell(p(x, -1.1, -2.5), p(0.5, 0.62, 0.42), 4.0).paint(0x8A5A30).ball(x, -0.55, -2.5, 0.17, 2.0); }
			// cuciture del pallone, corona, stemma
			k.at(0.0, 0.0, 4.4, 0.0, 0.0, 0.0).paint(0xC9A23A); for i in to(0.0, 11.0) { let a = PI + i * PI / 10.0; let at = |q: f32, y: f32| p(q * cos(a), y, q * sin(a)); k.tube(&[at(1.42, 13.0), at(4.45, 16.6), at(6.26, 20.6), at(5.86, 24.4), at(3.65, 27.2), at(0.1, 28.3)], 0.08, 0.05, 4.0); } k.shiny(0xF7C52E, 0.6).lathe(&[v(6.2, 20.4), v(6.4, 20.7), v(6.2, 21.0)], 26.0).lathe(&[v(1.4, 12.8), v(1.62, 13.0), v(1.45, 13.3)], 16.0).origin(); k.at(0.0, 22.6, -1.95, 0.0, 0.0, 0.0); props::star(k.shiny(0xFFE24A, 0.7), 1.9, 0.4); k.origin();
		}
		"walkingbed" => {
			k.paint(0xF4F4FF).ell(p(-half + 1.9, 1.25, 1.0), p(1.3, 0.5, 2.0), 5.0).paint(0x5472CC); for i in to(0.0, 4.0) { let x = -half + 3.6 + i * (w - 4.6) / 3.5; k.bx(p(x, 0.56, 1.0), p(0.16, 1.05, 5.96), 0.05, 1.0); } for i in to(0.0, 5.0) { let x = -half + 3.2 + i * (w - 4.6) / 4.6; k.at(x + 0.4, 0.5, -2.02, 0.0, 0.0, 0.0); props::star(k.paint(0xFFE98A), 0.32, 0.08); } k.origin().paint(0xFFFFFF).bx(p(-half + 3.0, 0.62, 1.0), p(0.8, 1.02, 6.0), 0.2, 2.0);
			k.shiny(0xF7C52E, 0.7).ball(-half, 3.0, -1.9, 0.42, 3.0).ball(-half, 3.0, 3.9, 0.42, 3.0).paint(0x7E5232).bx(p(0.0, -0.5, -2.04), p(w - 1.0, 0.14, 0.1), 0.03, 1.0);
		}
		_ => return false,
	}
	true
}

/// Finiture dei cappelli.
pub fn hat(k: &mut MeshKit, kind: &str) {
	match kind {
		"top" => { k.shiny(0xF7D04A, 0.8).bx(p(1.0, 1.04, 0.0), p(0.12, 0.4, 0.46), 0.06, 1.0).paint(0x3B3746).lathe(&[v(1.52, 0.74), v(1.66, 0.8), v(1.52, 0.86)], 20.0).paint(0xFFFFFF).bx(p(0.75, 1.5, -0.8), p(0.06, 0.6, 0.44), 0.02, 1.0); }
		"cone" => { k.shiny(0xF7C52E, 0.8).tube(&[p(0.98, 0.86, -0.24), p(0.92, 1.18, -0.24), p(0.92, 1.18, 0.24), p(0.98, 0.86, 0.24), p(0.98, 0.86, -0.24)], 0.06, 0.06, 5.0).paint(0x1F1B2C).lathe(&[v(1.62, 0.58), v(1.78, 0.64), v(1.64, 0.72)], 18.0).paint(0x4FA05A).bx(p(0.55, 1.9, -0.36), p(0.16, 0.36, 0.34), 0.04, 1.0).paint(0x2F2A3D).tube(&[p(0.0, 3.1, 0.0), p(-0.2, 3.5, 0.0), p(-0.6, 3.6, 0.0)], 0.2, 0.05, 6.0); }
		"straw" => { k.paint(0xC99B34); for q in [1.15f32, 1.4, 1.62] { k.lathe(&[v(q - 0.04, 0.7 - q * 0.03), v(q, 0.76 - q * 0.03), v(q + 0.04, 0.7 - q * 0.03)], 18.0); } for y in [1.12f32, 1.32, 1.5] { let q = 0.98 - (y - 0.7) * 0.28; k.lathe(&[v(q - 0.06, y - 0.03), v(q, y), v(q - 0.06, y + 0.03)], 16.0); } let mut r = Seeded::new(3); for i in to(0.0, 16.0) { let a = i * PI / 8.0; k.paint(vary(&mut r, 0xE8C04E, 0.14)).cone(p(1.72 * cos(a), 0.6, 1.72 * sin(a)), p(2.02 * cos(a + 0.05), 0.56 + r.range(-0.08, 0.12), 2.02 * sin(a + 0.05)), 0.07, 0.01, 3.0); } }
		"bandana" => { k.paint(0xFFFFFF); for i in to(0.0, 14.0) { let a = i * 2.4; let t = 0.15 + (i % 4.0) * 0.22; let q = lerp(1.19, 0.72, t * t); k.ball(q * cos(a), 0.36 + t * 0.78, q * sin(a), 0.085, 1.0); } k.paint(0xA82334).lathe(&[v(1.17, 0.28), v(1.25, 0.36), v(1.17, 0.46)], 18.0).ball(-1.15, 0.38, 0.2, 0.24, 2.0).paint(0xD8344A).limb(p(-1.15, 0.36, 0.2), p(-1.75, 0.2, 0.0), 0.2, 0.06, 6.0); }
		"pirate" => { k.shiny(0xF7D04A, 0.6).tube(&[p(0.35, 1.52, -1.7), p(0.85, 1.32, 0.0), p(0.35, 1.52, 1.7)], 0.08, 0.08, 5.0).tube(&[p(0.35, 1.52, 1.7), p(-1.2, 1.46, 0.0), p(0.35, 1.52, -1.7)], 0.08, 0.08, 5.0).paint(0x23273A).ball(1.36, 1.04, -0.09, 0.055, 1.0).ball(1.36, 1.04, 0.09, 0.055, 1.0).paint(0xFFFFFF); for s in [-1.0f32, 1.0] { k.rod(p(1.22, 0.74, s * 0.34), p(1.22, 1.24, s * -0.34), 0.05, 4.0).ball(1.22, 0.74, s * 0.36, 0.08, 1.0); } k.paint(0xF7E9A0); for i in to(0.0, 6.0) { let t = i / 6.0; k.ell(p(-0.4 - t * 0.9, 1.7 + t * 0.95, 0.75 + t * 0.55), p(0.3 - t * 0.1, 0.14, 0.2), 2.0); } }
		"soldier" => { k.paint(0xF4F4FA).lathe(&[v(1.1, 0.68), v(1.16, 0.76), v(1.1, 0.84)], 18.0).shiny(0xF7D04A, 0.6).lathe(&[v(1.1, 1.92), v(1.18, 2.02), v(1.1, 2.1)], 18.0).paint(0xE23B3B).ell(p(0.8, 2.5, 0.0), p(0.24, 0.6, 0.24), 4.0).paint(0x23273A); for z in [-1.0f32, 1.0] { k.tube(&[p(0.5, 0.6, z * 1.06), p(0.66, -0.3, z * 1.04), p(0.7, -0.9, z * 0.5)], 0.05, 0.05, 4.0); } }
		"bicorne" => { k.shiny(0xF7D04A, 0.6).tube(&[p(0.3, 0.7, -1.8), p(0.6, 1.3, -0.9), p(0.66, 1.62, 0.0), p(0.6, 1.3, 0.9), p(0.3, 0.7, 1.8)], 0.08, 0.08, 5.0).paint(0xE23B3B).ell(p(0.7, 1.0, 0.0), p(0.14, 0.32, 0.32), 3.0).paint(0xFFFFFF).ell(p(0.78, 1.0, 0.0), p(0.1, 0.18, 0.18), 2.0); for z in [-1.0f32, 1.0] { k.shiny(0xF7D04A, 0.6).cone(p(0.1, 0.7, z * 1.8), p(0.1, 0.2, z * 2.0), 0.08, 0.2, 6.0); } }
		"crown" => { let c = [0xE23B5A, 0x3F7FD8, 0x3FA95A]; for i in to(0.0, 7.0) { let a = i * PI * 2.0 / 7.0; k.shiny(0xFFF0B0, 0.9).ball(1.12 * cos(a), 1.8, 1.12 * sin(a), 0.11, 2.0).shiny(c[i as usize % 3], 0.9).ell(p(1.07 * cos(a + 0.45), 0.94, 1.07 * sin(a + 0.45)), p(0.12, 0.13, 0.12), 2.0); } k.shiny(0xE0A81E, 0.8); for y in [0.72f32, 1.16] { k.lathe(&[v(0.98 + y * 0.07, y - 0.05), v(1.06 + y * 0.07, y), v(0.98 + y * 0.07, y + 0.05)], 20.0); } }
		"feather" => { k.paint(0x2F7A3A).lathe(&[v(1.3, 0.42), v(1.4, 0.5), v(1.3, 0.58)], 18.0).paint(0xF2D27A); for i in to(0.0, 12.0) { let a = i * PI / 6.0; k.rod(p(1.24 * cos(a), 0.66, 1.24 * sin(a)), p(1.24 * cos(a + 0.2), 0.66, 1.24 * sin(a + 0.2)), 0.025, 3.0); } k.paint(0xC22B3B); for i in to(0.0, 6.0) { let t = i / 6.0; k.ell(p(-0.7 - t * 1.0, 1.35 + t * 0.6, -1.0), p(0.24, 0.13, 0.05), 2.0); } }
		"paper" => { k.paint(0xE3D4AE); for i in to(0.0, 8.0) { let a = i * PI / 4.0; k.rod(p(-0.1 + 1.16 * cos(a), 0.7, 1.16 * sin(a)), p(-0.28 + 0.1 * cos(a), 2.75, 0.1 * sin(a)), 0.022, 3.0); } k.paint(0xE23B3B); for (a, y) in [(0.2f32, 1.3f32), (-0.7, 1.7), (1.1, 1.5), (-1.3, 1.25), (0.3, 2.1)] { let q = 1.2 * (1.0 - (y - 0.55) / 2.35); k.ball(-0.1 - (y - 0.55) * 0.085 + q * cos(a), y, q * sin(a), 0.09, 1.0); } }
		"gnome" => { k.paint(0xFFFFFF).lathe(&[v(1.14, 0.34), v(1.28, 0.46), v(1.14, 0.6)], 18.0).paint(0xB82B2B); for y in [0.95f32, 1.3] { let q = lerp(1.1, 0.7, (y - 0.9) / 0.7); k.lathe(&[v(q - 0.02, y - 0.03), v(q + 0.05, y), v(q - 0.02, y + 0.03)], 16.0); } }
		"cap" => { k.paint(0x2F5590).ball(0.0, 1.28, 0.0, 0.13, 2.0); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.tube(&[p(1.19 * cos(a), 0.5, 1.19 * sin(a)), p(0.98 * cos(a), 0.98, 0.98 * sin(a)), p(0.1 * cos(a), 1.27, 0.1 * sin(a))], 0.025, 0.025, 3.0); } }
		"captain" => { k.shiny(0xF7D04A, 0.7).rod(p(1.24, 0.82, 0.0), p(1.24, 1.1, 0.0), 0.04, 4.0).tube(&[p(1.24, 0.92, -0.16), p(1.25, 0.8, 0.0), p(1.24, 0.92, 0.16)], 0.04, 0.04, 4.0).ball(1.24, 1.14, 0.0, 0.06, 1.0).paint(0xFFFFFF).lathe(&[v(1.17, 1.12), v(1.0, 1.24), v(0.0, 1.3)], 18.0); }
		"nightcap" => { k.paint(0x8FC3FF); for (q, y) in [(1.12f32, 0.7f32), (0.86, 1.05)] { k.lathe(&[v(q, y - 0.07), v(q + 0.05, y), v(q - 0.05, y + 0.07)], 16.0); } k.paint(0xFFFFFF).lathe(&[v(1.14, 0.3), v(1.26, 0.4), v(1.14, 0.5)], 16.0); }
		"bonnet" => { k.paint(0xF4F4FA); for z in [-1.0f32, 1.0] { k.tube(&[p(0.3, 0.3, z * 1.25), p(0.6, -0.5, z * 1.1), p(0.7, -1.0, z * 0.4)], 0.09, 0.07, 5.0); } k.paint(0x8FC3FF).ell(p(1.24, 0.82, -0.26), p(0.1, 0.18, 0.24), 2.0).ell(p(1.24, 0.82, 0.26), p(0.1, 0.18, 0.24), 2.0).ball(1.28, 0.82, 0.0, 0.1, 1.0); }
		_ => {}
	}
}

/// Finiture degli oggetti delle casse.
pub fn item(k: &mut MeshKit, i: i32) {
	match i {
		8 => { k.shiny(0xE23B5A, 0.9).ell(p(0.0, 1.2, 0.0), p(0.3, 0.3, 0.2), 4.0).shiny(0xFFE27A, 0.9); for y in [0.35f32, 0.1, -1.95] { k.at(0.0, y, 0.0, 0.0, 0.0, 0.0).lathe(&[v(0.18, -0.09), v(0.32, 0.0), v(0.18, 0.09)], 12.0); } k.origin().bx(p(0.82, -1.78, 0.0), p(0.16, 0.24, 0.28), 0.04, 1.0).bx(p(0.62, -1.18, 0.0), p(0.16, 0.24, 0.28), 0.04, 1.0); }
		9 => { k.paint(0xF26A94); for i in to(0.0, 4.0) { k.att(p(-0.55 - i * 0.12, -0.55 + i * 0.03, -0.52), Q::rot_z(200.0 + i * 9.0)).ell(p(0.35, 0.0, 0.0), p(0.5, 0.17, 0.07), 2.0); } k.origin().paint(0x23273A).ball(0.78, 1.36, -0.41, 0.055, 1.0).paint(0xF7A0B8); for (x, z) in [(-0.5f32, -0.1f32), (0.0, 0.1)] { k.ball(x + 0.02, -1.55, z, 0.12, 2.0).limb(p(x, -2.0, z), p(x + 0.4, -2.05, z), 0.07, 0.05, 4.0); } }
		10 => { k.paint(0xA9713A); for y in [1.15f32, 1.4] { k.lathe(&[v(0.44, y - 0.04), v(0.5, y), v(0.44, y + 0.04)], 12.0); } k.shiny(0xFFF3A0, 0.9).lathe(&[v(1.13, -1.2), v(1.33, -0.75), v(1.2, -0.45)], 16.0).paint(0xF26A8A).lathe(&[v(0.5, 0.72), v(0.62, 0.82), v(0.5, 0.92)], 14.0).tube(&[p(0.5, 0.8, -0.3), p(0.9, 0.5, -0.5), p(0.95, 0.1, -0.6)], 0.08, 0.03, 4.0); }
		12 => { k.shiny(0x7E8896, 0.7); for y in [-1.0f32, 0.1] { let q = 1.1 + (y + 1.7) * 0.217; k.lathe(&[v(q - 0.02, y - 0.08), v(q + 0.08, y), v(q, y + 0.08)], 20.0); } k.paint(0xC98A4A).limb(p(-0.45, 1.78, 0.0), p(0.45, 1.78, 0.0), 0.16, 0.16, 7.0).shiny(0xE9FAFF, 0.9).ell(p(-0.4, 0.46, -0.5), p(0.4, 0.04, 0.12), 2.0).ball(-1.5, 0.52, 0.0, 0.15, 2.0).ball(1.5, 0.52, 0.0, 0.15, 2.0); }
		13 => { k.shiny(0xF7D04A, 0.8); for y in [-1.55f32, -0.75] { k.lathe(&[v(1.26, y - 0.08), v(1.38, y), v(1.26, y + 0.08)], 18.0); } k.paint(0xFFF1DE).ell(p(0.0, -1.15, -1.28), p(0.55, 0.32, 0.08), 3.0).paint(0x23273A).ell(p(0.0, -1.18, -1.36), p(0.12, 0.17, 0.05), 2.0).shiny(0xD5DCE6, 0.9).lathe(&[v(0.28, 0.3), v(0.4, 0.42), v(0.28, 0.54)], 12.0); }
		14 => { k.shiny(0xC9D2DC, 0.9); for y in [0.45f32, 1.15] { k.lathe(&[v(0.8, y - 0.06), v(0.98, y), v(0.8, y + 0.06)], 16.0); } k.paint(0xFFFFFF).pixels(&["##.", "#.#", "##.", "#..", "#.."], -0.24, -0.35, 0.15, -1.06, -0.9); }
		15 => { k.paint(0x5E3A1C); for i in upto(-1.0, 1.0) { k.tube(&[p(-0.65 + i * 0.1, -1.6, -0.2), p(-0.35 + i * 0.12, -0.9, -0.26), p(-0.05 + i * 0.12, -0.2, -0.26)], 0.04, 0.03, 4.0); } k.shiny(0xFFD94A, 0.6); for (x, y) in [(0.9f32, 1.0f32), (-0.7, 1.4), (0.7, 1.9), (-0.5, 0.5)] { k.ball(x, y, -0.3, 0.09, 1.0); } }
		16 => { k.paint(0x6B4A22); for i in to(0.0, 3.0) { let a = i * 0.45 - 0.45; k.ball(-0.3 + a * 1.8, -1.62, i * 0.2 - 0.2, 0.17, 2.0); } k.paint(0xC9A01E); for i in to(0.0, 3.0) { let a = i * 0.45 - 0.45; k.tube(&[p(-0.55 + a, 1.1, i * 0.2 - 0.52), p(-1.0 + a * 1.3, 0.3, i * 0.2 - 0.56), p(-0.95 + a * 1.6, -0.6, i * 0.2 - 0.5)], 0.04, 0.03, 4.0); } k.shiny(0x3F7FD8, 0.6).ell(p(-0.75, 0.55, -0.6), p(0.2, 0.15, 0.06), 2.0); }
		18 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -30.0).shiny(0x9AA5B4, 0.8); for y in [0.1f32, 1.0] { let q = lerp(0.42, 0.6, y); k.lathe(&[v(q - 0.03, y - 0.09), v(q + 0.07, y), v(q - 0.01, y + 0.09)], 12.0); } for i in to(0.0, 5.0) { let a = i * PI * 0.4; k.cone(p(0.5 * cos(a), 0.6, 0.5 * sin(a)), p(0.78 * cos(a), 0.66, 0.78 * sin(a)), 0.12, 0.02, 5.0); } k.paint(0x3A2110); for y in [-1.55f32, -1.3, -1.05] { k.lathe(&[v(0.3, y - 0.04), v(0.36, y), v(0.3, y + 0.04)], 10.0); } k.origin(); }
		19 => { k.shiny(0xE2700E, 0.6); for i in to(0.0, 4.0) { for j in upto(-1.0, 1.0) { let (x, y) = (0.75 - i * 0.4 + (j % 2.0).abs() * 0.18, j * 0.27); let z = -0.55 * sqrt(max(0.05, 1.0 - ((x - 0.3) / 1.3).powi(2) - (y / 0.8).powi(2))); k.ell(p(x, y, z), p(0.13, 0.13, 0.05), 1.0); } } for a in upto(-2.0, 2.0) { k.rod(p(-0.95, a * 0.06, -0.3), p(-1.8, a * 0.3, -0.62 + abs(a) * 0.12), 0.035, 3.0); } k.shiny(0xBFE9FF, 0.9).ball(1.9, 0.6, 0.0, 0.14, 2.0).ball(2.0, 1.0, 0.0, 0.1, 2.0).paint(0x9A3A10).tube(&[p(1.45, -0.2, -0.28), p(1.32, -0.28, -0.36), p(1.2, -0.2, -0.42)], 0.04, 0.03, 4.0); }
		20 => { k.paint(0x2C5CA6); for s in [-1.0f32, 1.0] { k.tube(&[p(s * 0.1, 0.9, -0.95), p(s * 0.45, 1.3, -0.6), p(s * 0.5, 1.4, 0.0)], 0.18, 0.14, 6.0).bx(p(s * 0.72, -0.85, -0.96), p(0.5, 0.12, 0.2), 0.04, 1.0); let c = p(s * 1.66, -0.42, -0.1); k.ell(c, p(0.4, 0.2, 0.4), 3.0).shiny(0xF7C52E, 0.8).ball(s * 1.66, -0.4, -0.52, 0.08, 1.0).paint(0x2C5CA6); } }
		21 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -40.0).shiny(0x7E8896, 0.8).lathe(&[v(0.16, 0.55), v(0.3, 0.7), v(0.26, 0.95), v(0.14, 1.0)], 12.0).paint(0xF4EBDD).tube(&[p(0.0, -1.0, -0.16), p(0.7, -1.4, -0.2), p(0.5, -2.1, -0.1), p(-0.1, -1.9, -0.2), p(0.3, -1.5, -0.3)], 0.07, 0.05, 5.0).origin(); }
		22 => { k.paint(0x7E4622); for i in upto(-3.0, 3.0) { let a = i * 0.42 - PI / 2.0; k.tube(&[p(1.12 * cos(a), -1.5, 1.12 * sin(a)), p(1.42 * cos(a), 0.0, 1.42 * sin(a)), p(1.12 * cos(a), 1.35, 1.12 * sin(a))], 0.035, 0.035, 3.0); } k.paint(0xFF8A1E); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.cone(p(0.85 + 0.14 * cos(a), 1.7 + 0.14 * sin(a), 0.0), p(0.85 + 0.44 * cos(a), 1.7 + 0.44 * sin(a), 0.0), 0.07, 0.01, 4.0); } }
		23 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -50.0).shiny(0xF7C52E, 0.8); for y in [1.25f32, 1.95] { k.lathe(&[v(0.3, y - 0.06), v(0.4, y), v(0.3, y + 0.06)], 12.0); } k.origin().paint(0x23273A); for (x, y) in [(-1.5f32, 1.0f32), (1.7, -0.6)] { k.ell(p(x, y, -0.2), p(0.2, 0.15, 0.1), 2.0).rod(p(x + 0.17, y, -0.2), p(x + 0.17, y + 0.7, -0.2), 0.04, 4.0).limb(p(x + 0.17, y + 0.7, -0.2), p(x + 0.42, y + 0.45, -0.2), 0.06, 0.03, 4.0); } }
		25 => { k.at(0.0, 0.0, 0.0, 0.0, 0.0, -20.0).shiny(0xE23B5A, 0.9).ball(0.0, 0.55, 0.0, 0.26, 3.0).shiny(0xE0A81E, 0.9); for y in [-1.4f32, -0.7, 0.05] { k.lathe(&[v(0.13, y - 0.09), v(0.26, y), v(0.13, y + 0.09)], 12.0); } k.origin().shiny(0xFFFFFF, 0.9); for (x, y) in [(1.7f32, 1.9f32), (-0.9, 1.7), (1.6, 0.3)] { k.at(x, y, -0.2, 0.0, 0.0, 0.0); props::sparkle(k); } k.origin(); }
		_ => {}
	}
}
