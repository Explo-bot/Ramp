//! Oggetti del gioco: forme e colori ripresi dai disegni originali.
#![allow(clippy::all)]
use crate::math::*;
use crate::meshkit::*;

const OMG: [&str; 5] = [".###.#...#..###.", "#..#.##.##.#....", "#..#.#.#.#.#.##.", "#..#.#...#.#..#.", "###..#...#..###."];
const EXIT: [&str; 5] = ["###.#.#.#.###", "#...#.#.#..#.", "##...#..#..#.", "#...#.#.#..#.", "###.#.#.#..#."];
const ACME: [&str; 5] = [".#..###.#...#.###", "#.#.#...##.##.#..", "###.#...#.#.#.##.", "#.#.#...#...#.#..", "#.#.###.#...#.###"];


pub fn star(k: &mut MeshKit, r: f32, thick: f32) {
	let mut q10 = [V3::ZERO; 10];
	for i in to(0.0, 10.0) {
		let a: f32 = PI / 2.0 + i * PI / 5.0; let q: f32 = if i % 2.0 == 0.0 { r } else { r * 0.45 };
		q10[(i) as usize] = p(q * cos(a), q * sin(a), 0.0);
	}
	for i in to(0.0, 10.0) {
		k.triangle(q10[(i) as usize], q10[(i as usize + 1) % 10], p(0.0, 0.0, -thick));
		k.triangle(q10[(i) as usize], q10[(i as usize + 1) % 10], p(0.0, 0.0, thick));
	}
}

pub fn balloon(k: &mut MeshKit, center: f32, height: f32, end: f32) {
	k.at(0.0, center, 0.0, 0.0, 0.0, 0.0);
	let r: f32 = height * 0.42;
	k.shiny(0xFFC04D, 0.8).lathe(&[v(0.0, -height * 0.52), v(r * 0.28, -height * 0.46), v(r * 0.7, -height * 0.28), v(r * 0.97, 0.0), v(r * 0.98, height * 0.16), v(r * 0.8, height * 0.35), v(r * 0.45, height * 0.46), v(0.0, height * 0.49)], 24.0);
	k.paint(0xE09A2E).cone(p(0.0, -height * 0.6, 0.0), p(0.0, -height * 0.5, 0.0), r * 0.17, r * 0.05, 10.0);
	k.paint(0xE09A2E); // il cancelletto disegnato sul pallone
	for i in to(0.0, 2.0) {
		let q: f32 = (i - 0.5) * 0.42 * r;
		k.rod(p(-0.12 * r + q, 0.45 * r, -r * 0.9), p(-0.12 * r + q, -0.25 * r, -r * 0.97), 0.035 * r, 6.0);
		k.rod(p(-0.5 * r, 0.1 * r + q, -r * 0.86), p(0.3 * r, 0.1 * r + q, -r * 0.95), 0.035 * r, 6.0);
	}
	let top: f32 = center - height * 0.6;
	k.origin().paint(0x8A8F9C).tube(&[p(0.0, top, 0.0), p(0.12, lerp(top, end, 0.35), 0.0), p(-0.08, lerp(top, end, 0.7), 0.0), p(0.0, end, 0.0)], 0.035, 0.035, 5.0);
}

pub fn mug(k: &mut MeshKit) {
	k.shiny(0xE9EEF4, 0.9).lathe(&[v(0.0, -2.0), v(1.12, -2.0), v(1.2, -1.85), v(1.12, -1.5)], 20.0);
	k.shiny(0xF5B400, 0.8).lathe(&[v(1.02, -1.5), v(1.05, 1.05)], 20.0);
	k.shiny(0xFFD94A, 0.8);
	for i in to(0.0, 10.0) { let a: f32 = i * PI / 5.0; k.rod(p(1.03 * cos(a), -1.4, 1.03 * sin(a)), p(1.07 * cos(a), 0.95, 1.07 * sin(a)), 0.11, 6.0); }
	k.shiny(0xF2F6FA, 0.9).lathe(&[v(1.05, 1.0), v(1.24, 1.05), v(1.26, 1.3), v(1.1, 1.35)], 20.0);
	k.paint(0xFFFDF3).ell(p(0.0, 1.35, 0.0), p(1.18, 0.5, 1.18), 5.0);
	for i in to(0.0, 7.0) { let a: f32 = i * 0.9; k.ball(0.75 * cos(a), 1.55 + 0.1 * (i % 3.0), 0.75 * sin(a), 0.45, 3.0); }
	k.ball(-1.15, 1.0, -0.3, 0.26, 3.0);
	k.shiny(0xE3EAF2, 0.9).tube(&[p(1.05, 0.9, 0.0), p(1.6, 0.95, 0.0), p(1.95, 0.5, 0.0), p(1.95, -0.3, 0.0), p(1.65, -0.95, 0.0), p(1.05, -1.1, 0.0)], 0.2, 0.2, 8.0);
}

/// Il boccale in mano mentre si beve: vetro, birra (che parte dall'orlo) e schiuma separati.
pub fn mug_empty(k: &mut MeshKit) {
	k.shiny(0xE9EEF4, 0.9).lathe(&[v(0.0, -2.0), v(1.12, -2.0), v(1.2, -1.85), v(1.12, -1.5)], 20.0);
	k.shiny(0xCFE3EE, 0.9).lathe(&[v(1.0, -1.5), v(1.0, 1.05)], 20.0);
	k.shiny(0xEAF6FC, 0.9);
	for i in to(0.0, 10.0) { let a: f32 = i * PI / 5.0; k.rod(p(1.03 * cos(a), -1.4, 1.03 * sin(a)), p(1.07 * cos(a), 0.95, 1.07 * sin(a)), 0.09, 6.0); }
	k.shiny(0xF2F6FA, 0.9).lathe(&[v(1.05, 1.0), v(1.24, 1.05), v(1.26, 1.3), v(1.0, 1.3), v(0.9, 0.9), v(0.0, 0.9)], 20.0);
	k.shiny(0xE3EAF2, 0.9).tube(&[p(1.05, 0.9, 0.0), p(1.6, 0.95, 0.0), p(1.95, 0.5, 0.0), p(1.95, -0.3, 0.0), p(1.65, -0.95, 0.0), p(1.05, -1.1, 0.0)], 0.2, 0.2, 8.0);
}
pub fn mug_beer(k: &mut MeshKit) { k.shiny(0xF5B400, 0.8).lathe(&[v(0.0, -2.55), v(1.05, -2.55), v(1.06, 0.0), v(0.0, 0.0)], 20.0); }
pub fn mug_froth(k: &mut MeshKit) {
	k.paint(0xFFFDF3).ell(p(0.0, 1.35, 0.0), p(1.1, 0.4, 1.1), 5.0);
	for i in to(0.0, 7.0) { let a: f32 = i * 0.9; k.ball(0.7 * cos(a), 1.5 + 0.1 * (i % 3.0), 0.7 * sin(a), 0.4, 3.0); }
}

