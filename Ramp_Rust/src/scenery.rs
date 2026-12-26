//! Scenario: cielo, colline, mattoni, piattaforme, scale, piante.
#![allow(clippy::all)]
use crate::math::*;
use crate::meshkit::*;


fn tree(k: &mut MeshKit, a: V3, s: f32, r: &mut Seeded) {
	k.paint(0x9A6B45).rod(a, a + V3::UP * s, s * 0.12, 5.0);
	k.paint(vary(r, 0x5FB65A, 0.14));
	if r.below(2.0) == 0.0 { k.ell(a + V3::UP * (s * 1.5), p(s * 0.72, s * 0.85, s * 0.72), 3.0); } else { k.cone(a + V3::UP * (s * 0.6), a + V3::UP * (s * 2.5), s * 0.7, 0.02, 8.0); }
}

pub fn bricks(k: &mut MeshKit, w: f32, h: f32, z0: f32, z1: f32, bw: f32, rows: f32, brick: i32, mortar: i32, seed: f32, ends: Option<&[[f32; 2]]>) {
	let mut r = Seeded::new(seed as i32);
	let bh: f32 = h / rows; let gap: f32 = min(0.16, bh * 0.1); let depth: f32 = z1 - z0;
	for j in to(0.0, rows) {
		let mut from = -w / 2.0; let mut upt = w / 2.0; let y: f32 = -h / 2.0 + (j + 0.5) * bh;
		if let Some(e) = ends { from = -w / 2.0 + e[j as usize][0] * w; upt = -w / 2.0 + e[j as usize][1] * w; }
		k.paint(mortar).bx(p((from + upt) / 2.0, y, (z0 + z1) / 2.0), p(upt - from - gap * 1.5, bh + 0.02 - (if j == rows - 1.0 || j == 0.0 { gap * 3.0 } else { 0.0 }), depth - gap * 2.0), 0.02, 1.0);
		let n = max(1.0, round((upt - from) / bw));
		let step: f32 = (upt - from) / n; let shift: f32 = if j % 2.0 == 0.0 { 0.0 } else { step / 2.0 };
		let cuts = if j == rows - 1.0 { max(1.0, round(depth / (bw * 0.75))) } else { 1.0 }; // la fila in alto si vede anche da sopra
		for i in upto(0.0, n) {
			let a: f32 = max(from, from + i * step - shift); let b: f32 = min(upt, from + (i + 1.0) * step - shift);
			if b - a < 0.2 { continue; }
			for c in to(0.0, cuts) {
				let dz: f32 = depth / cuts;
				k.paint(vary(&mut r, brick, 0.075));
				k.bx(p((a + b) / 2.0, y, z0 + (c + 0.5) * dz), p(b - a - gap, bh - gap, dz - (if cuts > 1.0 { gap } else { 0.0 })), min(0.16, bh * 0.12), 1.0);
			}
		}
	}
}

pub fn grass(k: &mut MeshKit, w: f32, top: f32, z0: f32, z1: f32, grass: i32, soil: i32, drip: i32, drips: &[f32], seed: f32) {
	let mut r = Seeded::new(seed as i32);
	let d: f32 = z1 - z0; let zc: f32 = (z0 + z1) / 2.0; let half: f32 = w / 2.0;
	k.paint(soil).bx(p(0.0, top - 0.72, zc), p(w - 0.5, 1.15, d - 0.5), 0.5, 3.0);
	k.paint(grass).bx(p(0.0, top - 0.26, zc), p(w, 0.62, d), 0.3, 3.0);
	// ciuffi che scendono dal bordo
	let mut x = -half + 0.4;
	while x < half - 0.2 { k.paint(vary(&mut r, grass, 0.08)).ell(p(x, top - 0.5, z0 + 0.12), p(r.range(0.4, 0.62), r.range(0.35, 0.75), 0.28), 2.0); x += r.range(0.55, 0.95); }
	let mut z = z0 + 0.5;
	while z < z1 { for s in [-1.0f32, 1.0] { k.paint(vary(&mut r, grass, 0.08)).ell(p(s * (half - 0.1), top - 0.5, z), p(0.26, r.range(0.35, 0.7), 0.5), 1.0); } z += 0.8; }
	// radici e gocce sotto, nei punti del disegno
	for row in to(0.0, 3.0) { for i in to(0.0, drips.len() as f32 / 2.0) {
			let i = i * 2.0;
			let x: f32 = (drips[(i) as usize] - 0.5) * w + (if row == 0.0 { 0.0 } else { r.range(-0.9, 0.9) }); let len: f32 = drips[(i + 1.0) as usize] * (if row == 0.0 { 1.0 } else { r.range(0.5, 0.9) }); let z: f32 = lerp(z0 + 0.7, z1 - 0.8, row / 2.0);
			let a = p(x, top - 1.1, z); let b = p(x + r.range(-0.12, 0.12), top - 1.1 - len, z);
			k.paint(vary(&mut r, soil, 0.06)).limb(a + p(0.0, 0.2, 0.0), lerp3(a, b, 0.55), 0.75, 0.36, 7.0);
			k.paint(vary(&mut r, drip, 0.06)).limb(lerp3(a, b, 0.45), b, 0.38, 0.1, 6.0);
		} }
	// fili d'erba
	let blades = round(w * d * 0.45);
	for i in to(0.0, blades) {
		let x: f32 = r.range(-half + 0.3, half - 0.3); let z: f32 = r.range(z0 + 0.2, z1 - 0.2); let t: f32 = r.range(0.3, 0.75);
		k.paint(vary(&mut r, grass, 0.16)).cone(p(x, top - 0.05, z), p(x + r.range(-0.2, 0.2), top + t, z), 0.1, 0.01, 4.0);
	}
}