pub fn can_plain(k: &mut MeshKit) {
	k.shiny(0xC9CED8, 0.8).lathe(&[v(0.0, -2.0), v(0.9, -2.0), v(1.08, -1.72)], 18.0).lathe(&[v(1.08, 1.72), v(0.9, 2.0), v(0.0, 1.95)], 18.0);
	k.shiny(0xF01818, 0.6).lathe(&[v(1.08, -1.72), v(1.08, 1.72)], 18.0);
	// linguetta, bordi, goccioline
	k.shiny(0xE9EDF4, 0.9).lathe(&[v(0.84, 1.94), v(0.93, 2.04), v(0.86, 2.08), v(0.8, 1.98)], 18.0).tube(&[p(0.0, 2.02, 0.0), p(0.3, 2.06, -0.14), p(0.55, 2.04, 0.0), p(0.3, 2.06, 0.14), p(0.0, 2.02, 0.0)], 0.05, 0.05, 5.0).paint(0x8A0E0E); for y in [-1.62, 1.6] { k.lathe(&[v(1.07, y - 0.04), v(1.1, y), v(1.07, y + 0.04)], 18.0); }
	k.shiny(0xE6F7FF, 0.9); for (a, y) in [(-1.9f32, 0.9f32), (-2.2, 0.1), (-1.0, -0.7), (-0.8, 0.5), (-2.4, -1.0)] { k.ell(p(1.09 * cos(a), y, 1.09 * sin(a)), p(0.06, 0.1, 0.06), 2.0); }
	k.shiny(0xFFFFFF, 0.5).tube(&[p(0.42, -1.65, -1.02), p(0.25, -0.6, -1.06), p(0.5, 0.6, -0.98), p(0.35, 1.65, -1.03)], 0.17, 0.17, 6.0);
}

pub fn diamond(k: &mut MeshKit, color: i32) {
	// taglio a brillante: ogni faccia ha una sfumatura sua
	let c = ink(color, 0.95);
	let shade = |q: f32| move |i: f32| {
		let f = q * if i % 2.0 == 0.0 { 1.08 } else { 0.9 };
		let h = |x: f32| (x * f + (f - 0.9) * 0.5).clamp(0.0, 1.0);
		rgba(h(c.r), h(c.g), h(c.b), c.a)
	};
	k.lathe_in(&[v(0.0, -1.75), v(1.05, -0.45)], 8.0, Some(&shade(0.92)), true);
	k.lathe_in(&[v(1.05, -0.45), v(1.9, 0.55)], 8.0, Some(&shade(1.02)), true);
	k.lathe_in(&[v(1.9, 0.55), v(1.9, 0.7)], 8.0, Some(&shade(1.25)), true);
	k.lathe_in(&[v(1.9, 0.7), v(1.12, 1.45)], 8.0, Some(&shade(1.18)), true);
	k.paint(c.lerp(rgba(1.0, 1.0, 1.0, c.a), 0.45)).lathe_in(&[v(1.12, 1.45), v(0.0, 1.45)], 8.0, None, true);
}

pub fn sparkle(k: &mut MeshKit) {
	k.paint(0xFFFFFF);
	for i in to(0.0, 4.0) {
		let q = euler(0.0, 0.0, i * 90.0); let h = euler(0.0, 0.0, i * 90.0 + 45.0);
		k.triangle(q * p(0.0, 1.0, 0.0), h * p(0.0, 0.2, 0.0), p(0.0, 0.0, -0.12)).triangle(q * p(0.0, 1.0, 0.0), euler(0.0, 0.0, i * 90.0 - 45.0) * p(0.0, 0.2, 0.0), p(0.0, 0.0, -0.12));
	}
}

pub fn arcade(k: &mut MeshKit) {
	let side = 0x4A4F5E; let wood = 0xFFB27A;
	for s in [-1.0f32, 1.0] {
		let x: f32 = s * 2.55;
		k.shiny(side, 0.4).bx(p(x, -3.2, 2.6), p(0.32, 5.2, 4.6), 0.1, 2.0).bx(p(x, 1.9, 3.2), p(0.32, 6.0, 3.4), 0.1, 2.0).bx(p(x, 4.9, 2.5), p(0.32, 1.7, 4.8), 0.1, 2.0);
		k.bx(p(x, -0.55, 1.5), p(0.32, 0.8, 3.4), 0.1, 2.0);
	}
	k.paint(wood).bx(p(0.0, -3.1, 2.7), p(4.9, 4.8, 4.2), 0.08, 2.0);
	k.paint(0x363A47).bx(p(0.0, -5.6, 2.7), p(5.3, 0.45, 4.4), 0.1, 2.0).bx(p(0.0, 1.9, 4.2), p(4.9, 5.6, 1.6), 0.05, 2.0).bx(p(0.0, 5.65, 2.6), p(5.3, 0.3, 4.8), 0.1, 2.0);
	k.paint(0x23262F).bx(p(0.0, 4.9, 2.4), p(4.9, 1.4, 4.4), 0.08, 2.0);
	k.at(0.0, -0.45, 1.55, -14.0, 0.0, 0.0).paint(0xFFC695).bx(V3::ZERO, p(4.85, 0.3, 3.0), 0.08, 2.0);  // piano comandi
	k.paint(0x2B2E38).cone(p(-1.35, 0.1, -0.2), p(-1.35, 0.3, -0.2), 0.4, 0.3, 14.0).shiny(0xC9CED8, 0.8).rod(p(-1.35, 0.2, -0.2), p(-1.35, 1.0, -0.3), 0.09, 8.0).shiny(0xFF2B2B, 0.9).ball(-1.35, 1.15, -0.32, 0.33, 4.0);
	let c = [0xFFFFFF, 0x3A8DFF, 0xFF3B3B, 0xFFD23F];
	for i in to(0.0, 4.0) { k.shiny(c[(i) as usize], 0.8).cone(p(0.1 + i * 0.55, 0.12, -0.1 - (i % 2.0) * 0.35), p(0.1 + i * 0.55, 0.32, -0.1 - (i % 2.0) * 0.35), 0.22, 0.18, 12.0); }
	k.origin().shiny(0xFFD23A, 0.4).bx(p(0.0, -2.9, 0.6), p(2.2, 1.6, 0.25), 0.1, 2.0).paint(0xE5483F).bx(p(-0.5, -2.65, 0.46), p(0.62, 0.7, 0.1), 0.04, 2.0)
		.paint(0x3A3D48).bx(p(-0.5, -3.3, 0.46), p(0.62, 0.24, 0.1), 0.04, 2.0).ell(p(0.62, -2.9, 0.46), p(0.2, 0.2, 0.08), 3.0);
}