pub fn girder(k: &mut MeshKit, w: f32) {
	let bright = 0xFF3B6B; let dark = 0xB3123F;
	k.shiny(bright, 0.35).bx(p(0.0, 0.84, 0.0), p(w, 0.32, 4.4), 0.08, 2.0).bx(p(0.0, -0.84, 0.0), p(w, 0.32, 4.4), 0.08, 2.0);
	let n = round(w / 2.0);
	for s in [-1.0f32, 1.0] {
		k.shiny(dark, 0.3);
		for i in upto(0.0, n) { k.bx(p(lerp(-w / 2.0 + 0.2, w / 2.0 - 0.2, i / n), 0.0, s * 1.75), p(0.38, 1.45, 0.3), 0.05, 1.0); }
		for i in to(0.0, n) {
			let a: f32 = lerp(-w / 2.0 + 0.2, w / 2.0 - 0.2, i / n); let b: f32 = lerp(-w / 2.0 + 0.2, w / 2.0 - 0.2, (i + 1.0) / n);
			k.rod(p(a, if i % 2.0 == 0.0 { -0.65 } else { 0.65 }, s * 1.75), p(b, if i % 2.0 == 0.0 { 0.65 } else { -0.65 }, s * 1.75), 0.14, 6.0);
		}
	}
	k.shiny(0xFFD0DC, 0.6);
	for i in to(0.0, n * 2.0) { k.ball((i + 0.5) * w / (n * 2.0) - w / 2.0, 0.84, -2.2, 0.1, 2.0).ball((i + 0.5) * w / (n * 2.0) - w / 2.0, -0.84, -2.2, 0.1, 2.0); }
}

pub fn ladder(k: &mut MeshKit, piece: f32) {
	let mut r = Seeded::new(piece as i32);
	let up: f32 = if piece == 0.0 { 0.0 } else { 1.0 };
	for s in [-1.0f32, 1.0] {
		k.paint(vary(&mut r, 0xD79F70, 0.04));
		if piece == 0.0 { k.limb(p(s * 1.7, -1.0, 0.0), p(s * 1.68, 0.0, 0.0), 0.31, 0.3, 10.0); }
		else { k.cone(p(s * 1.7, -1.0, 0.0), p(s * 1.7, 1.0, 0.0), 0.31, 0.31, 10.0); }
		k.paint(0xA9764C).ball(s * 1.7, 0.72 - (if piece == 0.0 { 1.1 } else { 0.0 }), -0.27, 0.1, 2.0);
	}
	if piece > 0.0 { k.paint(0xE8B98C).rod(p(-1.75, 0.72, 0.0), p(1.75, 0.72, 0.0), 0.19, 8.0); }
}

pub fn neon_ladder(k: &mut MeshKit) {
	for s in [-1.0f32, 1.0] { k.shiny(0x19E3F2, 0.5).bx(p(s * 1.62, 0.0, 0.0), p(0.5, 4.7, 0.6), 0.1, 2.0); }
	for i in to(0.0, 3.0) { k.shiny(0x5CF3FF, 0.5).bx(p(0.0, 1.79 - i * 1.5625, 0.0), p(3.0, 0.34, 0.42), 0.08, 2.0).shiny(0xA873FF, 0.4).bx(p(0.0, 1.5 - i * 1.5625, 0.05), p(3.0, 0.26, 0.34), 0.06, 2.0); }
}

pub fn leaf(k: &mut MeshKit, a: V3, b: V3, width: f32, sag: f32) {
	let m = (a + b) * 0.5 + V3::UP * sag;
	k.limb(a, m, width * 0.35, width, 7.0).limb(m, b, width, 0.03, 7.0);
}

pub fn daisy(k: &mut MeshKit) {
	k.paint(0x6FA653).tube(&[p(0.0, -1.5, 0.0), p(0.06, -0.4, 0.0), p(0.0, 0.85, 0.0)], 0.07, 0.06, 6.0);
	k.paint(0x9CC45A);
	leaf(k, p(0.0, -1.2, 0.0), p(0.45, -0.85, -0.1), 0.1, 0.2); leaf(k, p(0.0, -1.2, 0.0), p(-0.42, -0.95, 0.1), 0.1, 0.2);
	leaf(k, p(0.0, -0.3, 0.0), p(0.4, 0.0, 0.1), 0.09, 0.18); leaf(k, p(0.0, -0.2, 0.0), p(-0.4, 0.1, -0.1), 0.09, 0.18);
	k.paint(0xFFFFFF);
	for i in to(0.0, 7.0) {
		let a: f32 = i * PI * 2.0 / 7.0;
		k.att(p(0.27 * cos(a), 1.02 + 0.27 * sin(a), -0.08), euler(0.0, 0.0, a / DEG)).ell(V3::ZERO, p(0.24, 0.13, 0.07), 3.0);
	}
	k.origin().paint(0xF7B53C).ell(p(0.0, 1.02, -0.12), p(0.16, 0.16, 0.12), 3.0);
}

pub fn tulips(k: &mut MeshKit) {
	let tops = [p(-1.15, 0.55, 0.2), p(0.25, 0.6, -0.2), p(1.2, 0.35, 0.1)];
	for t in tops {
		k.paint(0x3FA35B).tube(&[p(-0.25, -1.0, 0.0), lerp3(p(-0.25, -1.0, 0.0), t, 0.55) + p(-t.x * 0.15, 0.0, 0.0), t], 0.08, 0.07, 6.0);
		k.paint(0x58B96B).ell(t, p(0.17, 0.2, 0.17), 2.0);
		k.paint(0xFFD23A).ell(t + p(0.0, 0.25, 0.0), p(0.32, 0.27, 0.32), 4.0).paint(0xF2B21D);
		for i in to(0.0, 5.0) { let a: f32 = i * 1.257; k.ell(t + p(0.2 * cos(a), 0.36, 0.2 * sin(a)), p(0.15, 0.2, 0.15), 2.0); }
	}
	k.paint(0x4DB368);
	leaf(k, p(-0.25, -1.0, 0.0), p(-0.95, -0.1, -0.2), 0.13, 0.12); leaf(k, p(-0.25, -1.0, 0.0), p(0.45, -0.25, -0.25), 0.13, 0.1); leaf(k, p(-0.2, -1.0, 0.0), p(0.2, -0.4, 0.3), 0.12, 0.1);
}

pub fn vine(k: &mut MeshKit) {
	k.paint(0x7C9B62).tube(&[p(-0.3, 1.05, 0.0), p(-0.18, 0.6, -0.1), p(-0.32, 0.1, 0.0), p(-0.45, -0.45, 0.1), p(-0.3, -1.05, 0.0)], 0.1, 0.1, 6.0);
	k.tube(&[p(-0.3, 0.15, 0.0), p(0.2, 0.0, -0.2), p(0.5, -0.3, -0.25)], 0.07, 0.06, 6.0);
	k.paint(0x8DBB6B);
	leaf(k, p(-0.2, 0.7, 0.0), p(-0.85, 0.45, -0.2), 0.17, 0.12); leaf(k, p(-0.25, 0.35, 0.0), p(0.55, 0.35, -0.15), 0.19, 0.2);
	k.paint(0x6FA557); leaf(k, p(-0.4, -0.3, 0.0), p(-0.95, -0.75, -0.1), 0.15, 0.12); leaf(k, p(-0.3, 0.0, 0.0), p(-0.15, -0.6, -0.3), 0.14, 0.0);
	k.at(0.58, -0.45, -0.28, 0.0, 0.0, 35.0).paint(0xE0463F).lathe(&[v(0.0, 0.2), v(0.22, 0.12), v(0.36, -0.15), v(0.46, -0.42), v(0.3, -0.3), v(0.0, -0.1)], 7.0).paint(0xF2B53A).ball(0.0, -0.28, 0.0, 0.13, 3.0).origin();
}