pub fn vending(k: &mut MeshKit) {
	let red = 0xE8121B; let silver = 0xC6CCD6;
	k.shiny(red, 0.6).bx(p(0.0, 0.0, 2.8), p(10.8, 11.2, 5.4), 0.35, 3.0);
	k.shiny(silver, 0.8).bx(p(0.0, 5.85, 2.8), p(11.0, 0.55, 5.6), 0.2, 2.0).bx(p(0.0, -5.85, 2.8), p(11.0, 0.55, 5.6), 0.2, 2.0);
	k.shiny(red, 0.6).bx(p(0.0, 6.5, 2.8), p(10.3, 0.95, 5.0), 0.42, 3.0).bx(p(0.0, -6.45, 2.8), p(10.3, 1.0, 5.0), 0.3, 3.0);
	let c = [0x2438FF, 0x22E03A, 0xFFFFFF];
	for i in to(0.0, 3.0) { k.shiny(c[(i) as usize], 0.7).bx(p(3.3, 3.7 - i * 1.32, -0.1), p(2.05, 0.95, 0.35), 0.12, 2.0); }
	k.shiny(0x2A2C36, 0.5).bx(p(3.7, -3.55, -0.02), p(2.8, 2.3, 0.3), 0.12, 2.0).paint(0x11121A).bx(p(3.7, -3.6, -0.12), p(2.3, 1.7, 0.2), 0.06, 2.0);
	k.shiny(silver, 0.8).bx(p(4.85, 3.4, -0.05), p(0.4, 1.3, 0.3), 0.1, 2.0).bx(p(3.1, -1.85, -0.05), p(1.7, 0.2, 0.3), 0.08, 2.0).paint(0x15161C).bx(p(3.1, -1.05, -0.05), p(1.6, 0.75, 0.3), 0.08, 2.0);
	k.paint(0xFF4B2B).pixels(&["###.###", "#.#.#.#", "#.#.#.#", "###.###"], 2.62, -0.84, 0.11, -0.26, -0.2);
	k.shiny(0xE9C65A, 0.7).ell(p(4.45, -1.05, -0.1), p(0.2, 0.2, 0.12), 3.0).ell(p(4.45, -1.8, -0.1), p(0.2, 0.2, 0.12), 3.0);
}

pub fn temple(k: &mut MeshKit) {
	k.paint(0xF3F1FA).bx(p(0.0, -1.93, 0.55), p(5.9, 0.14, 1.5), 0.04, 2.0);
	k.shiny(0xFFD91F, 0.4).bx(p(0.0, 0.5, 0.55), p(6.0, 0.3, 1.5), 0.06, 2.0).shiny(0xE8B400, 0.4).bx(p(0.0, 0.32, 0.55), p(5.7, 0.1, 1.35), 0.03, 2.0);
	for s in [-1.0f32, 1.0] { for row in to(0.0, 2.0) {
			let x: f32 = s * 1.5; let z: f32 = 0.12 + row * 0.85;
			k.at(x, 0.0, z, 0.0, 0.0, 0.0).paint(0xFFFFFF);
			k.lathe(&[v(0.27, -1.86), v(0.33, -1.8), v(0.33, -1.72), v(0.24, -1.66)], 18.0);
			k.lathe_in(&[v(0.24, -1.68), v(0.225, -0.8), v(0.2, -0.2)], 18.0, Some(&|i| ink(if i % 2.0 == 0.0 { 0xFFFFFF } else { 0xDCDDEA }, 0.0)), true);
			k.paint(0xF4F2FA).lathe(&[v(0.2, -0.2), v(0.3, -0.08), v(0.48, 0.12), v(0.52, 0.27), v(0.0, 0.27)], 18.0);
			k.origin();
		} }
	portal(k);
	// due guardie in armatura
	for s in [-1.0f32, 1.0] {
		k.att(p(s * 2.42, -1.86, 0.05), euler(0.0, s * 14.0, 0.0));
		k.shiny(0x36D6E8, 0.7);
		for q in [-1.0f32, 1.0] {
			k.limb(p(q * 0.13, 0.72, 0.0), p(q * 0.17, 0.12, 0.0), 0.12, 0.09, 10.0).bx(p(q * 0.17, 0.05, -0.06), p(0.17, 0.1, 0.32), 0.05, 2.0);
			k.limb(p(q * 0.32, 1.24, 0.0), p(q * 0.4, 0.78, -0.04), 0.09, 0.07, 9.0);
			k.shiny(0x8CB7FF, 0.7).ell(p(q * 0.31, 1.3, 0.0), p(0.15, 0.12, 0.14), 3.0).ell(p(q * 0.15, 0.42, -0.07), p(0.09, 0.1, 0.07), 2.0).shiny(0x36D6E8, 0.7);
		}
		k.lathe(&[v(0.0, 0.66), v(0.2, 0.7), v(0.2, 0.9), v(0.31, 1.25), v(0.2, 1.4), v(0.0, 1.42)], 14.0);
		k.lathe(&[v(0.12, 1.42), v(0.17, 1.5), v(0.17, 1.68), v(0.1, 1.8), v(0.0, 1.84)], 14.0);
		k.paint(0x14323F).bx(p(0.0, 1.62, -0.14), p(0.24, 0.05, 0.08), 0.02, 2.0).shiny(0x8CB7FF, 0.6).bx(p(0.0, 1.1, -0.25), p(0.3, 0.06, 0.06), 0.02, 2.0);
		k.shiny(0xE7EDF6, 0.9).cone(p(s * 0.46, 0.82, -0.1), p(s * 0.5, 0.1, -0.16), 0.06, 0.01, 5.0).paint(0xE8B400).bx(p(s * 0.455, 0.84, -0.1), p(0.24, 0.05, 0.08), 0.02, 2.0);
		k.origin();
	}
	// insegna
	k.paint(0x3B3F4C).bx(p(0.0, 1.55, 0.35), p(1.35, 0.68, 0.24), 0.08, 2.0).rod(p(-0.45, 0.6, 0.4), p(-0.45, 1.3, 0.4), 0.05, 6.0).rod(p(0.45, 0.6, 0.4), p(0.45, 1.3, 0.4), 0.05, 6.0);
}