pub fn big_flower(k: &mut MeshKit) {
	k.paint(0x6DB58A).tube(&[p(0.0, -1.0, 0.0), p(0.02, -0.3, 0.0), p(0.0, 0.2, 0.0)], 0.045, 0.05, 9.0);
	// foglie larghe ai lati, foglie azzurre in mezzo
	for i in to(0.0, 6.0) {
		let a: f32 = i * 60.0 + 10.0;
		let mut d = euler(0.0, a, 0.0) * V3::RIGHT;
		k.paint(if i % 2.0 == 0.0 { 0xA6DD63 } else { 0x93CF57 });
		let path = [p(0.0, -0.98, 0.0), p(0.0, -0.92, 0.0) + d * 0.4, p(0.0, -0.66, 0.0) + d * 0.72, p(0.0, -0.2, 0.0) + d * 0.9];
		k.limb(path[0], path[1], 0.05, 0.12, 8.0).limb(path[1], path[2], 0.12, 0.12, 8.0).limb(path[2], path[3], 0.12, 0.012, 8.0);
		d = euler(0.0, a + 30.0, 0.0) * V3::RIGHT;
		k.paint(0x7CC4B0).limb(p(0.0, -0.95, 0.0), p(0.0, -0.62, 0.0) + d * 0.3, 0.05, 0.075, 7.0).limb(p(0.0, -0.62, 0.0) + d * 0.3, p(0.0, -0.25, 0.0) + d * 0.45, 0.075, 0.01, 7.0);
	}
	k.paint(0xFF7A63).lathe(&[v(0.0, 0.12), v(0.09, 0.16), v(0.22, 0.38), v(0.3, 0.62), v(0.24, 0.6), v(0.12, 0.45), v(0.0, 0.42)], 14.0);
	for i in to(0.0, 6.0) {
		let d = euler(0.0, i * 60.0, 0.0) * V3::RIGHT;
		k.paint(if i % 2.0 == 0.0 { 0xFF6A55 } else { 0xFF8B70 }).limb(p(0.0, 0.3, 0.0) + d * 0.17, p(0.0, 0.66, 0.0) + d * 0.36, 0.12, 0.03, 8.0);
	}
	k.paint(0xFFD24A).ell(p(0.0, 0.72, 0.0), p(0.17, 0.2, 0.17), 4.0).ball(0.08, 0.85, -0.06, 0.09, 3.0).ball(-0.08, 0.83, -0.04, 0.09, 3.0);
}

pub fn big_tree(k: &mut MeshKit) {
	let mut r = Seeded::new(3);
	k.paint(0x8D6A52).tube(&[p(-0.8, -8.0, 0.0), p(-0.75, -6.0, 0.0), p(-0.5, -4.0, 0.0), p(-0.7, -2.4, 0.0)], 1.15, 0.85, 12.0);
	for i in to(0.0, 6.0) {
		let d = euler(0.0, i * 60.0 + 15.0, 0.0) * V3::RIGHT;
		k.limb(p(-0.8, -7.2, 0.0) + d * 0.5, p(-0.8, -8.0, 0.0) + d * 2.1, 0.55, 0.2, 8.0);
	}
	k.paint(0x7D5C47);
	k.tube(&[p(-0.6, -3.6, 0.0), p(-2.4, -2.2, -0.6), p(-4.4, -1.2, -0.8)], 0.6, 0.22, 9.0);
	k.tube(&[p(-0.5, -3.2, 0.0), p(1.6, -1.7, -0.7), p(3.8, 0.0, -0.9)], 0.65, 0.22, 9.0);
	k.tube(&[p(-0.6, -3.0, 0.0), p(-0.4, -1.0, -0.3), p(0.6, 1.0, -0.4)], 0.6, 0.3, 9.0);
	k.tube(&[p(-0.5, -3.0, 0.0), p(0.4, -1.6, 1.0), p(1.8, 0.0, 1.5)], 0.5, 0.2, 9.0);
	// chioma: palle di foglie su un guscio con la sagoma del disegno
	let px = [0.3, -1.6, 2.4, -3.4, 4.2, -5.0, 5.6, 0.4, -2.9, 3.4, -5.7, 5.4, -3.2, 0.4, 2.9, -0.6];
	let py = [6.0, 4.6, 4.8, 2.6, 2.9, -0.2, 0.2, 3.0, 0.4, 0.8, -2.4, -2.0, -2.6, 0.6, -1.1, 1.6];
	let pr = [2.1, 2.4, 2.3, 2.4, 2.3, 2.2, 2.1, 2.8, 2.5, 2.6, 1.8, 2.0, 1.7, 2.4, 1.9, 2.6];
	let greens = [0x8EDC4B, 0x7ACB42, 0x9FE65C, 0x6CBF45, 0xA9EC6E];
	for i in to(0.0, 16.0) {
		let z: f32 = (i % 3.0 - 1.0) * 1.1;
		k.paint(vary(&mut r, greens[(i % 5.0) as usize], 0.04)).ell(p(px[(i) as usize], py[(i) as usize], z), p(pr[(i) as usize], pr[(i) as usize] * 0.92, pr[(i) as usize] * 1.05), 5.0);
		for j in to(0.0, 9.0) {
			let d = p(r.range(-1.0, 1.0), r.range(-0.4, 1.0), r.range(-1.2, 0.3)).norm();
			let g = greens[r.below(5.0) as usize];
			k.paint(vary(&mut r, g, 0.06)).ell(p(px[(i) as usize], py[(i) as usize], z) + d * pr[(i) as usize] * 0.86, V3::ONE * r.range(0.5, 0.95), 2.0);
		}
	}
}

const VALLEY: f32 = -48.0;
/// Il cielo, dalla foschia dell'orizzonte all'azzurro, con il sole.
pub fn sky(k: &mut MeshKit) {
	let y = [-900.0, 40.0, 130.0, 260.0, 420.0, 1200.0];
	let c = [0xCCE6FC, 0xCCE6FC, 0xB4DDFB, 0x8CCBF8, 0x68B6F2, 0x4FA3EA];
	for i in 0..5 { k.band(-1800.0, y[i], 1800.0, y[i + 1], 850.0, ink(c[i], 0.0), ink(c[i + 1], 0.0)); }
	k.paint(0xFFF6CF).ell(p(-230.0, 330.0, 830.0), p(46.0, 46.0, 4.0), 6.0);
}
pub fn hills(k: &mut MeshKit) {
	let mut r = Seeded::new(7);
	k.paint(0x9EDB74).bx(p(15.0, VALLEY - 5.0, 420.0), p(2600.0, 10.0, 860.0), 1.0, 1.0);
	let greens = [0x8FD166, 0xA8E07A, 0x7CC75F, 0x9FE0A2, 0x86D4A0];
	for i in 0..54 {
		let z = 55.0 + i as f32 * 5.4;
		let x = r.range(-1.0, 1.0) * (190.0 + z * 1.05) + 15.0;
		let w = r.range(34.0, 78.0);
		let h = r.range(14.0, 34.0) + z * 0.05;
		k.paint(vary(&mut r, greens[i % 5], 0.05)).ell(p(x, VALLEY, z), p(w, h, w * 0.7), 5.0);
		for _ in 0..5 {
			let a = r.range(-0.65, 0.65);
			let b = r.range(-0.75, -0.1);
			let s = r.range(2.2, 4.4);
			let up = max(0.0, 1.0 - a * a - b * b).sqrt();
			tree(k, p(x + a * w, VALLEY + up * h - 0.6, z + b * w * 0.7), s, &mut r);
		}
	}
	// un fiume che serpeggia nella valle
	k.shiny(0x7FCBF2, 0.5);
	for i in to(0.0, 40.0) { k.ell(p(-60.0 + 50.0 * sin(i * 0.33) + i * 4.0, VALLEY + 0.2, 30.0 + i * 7.0), p(16.0, 0.5, 7.0), 3.0); }
}
pub fn clouds(k: &mut MeshKit) {
	let mut r = Seeded::new(21);
	k.paint(0xFFFFFF);
	for _ in 0..34 {
		let z = r.range(45.0, 260.0);
		let s = r.range(4.0, 9.0) * (1.0 + z / 300.0);
		let x = r.range(-1.0, 1.0) * (170.0 + z * 0.8) + 15.0;
		let c = p(x, r.range(8.0, 190.0), z);
		let n = 4.0 + r.below(3.0);
		for b in to(0.0, n) {
			let q = (b + 0.5) / n * 2.0 - 1.0;
			let size = s * (1.0 - 0.55 * q * q) * r.range(0.8, 1.1);
			k.ell(c + p(q * s * 2.1, size * 0.35, r.range(-1.0, 1.0) * s * 0.4), p(size, size * 0.72, size * 0.8), 3.0);
		}
	}
}