/// Il portone d'uscita: due ante ad arco con la scritta OMG e una maniglia ovale ciascuna.
fn portal(k: &mut MeshKit) {
	const EDGE: [V2; 10] = [v2(0.93, -0.76), v2(0.76, -0.59), v2(0.79, -0.4), v2(0.88, -0.18), v2(0.97, 0.08), v2(0.96, 0.3), v2(0.87, 0.52), v2(0.68, 0.7), v2(0.42, 0.83), v2(0.0, 0.88)];
	k.paint(0xB3A9CC).bx(p(0.0, -0.79, 0.78), p(2.75, 2.14, 0.3), 0.03, 2.0);
	k.at(0.0, -1.1, 0.6, 0.0, 0.0, 0.0);
	for s in [-1.0f32, 1.0] {
		k.shiny(0xC8479A, 0.4);
		let mid = p(s * 0.45, 0.0, -0.08);
		let mut last = p(0.0, -0.76, -0.08);
		for e in EDGE.iter().copied().chain([v2(0.0, -0.76)]) { let q = p(s * e.x, e.y, -0.08); k.triangle(mid, last, q); last = q; }
		// cornice di pietra
		k.paint(0xF7F5FC);
		for i in 0..EDGE.len() - 1 { k.limb(p(s * EDGE[i].x * 1.06, EDGE[i].y * 1.04, -0.05), p(s * EDGE[i + 1].x * 1.06, EDGE[i + 1].y * 1.04, -0.05), 0.085, 0.085, 8.0); }
		// assi di legno e cerniere
		k.paint(0x9A2F74).bx(p(s * 0.36, 0.02, -0.08), p(0.022, 1.52, 0.02), 0.004, 1.0).bx(p(s * 0.68, 0.0, -0.08), p(0.022, 1.3, 0.02), 0.004, 1.0);
		k.shiny(0xE8B400, 0.7).bx(p(s * 0.7, 0.5, -0.1), p(0.34, 0.07, 0.05), 0.02, 2.0).bx(p(s * 0.6, -0.6, -0.1), p(0.34, 0.07, 0.05), 0.02, 2.0);
		// maniglia: piastra d'ottone con la serratura e pomello ovale bianco
		k.bx(p(s * 0.2, -0.36, -0.1), p(0.2, 0.56, 0.05), 0.05, 3.0).paint(0x3A1428).ell(p(s * 0.2, -0.54, -0.125), p(0.026, 0.045, 0.02), 3.0);
		k.shiny(0xFFFFFF, 0.9).ell(p(s * 0.2, -0.27, -0.18), p(0.095, 0.14, 0.09), 4.0);
	}
	k.paint(0x5E1A45).bx(p(0.0, 0.05, -0.085), p(0.035, 1.62, 0.03), 0.004, 1.0); // la fessura fra le ante
	k.paint(0xFFE3F4).pixels(&OMG, -0.56, 0.4, 0.07, -0.13, -0.07);
	k.origin();
}

pub fn exit_letters(k: &mut MeshKit, color: i32) {
	k.paint(color).pixels(&EXIT, -0.52, 1.75, 0.08, 0.14, 0.26);
}

pub fn oil_drum(k: &mut MeshKit) {
	k.shiny(0x0A56F0, 0.5).lathe(&[v(0.0, -3.0), v(1.82, -3.0), v(1.82, 0.92), v(1.66, 0.92), v(1.66, 0.5), v(0.0, 0.5)], 26.0);
	k.shiny(0x14E8DC, 0.6);
	for y in [-2.92, -1.75, 0.0, 0.92] { k.lathe(&[v(1.8, y - 0.13), v(1.95, y - 0.08), v(1.95, y + 0.08), v(1.8, y + 0.13)], 26.0); }
	k.paint(0x7CFFF4).pixels(&OMG, -1.12, -0.5, 0.14, -2.0, -1.45);
	k.paint(0xFFFFFF).bx(p(0.0, -2.3, -1.78), p(1.5, 0.12, 0.12), 0.03, 2.0);
	k.paint(0x3B1710).lathe(&[v(1.66, 0.6), v(0.0, 0.75)], 20.0);
}

pub fn flame(k: &mut MeshKit, color: i32, w: f32, h: f32) {
	k.paint(color).lathe(&[v(0.0, 0.0), v(w, h * 0.14), v(w * 1.05, h * 0.3), v(w * 0.62, h * 0.6), v(w * 0.2, h * 0.86), v(0.0, h)], 9.0);
}

pub fn radio(k: &mut MeshKit) {
	k.shiny(0xB9BDC7, 0.6).bx(p(0.0, -1.82, 0.0), p(2.95, 2.45, 1.8), 0.3, 3.0);
	for s in [-1.0f32, 1.0] {
		k.paint(0x3A3D48).cone(p(s * 0.62, -1.5, -0.88), p(s * 0.62, -1.5, -1.0), 0.46, 0.46, 18.0).shiny(0xFFB06B, 0.6).cone(p(s * 0.62, -1.5, -0.95), p(s * 0.62, -1.5, -1.18), 0.38, 0.34, 18.0);
		k.paint(0x1B1C22).bx(p(s * 0.62 + 0.12, -1.5, -1.2), p(0.3, 0.1, 0.08), 0.03, 2.0);
		k.paint(0x5A5E6B).bx(p(s * 0.95, -3.0, 0.0), p(0.5, 0.2, 1.4), 0.08, 2.0);
	}
	k.paint(0x3A3D48).bx(p(0.0, -2.4, -0.88), p(2.4, 0.52, 0.14), 0.06, 2.0);
	// sintonia illuminata, manopole, maniglia, viti
	k.shiny(0xFFE9A8, 0.4).bx(p(-0.15, -2.4, -0.97), p(1.5, 0.28, 0.05), 0.03, 1.0).paint(0x3A3D48); for i in to(0.0, 8.0) { k.bx(p(-0.8 + i * 0.18, -2.35, -1.01), p(0.025, if i % 2.0 == 0.0 { 0.16 } else { 0.1 }, 0.02), 0.005, 1.0); } k.shiny(0xE23B3B, 0.6).bx(p(0.1, -2.4, -1.02), p(0.04, 0.26, 0.03), 0.01, 1.0);
	k.shiny(0xE9EDF4, 0.8).cone(p(0.88, -2.4, -0.9), p(0.88, -2.4, -1.14), 0.2, 0.17, 12.0).paint(0x3A3D48).bx(p(0.88, -2.33, -1.15), p(0.05, 0.14, 0.03), 0.01, 1.0);
	k.shiny(0x7E8491, 0.7).tube(&[p(-1.2, -0.7, 0.0), p(-1.15, -0.2, 0.0), p(0.0, -0.02, 0.0), p(1.15, -0.2, 0.0), p(1.2, -0.7, 0.0)], 0.1, 0.1, 7.0); for x in [-1.0f32, 1.0] { for y in [-2.8f32, -0.85] { k.ball(x * 1.25, y, -0.88, 0.07, 2.0); } }
	k.shiny(0x55565F, 0.8).cone(p(0.0, -0.65, 0.0), p(0.0, -0.4, 0.0), 0.22, 0.14, 12.0).rod(p(0.0, -0.5, 0.0), p(0.0, 2.0, 0.0), 0.06, 8.0).shiny(0xFF3B3B, 0.8).ball(0.0, 2.05, 0.0, 0.17, 3.0);
}

pub fn pig_cage(k: &mut MeshKit) {
	let gores = |i: f32| ink(if (i / 2.0).floor() % 2.0 == 0.0 { 0xF01616 } else { 0x1F2BF0 }, 0.4);
	k.lathe_in(&[v(3.4, 3.7), v(3.1, 4.6), v(2.4, 5.4), v(1.4, 5.9), v(0.0, 6.05)], 24.0, Some(&gores), false);
	k.lathe_in(&[v(0.0, -6.05), v(1.4, -5.9), v(2.4, -5.4), v(3.1, -4.6), v(3.4, -3.7)], 24.0, Some(&gores), false);
	k.paint(0xF01616).lathe(&[v(3.35, 3.7), v(0.0, 4.6)], 24.0).paint(0x8E1A1A).lathe(&[v(0.0, -3.9), v(3.35, -3.6)], 24.0);
	for e in to(0.0, 2.0) {
		let y: f32 = if e == 0.0 { 3.55 } else { -3.55 }; let dir: f32 = if e == 0.0 { -1.0 } else { 1.0 };
		k.shiny(0xFFDC1F, 0.5).lathe(&[v(3.3, y - 0.22), v(3.6, y - 0.2), v(3.6, y + 0.2), v(3.3, y + 0.22)], 24.0);
		for i in to(0.0, 12.0) { let a: f32 = i * 30.0; k.att(euler(0.0, a, 0.0) * p(3.45, y + dir * 0.38, 0.0), euler(0.0, a, 0.0)).bx(V3::ZERO, p(0.26, 0.5, 0.72), 0.08, 2.0); }
		k.origin();
	}
	k.shiny(0xD81010, 0.4);
	for a in [180.0, 55.0, 125.0] { let d = euler(0.0, -a, 0.0) * p(3.2, 0.0, 0.0); k.rod(d + p(0.0, -3.5, 0.0), d + p(0.0, 3.6, 0.0), 0.14, 8.0); }
}

pub fn pig(k: &mut MeshKit) {
	let pink = 0xFFA3A8; let deep = 0xF27F88;
	k.paint(pink).lathe(&[v(2.75, -3.8), v(2.7, -3.0), v(2.35, -1.9), v(1.7, -0.9), v(0.9, -0.3), v(0.0, -0.1)], 24.0);
	k.ell(p(0.0, 1.3, 0.0), p(2.1, 2.05, 2.0), 6.0);
	k.paint(deep).cone(p(1.75, 1.05, 0.0), p(2.75, 1.0, 0.0), 1.02, 0.84, 18.0).paint(0xB34A58).ell(p(2.76, 1.05, -0.3), p(0.08, 0.24, 0.15), 3.0).ell(p(2.76, 1.05, 0.3), p(0.08, 0.24, 0.15), 3.0);
	for s in [-1.0f32, 1.0] {
		k.paint(deep).att(p(-0.15, 2.7, s * 1.45), euler(s * 28.0, 0.0, 14.0)).lathe(&[v(0.62, -0.4), v(0.5, 0.3), v(0.0, 1.1)], 10.0).origin();
		k.shiny(0xFFFFFF, 0.7).ell(p(1.55, 1.95, s * 0.72), p(0.32, 0.42, 0.36), 4.0).shiny(0x101A8C, 0.9).ell(p(1.8, 1.95, s * 0.72), p(0.14, 0.22, 0.2), 3.0);
		k.paint(pink).limb(p(1.4, -1.0, s * 1.25), p(3.6, -0.45, s * 0.25), 0.55, 0.4, 10.0);
	}
}

pub fn bow(k: &mut MeshKit) {
	k.shiny(0x7A2E1E, 0.3).tube(&[p(-0.75, 3.0, 0.0), p(-0.1, 2.1, 0.0), p(0.3, 1.05, 0.0), p(0.08, 0.0, 0.0), p(0.3, -1.05, 0.0), p(-0.1, -2.1, 0.0), p(-0.75, -3.0, 0.0)], 0.2, 0.2, 8.0);
	k.paint(0xF4EBDD).rod(p(-0.75, 3.0, 0.0), p(-0.75, -3.0, 0.0), 0.04, 5.0);
}

pub fn arrow(k: &mut MeshKit) {
	k.paint(0xE9E0E0).rod(p(-2.3, 0.0, 0.0), p(1.6, 0.0, 0.0), 0.15, 8.0).shiny(0x1724B8, 0.6).cone(p(1.45, 0.0, 0.0), p(2.5, 0.0, 0.0), 0.68, 0.02, 10.0);
	for i in to(0.0, 3.0) { k.att(p(-1.75, 0.0, 0.0), euler(i * 120.0, 0.0, 0.0)).paint(0xFFFFFF).bx(p(0.0, 0.36, 0.0), p(1.0, 0.62, 0.07), 0.03, 2.0).paint(0xE84A5A).bx(p(-0.25, 0.36, 0.0), p(0.2, 0.66, 0.1), 0.03, 2.0); }
	k.origin();
}

pub fn spider_body(k: &mut MeshKit) {
	k.shiny(0x23222E, 0.6).ell(p(0.0, 0.35, 0.35), p(0.85, 0.78, 0.9), 5.0).ell(p(0.0, 0.0, -0.45), p(0.62, 0.55, 0.55), 4.0);
	k.shiny(0xE8324A, 0.4).ell(p(0.0, 0.95, 0.1), p(0.3, 0.2, 0.3), 3.0).ell(p(0.0, 1.0, 0.55), p(0.2, 0.14, 0.22), 2.0);
	// peli, occhietti in più, chele
	let mut r = Seeded::new(7); k.paint(0x3E3C4C); for _ in 0..26 { let d = p(r.range(-1.0, 1.0), r.range(-0.2, 1.0), r.range(-0.5, 1.0)).norm(); k.cone(p(0.0, 0.35, 0.35) + d.mul_each(p(0.82, 0.75, 0.86)), p(0.0, 0.35, 0.35) + d.mul_each(p(1.05, 0.98, 1.1)), 0.05, 0.005, 3.0); }
	for s in [-1.0f32, 1.0] { k.shiny(0xFFFFFF, 0.6).ball(s * 0.46, 0.34, -0.78, 0.09, 2.0).ball(s * 0.12, 0.42, -0.86, 0.07, 2.0).shiny(0x5A2A36, 0.5).tube(&[p(s * 0.14, -0.25, -0.9), p(s * 0.24, -0.45, -1.02), p(s * 0.1, -0.62, -0.98)], 0.07, 0.015, 5.0); }
	for s in [-1.0f32, 1.0] {
		k.shiny(0xFFFFFF, 0.6).ell(p(s * 0.24, 0.12, -0.92), p(0.19, 0.22, 0.12), 3.0).paint(0x101010).ell(p(s * 0.22, 0.08, -1.02), p(0.08, 0.1, 0.06), 2.0);
		k.paint(0x34323F);
		for i in to(0.0, 4.0) {
			let z: f32 = -0.5 + i * 0.35;
			k.ball(s * (1.15 + 0.1 * (i % 2.0)), 0.62 - i * 0.08, z, 0.11, 2.0).tube(&[p(s * 0.5, 0.1, z * 0.6), p(s * (1.15 + 0.1 * (i % 2.0)), 0.62 - i * 0.08, z), p(s * 1.45, -0.55, z * 1.5)], 0.1, 0.05, 6.0);
		}
	}
}

pub fn wing(k: &mut MeshKit, side: f32) {
	// ali con la sfumatura arancio-rosa del disegno
	k.paint(0x2F3A40).ell(p(side * 1.0, 0.75, 0.02), p(1.02, 0.98, 0.05), 5.0).ell(p(side * 0.72, -0.85, 0.02), p(0.76, 0.8, 0.05), 5.0);
	k.paint(0xFFC46B).ell(p(side * 1.0, 0.78, 0.0), p(0.88, 0.84, 0.09), 5.0).paint(0xFF8FA8).ell(p(side * 0.95, 0.45, 0.0), p(0.68, 0.5, 0.1), 4.0);
	k.paint(0xFF83DC).ell(p(side * 0.72, -0.85, 0.0), p(0.63, 0.67, 0.09), 5.0).paint(0xFFE27A).ell(p(side * 1.1, 0.95, 0.0), p(0.28, 0.28, 0.12), 3.0).ell(p(side * 0.75, -0.95, 0.0), p(0.22, 0.22, 0.12), 3.0);
}

pub fn butterfly_body(k: &mut MeshKit) {
	k.shiny(0x2F3A40, 0.4).limb(p(0.0, -1.3, 0.0), p(0.0, 0.9, 0.0), 0.13, 0.17, 8.0).ball(0.0, 1.15, 0.0, 0.24, 3.0);
	k.tube(&[p(0.06, 1.3, 0.0), p(0.25, 1.75, -0.1), p(0.5, 1.95, -0.1)], 0.04, 0.05, 5.0).tube(&[p(-0.06, 1.3, 0.0), p(-0.25, 1.75, -0.1), p(-0.5, 1.95, -0.1)], 0.04, 0.05, 5.0);
}

pub fn crate_box(k: &mut MeshKit) {
	k.at(0.0, -4.72, 0.0, 0.0, 0.0, 0.0).paint(0xE8C089).bx(V3::ZERO, p(4.6, 2.8, 3.6), 0.05, 1.0).paint(0xC08F55);
	for i in upto(-1.0, 1.0) { k.bx(p(0.0, i * 0.62, -1.82), p(4.5, 0.06, 0.06), 0.01, 1.0); }
	k.paint(0xD0A066);
	for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.bx(p(x * 2.2, 0.0, z * 1.7), p(0.42, 3.0, 0.42), 0.08, 2.0); } }
	for y in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { k.bx(p(0.0, y * 1.32, z * 1.7), p(4.7, 0.36, 0.4), 0.08, 2.0); } }
	k.paint(0x5B3A1E).pixels(&ACME, -1.28, 0.4, 0.15, -1.93, -1.8);
	// angolari di ferro coi chiodi, nodi del legno, assi anche sul coperchio
	for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { k.shiny(0x8A8F9C, 0.6).bx(p(x * 2.12, y * 1.22, -1.93), p(0.66, 0.62, 0.08), 0.04, 2.0).shiny(0x4A4E5A, 0.7).ball(x * 2.26, y * 1.36, -1.98, 0.08, 2.0).ball(x * 1.96, y * 1.08, -1.98, 0.08, 2.0); } }
	k.paint(0xA9763E).ell(p(1.35, 0.78, -1.8), p(0.18, 0.12, 0.04), 2.0).ell(p(-1.5, -0.72, -1.8), p(0.16, 0.1, 0.04), 2.0).paint(0xB98A50); for i in upto(-2.0, 2.0) { k.bx(p(i * 0.86, 1.41, 0.0), p(0.05, 0.05, 3.4), 0.01, 1.0); }
	k.origin();
}

/// Paracadute con le funi, da aperto (q = 0) a ripiegato dentro la cassa (q = 1). A terra il telo si affloscia
/// partendo dal bordo, ondeggia, si adagia sulla cassa e viene tirato dentro.
pub fn chute(k: &mut MeshKit, q: f32) {
	const LID: f32 = -3.25; // il coperchio della cassa
	let ease = |a: f32, b: f32| { let t = ((q - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
	let (rim, crown, pull) = (ease(0.0, 0.5), ease(0.06, 0.62), ease(0.6, 1.0));
	let wave = (PI * (q / 0.8).min(1.0)).sin();
	let open = [v(6.0, 0.0), v(5.75, 1.5), v(4.8, 3.0), v(3.0, 4.1), v(0.0, 4.6)];
	let at = |i: usize, a: f32| {
		let o = if i % 2 == 0 { open[i / 2] } else { (open[i / 2] + open[i / 2 + 1]) * 0.5 };
		let high = o.y / 4.6;
		let r = o.x * (1.0 + 0.1 * wave + 0.09 * rim * (12.0 * a).cos() * (1.0 - high) + 0.07 * wave * (5.0 * a - 9.0 * q).sin());
		let (x, z) = (r * a.cos(), r * a.sin() * (1.0 - 0.25 * rim));
		// oltre il bordo della cassa il telo pende, ma non sotto terra
		let hang = ((x / 2.4).powi(2) + (z / 1.9).powi(2)).sqrt() - 1.0;
		let rest = (LID + 0.45 * high - 0.95 * hang.max(0.0)).max(-5.9 + 0.3 * high);
		let mut y = lerp(1.55 + o.y, rest, lerp(rim, crown, high));
		y += 0.55 * wave * (3.0 * a + 8.0 * q).sin() * o.x / 6.0;
		// il centro cade un po' di lato, poi tutto rientra nel coperchio
		let lean = 1.7 * wave * high;
		let keep = 1.0 - pull;
		p((x + lean) * keep, lerp(y, LID - 0.1, pull) + 1.3 * (PI * pull).sin() * (1.0 - high), z * keep)
	};
	let gores = |j: usize| ink(if j / 2 % 2 == 0 { 0xF4F5FA } else { 0xFF6B5E }, 0.0);
	k.cloth(9, 24, &at, &gores, ink(0x9AA0AE, 0.0));
	k.paint(0xE6E8F0);
	for i in 0..8 {
		let a = -(i as f32 * 45.0 + 20.0) * PI / 180.0;
		let (low, high) = (p(a.cos() * 2.1 * (1.0 - pull), -3.3, a.sin() * 1.6 * (1.0 - pull)), at(0, a));
		// quando il telo scende le funi non sono più tese
		let slack = (6.2 - (high - low).len()).max(0.0) * 0.16 * (1.0 - pull);
		let mid = |t: f32| { let m = lerp3(low, high, t); p(m.x * (1.0 + 0.12 * slack), (m.y - slack * 0.8).max(-5.9), m.z * (1.0 + 0.12 * slack)) };
		let path = [low, mid(0.33), mid(0.67), high];
		if pull < 0.97 { for s in 0..3 { k.rod(path[s], path[s + 1], 0.05, 3.0); } }
	}
}

pub fn rock(k: &mut MeshKit) {
	let mut r = Seeded::new(5);
	let c = [0x7A4A22, 0x8F5A2B, 0x6A3E1C, 0xA06A35];
	k.paint(c[0]).ell(p(0.0, -0.3, 0.0), p(1.75, 1.45, 1.5), 2.0);
	for i in to(0.0, 12.0) {
		let d = p(r.unit() * 2.0 - 1.0, r.unit() * 1.7 - 0.7, r.unit() * 2.0 - 1.0).norm();
		k.att(d.mul_each(p(1.25, 1.0, 1.05)) + p(0.0, -0.3, 0.0), random3(&mut r)).paint(c[r.below(4.0) as usize]).ell(V3::ZERO, V3::ONE * (0.55 + 0.4 * r.unit()), 1.0);
	}
	k.origin();
}

fn random3(r: &mut Seeded) -> Q {
	euler(r.below(360.0), r.below(360.0), r.below(360.0))
}

pub fn umbrella(k: &mut MeshKit) {
	let c = [0xFF7F66, 0xFFD25E, 0xB3CCFF, 0x9BE08A];
	k.lathe_in(&[v(2.0, 0.35), v(1.75, 1.0), v(1.15, 1.5), v(0.0, 1.72)], 16.0, Some(&|i| ink(c[i as usize / 2 % 4], 0.0)), false);
	k.lathe_in(&[v(0.0, 1.62), v(1.1, 1.42), v(1.7, 0.95), v(1.95, 0.35)], 16.0, Some(&|i| ink(c[i as usize / 2 % 4], 0.0).scaled(0.8)), false);
	k.shiny(0x8A4A1C, 0.4).rod(p(0.0, 1.95, 0.0), p(0.0, -1.2, 0.0), 0.09, 8.0).tube(&[p(0.0, -1.1, 0.0), p(0.06, -1.5, 0.0), p(0.3, -1.72, 0.0), p(0.56, -1.55, 0.0), p(0.6, -1.2, 0.0)], 0.12, 0.12, 7.0);
	// stecche, puntine, perla in cima
	k.shiny(0xE9EDF4, 0.8); for i in to(0.0, 8.0) { let a = i * PI / 4.0; let (c, s) = (cos(a), sin(a)); k.tube(&[p(1.96 * c, 0.38, 1.96 * s), p(1.72 * c, 0.98, 1.72 * s), p(1.12 * c, 1.46, 1.12 * s), p(0.1 * c, 1.7, 0.1 * s)], 0.035, 0.03, 4.0).ball(2.0 * c, 0.33, 2.0 * s, 0.075, 2.0).rod(p(0.0, 0.7, 0.0), p(1.3 * c, 1.26, 1.3 * s), 0.025, 4.0); }
	k.ball(0.0, 2.0, 0.0, 0.13, 3.0);
}

pub fn barrel(k: &mut MeshKit) {
	// di fronte si vede il fondo, come nel disegno
	k.at(0.0, 0.0, 0.0, 90.0, 0.0, 0.0);
	k.lathe_in(&[v(1.6, -1.6), v(1.92, -0.8), v(2.0, 0.0), v(1.92, 0.8), v(1.6, 1.6)], 18.0, Some(&|i| ink(if i % 2.0 == 0.0 { 0xB98652 } else { 0xA57444 }, 0.0)), true);
	k.shiny(0x6E5A48, 0.6);
	for y in [-1.45, -0.6, 0.6, 1.45] { let q: f32 = 2.03 - y * y * 0.16; k.lathe(&[v(q - 0.1, y - 0.16), v(q + 0.05, y - 0.14), v(q + 0.05, y + 0.14), v(q - 0.1, y + 0.16)], 18.0); }
	k.paint(0xD99A66).cone(p(0.0, -1.55, 0.0), p(0.0, -1.4, 0.0), 1.5, 1.5, 18.0).paint(0xC08555).cone(p(0.0, 1.4, 0.0), p(0.0, 1.55, 0.0), 1.5, 1.5, 18.0).origin();
	k.paint(0xA96E40);
	for i in upto(-2.0, 2.0) { let h: f32 = sqrt(2.1 - i * i * 0.3); k.bx(p(i * 0.55, 0.0, -1.56), p(0.05, h * 2.0, 0.05), 0.01, 1.0); }
	// chiodi sul cerchio, tappo e rubinetto
	k.shiny(0xC9B8A0, 0.7); for i in to(0.0, 10.0) { let a = i * PI / 5.0; k.ball(1.72 * cos(a), 1.72 * sin(a), -1.62, 0.07, 2.0); }
	k.paint(0x5E3A1C).cone(p(0.0, 0.55, -1.52), p(0.0, 0.55, -1.72), 0.26, 0.22, 10.0).shiny(0xF7C52E, 0.8).rod(p(0.0, -0.75, -1.5), p(0.0, -0.75, -2.0), 0.13, 8.0).rod(p(0.0, -0.75, -1.92), p(0.0, -1.1, -1.92), 0.1, 7.0).bx(p(0.0, -0.52, -1.85), p(0.5, 0.1, 0.1), 0.04, 1.0);
}

pub fn bomb(k: &mut MeshKit) {
	k.shiny(0x23242E, 0.9).ball(-0.6, -0.4, 0.0, 1.4, 7.0).shiny(0x4A4C5A, 0.6).cone(p(0.05, 0.75, 0.0), p(0.4, 1.3, 0.0), 0.5, 0.45, 14.0).paint(0xFFFFFF).ell(p(-1.15, 0.2, -1.12), p(0.22, 0.32, 0.08), 3.0).shiny(0x8A8F9C, 0.7); for i in to(0.0, 6.0) { let a = i * PI / 3.0; k.ball(0.17 + 0.42 * cos(a), 1.0 - 0.27 * cos(a), 0.5 * sin(a), 0.07, 2.0); }
	k.paint(0xE8261C).tube(&[p(0.38, 1.25, 0.0), p(0.75, 1.55, 0.0), p(1.2, 1.25, 0.0), p(1.6, 0.95, 0.0), p(1.95, 1.0, 0.0)], 0.09, 0.07, 7.0).paint(0xFFD23F).ball(1.98, 1.02, 0.0, 0.2, 3.0).paint(0xFF8A1E); for i in to(0.0, 7.0) { let a = i * PI * 2.0 / 7.0; k.cone(p(1.98 + 0.12 * cos(a), 1.02 + 0.12 * sin(a), 0.0), p(1.98 + 0.5 * cos(a), 1.02 + 0.5 * sin(a), 0.0), 0.07, 0.01, 4.0); }
}

pub fn coin(k: &mut MeshKit) {
	k.at(0.0, 0.0, 0.0, 90.0, 0.0, 0.0).shiny(0xE8AE35, 0.8).lathe(&[v(0.0, -0.2), v(1.72, -0.2), v(1.76, -0.3), v(1.98, -0.26), v(1.98, 0.26), v(1.76, 0.3), v(1.72, 0.2), v(0.0, 0.2)], 32.0).origin();
	// stella in rilievo, perline sul bordo, zigrinatura
	for z in [-1.0f32, 1.0] { k.at(0.0, 0.0, z * 0.2, 0.0, 0.0, 0.0); star(k.shiny(0xFFD25E, 0.9), 1.05, 0.14); k.origin(); }
	k.shiny(0xFFD25E, 0.9); for i in to(0.0, 20.0) { let a = i * PI / 10.0; for z in [-0.21f32, 0.21] { k.ell(p(1.5 * cos(a), 1.5 * sin(a), z), p(0.07, 0.07, 0.05), 1.0); } } k.shiny(0xC98A1E, 0.6); for i in to(0.0, 28.0) { let a = i * PI / 14.0; k.rod(p(1.98 * cos(a), 1.98 * sin(a), -0.2), p(1.98 * cos(a), 1.98 * sin(a), 0.2), 0.035, 4.0); }
}

pub fn cube(k: &mut MeshKit, color: i32) {
	k.shiny(color, 0.8).bx(V3::ZERO, V3::ONE * 1.94, 0.26, 4.0);
	k.shiny(0xF4F6FF, 0.5); // i riflessi agli angoli dei cubi originali
	for x in [-1.0f32, 1.0] { for y in [-1.0f32, 1.0] { k.bx(p(x * 0.6, y * 0.76, -0.96), p(0.36, 0.09, 0.05), 0.03, 2.0).bx(p(x * 0.76, y * 0.6, -0.96), p(0.09, 0.36, 0.05), 0.03, 2.0); } }
}
