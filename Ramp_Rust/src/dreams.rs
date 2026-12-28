//! I panorami dei quadri dopo il primo e le icone dei loro oggetti.
use crate::math::*;
use crate::meshkit::*;
use crate::model::*;
use crate::props;
use crate::toys;

/// Fotografia di un oggetto per il pannello: mezza altezza inquadrata e modello.
pub fn icon(i: i32, sh: &mut Shapes) -> (f32, Model) {
	let mut m = Model::studio();
	m.add(sh, &format!("t:oggetto {i}"), ROOT, V3::ZERO, Mat::Toon, |k| toys::item(k, i));
	m.nodes[ROOT].rot = Q::euler(-8.0, 14.0, 0.0);
	m.place();
	(2.3, m)
}

/// Un pezzo di panorama: nome, forma, luce propria e foschia, se segue l'inquadratura.
pub type Part = (&'static str, fn(&mut MeshKit), [f32; 2], bool);
const FLOOR: f32 = -48.0;
/// I quadri vanno da -100 a circa 400: il panorama è centrato lì in mezzo.
const MID: f32 = 115.0;

fn heaven(k: &mut MeshKit, c: [i32; 6]) {
	let y = [-900.0, 20.0, 110.0, 230.0, 400.0, 1200.0];
	for i in 0..5 { k.band(-1800.0, y[i], 1800.0, y[i + 1], 850.0, ink(c[i], 0.0), ink(c[i + 1], 0.0)); }
}
fn sun(k: &mut MeshKit, c: i32, x: f32, y: f32, r: f32) { k.paint(c).ell(p(x, y, 830.0), p(r, r, 4.0), 7.0); }
fn stars(k: &mut MeshKit, n: i32, low: f32) {
	let mut r = Seeded::new(33);
	for _ in 0..n { let s = r.range(0.7, 2.6); k.paint([0xFFFFFF, 0xFFF3C2, 0xCFE0FF][r.below(3.0) as usize]).ell(p(r.range(-620.0, 620.0), r.range(low, 520.0), 820.0), p(s, s, 0.6), 2.0); }
}
fn puffs(k: &mut MeshKit, c: i32, seed: i32, n: i32, low: f32, high: f32) {
	let mut r = Seeded::new(seed);
	k.paint(c);
	for _ in 0..n {
		let z = r.range(45.0, 260.0);
		let s = r.range(4.0, 9.0) * (1.0 + z / 300.0);
		let c = p(r.range(-1.0, 1.0) * (300.0 + z * 0.8) + MID, r.range(low, high), z);
		let n = 4.0 + r.below(3.0);
		for b in to(0.0, n) { let q = (b + 0.5) / n * 2.0 - 1.0; let size = s * (1.0 - 0.55 * q * q) * r.range(0.8, 1.1); k.ell(c + p(q * s * 2.1, size * 0.35, r.range(-1.0, 1.0) * s * 0.4), p(size, size * 0.72, size * 0.8), 3.0); }
	}
}
/// Colline con qualcosa che ci cresce sopra; `flat` le schiaccia.
fn hills(k: &mut MeshKit, plain: i32, colors: [i32; 4], seed: i32, flat: f32, each: i32, grow: fn(&mut MeshKit, V3, f32, &mut Seeded)) {
	let mut r = Seeded::new(seed);
	k.paint(plain).bx(p(MID, FLOOR - 300.0, 440.0), p(3000.0, 600.0, 940.0), 1.0, 1.0);
	for i in 0..84 {
		let z = 50.0 + i as f32 * 3.6;
		let x = r.range(-1.0, 1.0) * (320.0 + z * 1.05) + MID;
		let (w, h) = (r.range(34.0, 78.0), (r.range(14.0, 34.0) + z * 0.05) * flat);
		k.paint(vary(&mut r, colors[i % 4], 0.05)).ell(p(x, FLOOR, z), p(w, h, w * 0.7), 5.0);
		for _ in 0..each {
			let (a, b, s) = (r.range(-0.65, 0.65), r.range(-0.75, -0.1), r.range(2.2, 4.4));
			let up = max(0.0, 1.0 - a * a - b * b).sqrt();
			grow(k, p(x + a * w, FLOOR + up * h - 0.6, z + b * w * 0.7), s, &mut r);
		}
	}
}
fn round_tree(k: &mut MeshKit, a: V3, s: f32, r: &mut Seeded, c: i32) { k.paint(0x8A6545).rod(a, a + V3::UP * s, s * 0.13, 5.0).paint(vary(r, c, 0.14)).ell(a + V3::UP * (s * 1.6), p(s * 0.8, s * 0.95, s * 0.8), 3.0); }
fn cone_tree(k: &mut MeshKit, a: V3, s: f32, r: &mut Seeded, c: i32, w: f32, h: f32) { k.paint(0x7A5230).rod(a, a + V3::UP * (s * 0.6), s * 0.1, 5.0).paint(vary(r, c, 0.12)).cone(a + V3::UP * (s * 0.35), a + V3::UP * (s * h), s * w, 0.03, 8.0); }
fn cottage(k: &mut MeshKit, a: V3, s: f32, wall: i32, roof: i32) { k.paint(wall).bx(a + p(0.0, s * 0.5, 0.0), p(s * 1.7, s * 1.2, s * 1.2), 0.05, 1.0).paint(roof).att(a + p(0.0, s, 0.0), Q::rot_y(45.0)).cone(V3::ZERO, p(0.0, s * 0.95, 0.0), s * 1.35, 0.05, 4.0).origin().paint(0x4A3440).bx(a + p(0.0, s * 0.35, -s * 0.6), p(s * 0.3, s * 0.65, 0.1), 0.02, 1.0); }
fn tower(k: &mut MeshKit, a: V3, r: f32, h: f32, wall: i32, roof: i32) { k.paint(wall).cone(a, a + V3::UP * h, r, r * 0.92, 14.0).cone(a + V3::UP * h, a + V3::UP * (h + r * 0.7), r * 1.2, r * 1.2, 14.0).shiny(roof, 0.5).cone(a + V3::UP * (h + r * 0.7), a + V3::UP * (h + r * 3.4), r * 1.3, 0.05, 14.0); }

fn sky1(k: &mut MeshKit) { heaven(k, [0xFFE3EE, 0xFFE3EE, 0xF6CDEB, 0xD0B4F2, 0x9FA4F0, 0x7F8AE6]); sun(k, 0xFFF6CF, -210.0, 260.0, 40.0); }
fn land1(k: &mut MeshKit) {
	hills(k, 0x8FD98A, [0x86D67A, 0x9FE08A, 0x76CBA0, 0xB0E59A], 7, 1.0, 3, |k, a, s, r| if r.unit() < 0.45 { k.paint(0xF7EEDC).limb(a, a + V3::UP * (s * 1.5), s * 0.24, s * 0.2, 6.0).paint([0xE8456B, 0x5BB8E8, 0xF2A24A, 0x9A6BD8][r.below(4.0) as usize]).lathe_on(a + V3::UP * (s * 1.3), s); } else { round_tree(k, a, s, r, 0x5FB65A) });
	// il castello di carte della Regina
	let a = p(230.0, FLOOR + 18.0, 190.0);
	k.paint(0x9FE08A).ell(a + p(0.0, -14.0, 0.0), p(70.0, 18.0, 50.0), 6.0);
	for (x, r, h) in [(-24.0, 6.0, 30.0), (0.0, 9.0, 48.0), (24.0, 6.0, 34.0), (-12.0, 5.0, 22.0), (13.0, 5.0, 24.0)] { tower(k, a + p(x, 0.0, 0.0), r, h, 0xFFF3F6, 0xE23B5A); }
	k.paint(0xFFF3F6).bx(a + p(0.0, 8.0, 0.0), p(50.0, 18.0, 8.0), 0.4, 1.0);
	// tazze giganti
	for (x, z, c) in [(-60.0f32, 110.0f32, 0x5E94DB), (70.0, 90.0, 0xF7D04A), (360.0, 120.0, 0xE88AB0)] { k.at(x, FLOOR + 14.0, z, 0.0, 0.0, 0.0).shiny(c, 0.5).lathe(&[v(0.0, 0.0), v(7.0, 0.0), v(12.0, 13.0), v(11.0, 13.0), v(0.0, 11.0)], 20.0).tube(&[p(11.0, 11.0, 0.0), p(18.0, 9.0, 0.0), p(9.0, 3.0, 0.0)], 1.3, 1.2, 7.0).origin(); }
}
trait Cap { fn lathe_on(&mut self, a: V3, s: f32); }
impl Cap for MeshKit { fn lathe_on(&mut self, a: V3, s: f32) { self.ell(a, p(s * 1.1, s * 0.75, s * 1.1), 4.0); } }

fn sky2(k: &mut MeshKit) { heaven(k, [0xD8F6F2, 0xD8F6F2, 0xA5E6F2, 0x6FCBF0, 0x46A8E8, 0x2F86D6]); sun(k, 0xFFF3B8, 190.0, 250.0, 44.0); }
fn land2(k: &mut MeshKit) {
	let mut r = Seeded::new(5);
	k.shiny(0x3FB5DC, 0.6).bx(p(MID, FLOOR - 300.0, 440.0), p(3000.0, 600.0, 940.0), 1.0, 1.0);
	k.paint(0xDFF6FC); for _ in 0..90 { let z = r.range(30.0, 300.0); k.ell(p(r.range(-1.0, 1.0) * (300.0 + z) + MID, FLOOR + 0.1, z), p(r.range(4.0, 12.0), 0.3, 0.8), 2.0); }
	for i in 0..13 {
		let z = 70.0 + i as f32 * 18.0;
		let (x, w) = (r.range(-1.0, 1.0) * (260.0 + z) + MID, r.range(24.0, 56.0));
		k.paint(0xF4DC9A).ell(p(x, FLOOR, z), p(w, 5.0, w * 0.5), 5.0).paint(vary(&mut r, 0x5FBF5A, 0.1)).ell(p(x, FLOOR + 2.0, z + 3.0), p(w * 0.7, r.range(12.0, 40.0), w * 0.4), 5.0);
		for _ in 0..4 { let a = p(x + r.range(-0.8, 0.8) * w, FLOOR + 3.0, z - w * 0.2); let h = r.range(9.0, 15.0); k.paint(0xA9764C).rod(a, a + p(h * 0.2, h, 0.0), 0.7, 5.0).paint(0x4FAE3A); for q in to(0.0, 6.0) { let e = q * PI / 3.0; k.limb(a + p(h * 0.2, h, 0.0), a + p(h * 0.2 + 5.0 * cos(e), h - 1.4, 5.0 * sin(e)), 1.1, 0.2, 4.0); } }
	}
	// la nave di Uncino
	k.at(10.0, FLOOR + 5.0, 120.0, 0.0, 14.0, 0.0).paint(0x7A4A28).ell(p(0.0, 2.0, 0.0), p(26.0, 8.0, 7.0), 5.0).bx(p(-19.0, 9.0, 0.0), p(13.0, 9.0, 11.0), 0.8, 2.0).limb(p(22.0, 5.0, 0.0), p(38.0, 12.0, 0.0), 0.9, 0.4, 6.0);
	for (x, h) in [(-13.0f32, 34.0f32), (2.0, 44.0), (15.0, 32.0)] { k.paint(0x5E3A1C).rod(p(x, 4.0, 0.0), p(x, h + 6.0, 0.0), 0.6, 6.0).paint(0xFFF6E4).bx(p(x + 0.6, h * 0.42, -1.0), p(13.0, h * 0.34, 3.4), 1.7, 4.0).bx(p(x + 0.6, h * 0.8, -1.0), p(9.6, h * 0.27, 3.0), 1.5, 4.0); }
	k.paint(0x23273A).bx(p(5.0, 48.0, 0.0), p(6.0, 3.6, 0.3), 0.1, 1.0).origin();
}
fn sky3(k: &mut MeshKit) { heaven(k, [0xE4F8E0, 0xE4F8E0, 0xC2F0E4, 0x8CD8EE, 0x5CB8EA, 0x3F96DC]); sun(k, 0xFFF6CF, -250.0, 280.0, 44.0); }
fn land3(k: &mut MeshKit) {
	hills(k, 0x9EDB74, [0x8FD166, 0xE8CF5A, 0x7CC75F, 0xC2DA62], 11, 0.9, 3, |k, a, s, r| round_tree(k, a, s, r, 0x4FAE5A));
	// la strada di mattoni gialli e la Città di Smeraldo
	k.paint(0xF7CB3A); for i in to(0.0, 60.0) { k.ell(p(60.0 + 80.0 * sin(i * 0.16) + i * 2.6, FLOOR + 30.0 - 0.1 * i, 40.0 + i * 3.0), p(8.0 - i * 0.07, 0.8, 4.0), 3.0); }
	let a = p(235.0, FLOOR + 22.0, 235.0);
	k.paint(0x8FD166).ell(a + p(0.0, -18.0, 0.0), p(120.0, 22.0, 60.0), 6.0);
	for i in to(0.0, 15.0) { let x = (i - 7.0) * 8.0; let h = 66.0 - abs(i - 7.0) * 6.4 + (i * 2.3).sin() * 9.0; let q = 4.6 + (i * 1.7).sin(); k.shiny(if i % 2.0 == 0.0 { 0x3FD68A } else { 0x1FB572 }, 0.9).cone(a + p(x, 0.0, 6.0 * (i * 1.9).sin()), a + p(x, h, 6.0 * (i * 1.9).sin()), q, q * 0.8, 10.0).shiny(0x9FFFD0, 0.9).cone(a + p(x, h, 6.0 * (i * 1.9).sin()), a + p(x, h + q * 3.4, 6.0 * (i * 1.9).sin()), q * 0.95, 0.05, 10.0); }
}
fn sky4(k: &mut MeshKit) { heaven(k, [0xFFEBC2, 0xFFEBC2, 0xFFD8A0, 0xF9C09A, 0xB8B0D8, 0x8A9ADC]); sun(k, 0xFFF3B0, -170.0, 170.0, 52.0); }
fn land4(k: &mut MeshKit) {
	hills(k, 0xC9CB6A, [0xBFC860, 0xD9C566, 0x9FBB5A, 0xE0B866], 17, 0.95, 3, |k, a, s, r| if r.unit() < 0.7 { cone_tree(k, a, s, r, 0x3F7A4A, 0.32, 3.8) } else { round_tree(k, a, s, r, 0x8AA84A) });
	let mut r = Seeded::new(4);
	for i in to(0.0, 16.0) { let z = 70.0 + i * 9.0; cottage(k, p(r.range(-1.0, 1.0) * (240.0 + z) + MID, FLOOR + 17.0 + r.range(0.0, 6.0), z), r.range(6.0, 10.0), [0xF7E6C8, 0xF2C9A0, 0xF4DDB5][r.below(3.0) as usize], 0xC2563A); }
	// il tendone del Paese dei Balocchi
	let c = [0xE23B3B, 0xFFF6DE];
	for (x, z, q) in [(250.0f32, 150.0f32, 26.0f32), (300.0, 175.0, 18.0), (40.0, 180.0, 20.0)] { k.at(x, FLOOR + 16.0, z, 0.0, 0.0, 0.0).lathe_in(&[v(q, 0.0), v(q, q * 0.55), v(q * 0.5, q * 0.95), v(0.0, q * 1.5)], 20.0, Some(&|i| ink(c[i as usize % 2], 0.0)), false).paint(0xF7D04A).rod(p(0.0, q * 1.4, 0.0), p(0.0, q * 1.9, 0.0), 0.5, 5.0).paint(0x3F6FB5).bx(p(q * 0.16, q * 1.82, 0.0), p(q * 0.3, q * 0.14, 0.3), 0.05, 1.0).origin(); }
}
fn sky5(k: &mut MeshKit) { heaven(k, [0xF0F2B0, 0xF0F2B0, 0xCDE8A0, 0x9AD6B0, 0x6FBFC2, 0x4F9FC2]); sun(k, 0xFFFBE0, 120.0, 260.0, 42.0); }
fn land5(k: &mut MeshKit) {
	hills(k, 0x4F9A4A, [0x4F9F46, 0x5FAE4A, 0x3F8A50, 0x74B84A], 23, 1.15, 6, |k, a, s, r| if r.unit() < 0.6 { round_tree(k, a, s * 1.4, r, 0x3F8F3F) } else { k.paint(0x8A6545).rod(a, a + V3::UP * (s * 2.4), s * 0.12, 5.0).paint(vary(r, 0x5DB03F, 0.12)); for q in to(0.0, 5.0) { let e = q * PI * 0.4; k.limb(a + V3::UP * (s * 2.4), a + p(s * 1.2 * cos(e), s * 2.1, s * 1.2 * sin(e)), s * 0.28, 0.06, 4.0); } });
	// le Tane Fredde, la città perduta delle scimmie
	for (x, z, q) in [(150.0f32, 170.0f32, 1.0f32), (-20.0, 210.0, 0.8), (320.0, 200.0, 0.9)] { let a = p(x, FLOOR + 14.0, z); for j in to(0.0, 5.0) { k.paint(if j % 2.0 == 0.0 { 0xC9BE98 } else { 0xB5A982 }).bx(a + p(0.0, (j * 9.0 + 4.0) * q, 0.0), p((58.0 - j * 11.0) * q, 9.0 * q, (40.0 - j * 7.0) * q), 0.6, 1.0); } k.paint(0xC9BE98).lathe_at2(a + V3::UP * (45.0 * q), 7.0 * q); }
}
trait Dome { fn lathe_at2(&mut self, a: V3, r: f32) -> &mut Self; }
impl Dome for MeshKit { fn lathe_at2(&mut self, a: V3, r: f32) -> &mut Self { self.ell(a, p(r, r * 1.3, r), 5.0).cone(a + V3::UP * r, a + V3::UP * (r * 2.3), r * 0.4, 0.05, 8.0) } }
fn sky6(k: &mut MeshKit) { heaven(k, [0xF7F3DC, 0xF7F3DC, 0xDDEFE4, 0xB4DCEE, 0x8CC2EA, 0x6FA8DE]); sun(k, 0xFFF8D8, -200.0, 240.0, 40.0); }
fn land6(k: &mut MeshKit) {
	hills(k, 0xA5D67A, [0x9ACB6A, 0xB5D977, 0x86BF6A, 0xC9D676], 29, 0.7, 4, |k, a, s, r| { let c = if r.unit() < 0.3 { 0xE0A84A } else { 0x7AB55A }; round_tree(k, a, s, r, c) });
	k.shiny(0x7FC6EC, 0.6); for i in to(0.0, 70.0) { k.ell(p(MID - 220.0 + i * 6.6, FLOOR + 17.0, 46.0 + 14.0 * sin(i * 0.22)), p(9.0, 0.6, 7.0), 3.0); }
	// Toad Hall
	let a = p(270.0, FLOOR + 24.0, 150.0);
	k.paint(0xB5D977).ell(a + p(0.0, -16.0, 0.0), p(80.0, 18.0, 44.0), 6.0).paint(0xC97A5A).bx(a + p(0.0, 9.0, 0.0), p(56.0, 20.0, 16.0), 0.3, 1.0).paint(0x6B5A6E); for x in [-20.0f32, 0.0, 20.0] { k.att(a + p(x, 18.0, 0.0), Q::rot_y(45.0)).cone(V3::ZERO, p(0.0, 13.0, 0.0), 14.0, 0.1, 4.0).origin(); }
	k.paint(0xFFF3D0); for x in to(0.0, 7.0) { for y in to(0.0, 2.0) { k.bx(a + p(x * 7.4 - 22.0, 5.0 + y * 8.0, -8.2), p(3.0, 4.4, 0.4), 0.05, 1.0); } } k.paint(0x9A5A48); for x in [-12.0f32, 12.0] { k.bx(a + p(x, 30.0, 0.0), p(3.0, 10.0, 3.0), 0.1, 1.0); }
}
fn sky7(k: &mut MeshKit) { heaven(k, [0xFFF8E8, 0xFFF8E8, 0xE8F4EC, 0xC2E4F2, 0x9CCEF0, 0x7FB5E6]); sun(k, 0xFFFBE4, 210.0, 250.0, 38.0); }
fn land7(k: &mut MeshKit) {
	hills(k, 0xB5DE8A, [0xB0DB82, 0xC5E594, 0x9CCF7E, 0xD5E08C], 31, 0.75, 3, |k, a, s, r| if r.unit() < 0.5 { cone_tree(k, a, s, r, 0x5D9A5A, 0.62, 3.0) } else { round_tree(k, a, s, r, 0x7FBF6A) });
	// campi a righe e casette
	let mut r = Seeded::new(8);
	for i in to(0.0, 9.0) { let (x, z) = (MID - 270.0 + i * 66.0, 44.0 + (i % 3.0) * 16.0); for j in to(0.0, 7.0) { k.paint(if j % 2.0 == 0.0 { 0x8A6242 } else { 0x7ABF5A }).at(x + j * 5.0, FLOOR + 15.0, z, 0.0, 12.0, 0.0).ell(V3::ZERO, p(2.4, 2.0, 22.0), 3.0); } k.origin(); }
	for i in to(0.0, 7.0) { let z = 84.0 + i * 12.0; cottage(k, p(r.range(-1.0, 1.0) * (230.0 + z) + MID, FLOOR + 19.0, z), r.range(8.0, 12.0), 0xFFF6E8, [0xB5834A, 0x8A6A8A, 0xC2654A][i as usize % 3]); }
}
fn sky81(k: &mut MeshKit) { heaven(k, [0xD8F0F7, 0xD8F0F7, 0x9FD0F0, 0x5A8FD8, 0x2F3F9A, 0x120F3A]); let mut r = Seeded::new(3); for _ in 0..110 { let s = r.range(0.8, 2.4); k.paint(0xFFFFFF).ell(p(r.range(-620.0, 620.0), r.range(250.0, 520.0), 820.0), p(s, s, 0.6), 2.0); } }
/// Il mare dell'ottavo quadro visto da fuori, tagliato come in un acquario: davanti la parete d'acqua, coi raggi di luce e le bollicine.
const SEA: f32 = 38.0;
const GLASS: f32 = 62.0;
fn water8(k: &mut MeshKit) {
	let y = [-500.0, -60.0, -10.0, 30.0, SEA];
	let c = [0x0B3A66, 0x135488, 0x1F78B0, 0x46AEDB, 0x8FDDF2];
	for i in 0..4 { k.band(-1600.0, y[i], 1800.0, y[i + 1], GLASS, ink(c[i], 0.0), ink(c[i + 1], 0.0)); }
	let mut r = Seeded::new(12);
	for i in 0..26 {
		let (x, w, d) = (-300.0 + i as f32 * 32.0 + r.range(-9.0, 9.0), r.range(3.0, 9.0), r.range(26.0, 58.0));
		// il raggio si allarga e si spegne scendendo: a pezzi sempre più scuri
		for n in 0..9 {
			let (a, b) = (n as f32 / 9.0, (n as f32 + 1.0) / 9.0);
			let c = { let m = |s: i32| (lerp((0x7FD2EE >> s & 255) as f32, (0x2B83BC >> s & 255) as f32, a.sqrt()) as i32) << s; m(16) | m(8) | m(0) };
			let at = |q: f32| p(x - q * d * 0.35, SEA - 1.0 - w * 0.5 - q * d, GLASS - 0.4);
			k.paint(c).tube(&[at(a), at((a + b) * 0.5), at(b)], w * (0.5 + a * 0.4), w * (0.5 + b * 0.4), 4.0);
		}
	}
}
/// Il fondale: scogli, alghe, coralli e banchi di pesci davanti alla parete d'acqua; sopra, il mare fino all'orizzonte, le isole e le nuvole.
fn land8(k: &mut MeshKit) {
	k.paint(0x3F9AD0).bx(p(MID, SEA - 0.5, 406.0), p(3400.0, 1.0, 786.0), 0.1, 1.0);
	let mut r = Seeded::new(41);
	k.paint(0xCDBB86).bx(p(MID, -322.0, 42.0), p(3400.0, 600.0, 38.0), 1.0, 1.0);
	for i in 0..64 {
		let z = 32.0 + (i % 8) as f32 * 3.4;
		let x = -220.0 + i as f32 * 9.0 + r.range(-7.0, 7.0);
		let far = (z - 32.0) / 26.0; // più lontano, più azzurro
		let blue = |c: i32| { let m = |s: i32| { let (a, b) = (c >> s & 255, 0x2F7FB5 >> s & 255); (lerp(a as f32, b as f32, 0.25 + far * 0.5) as i32) << s }; m(16) | m(8) | m(0) };
		match i % 4 {
			0 | 2 => { let (w, h) = (r.range(7.0, 17.0), r.range(12.0, 34.0)); k.paint(blue([0x6B6B9A, 0x5A7A9A, 0x7A6A8A][i / 2 % 3])).ell(p(x, -24.0, z), p(w, h, 6.0), 4.0).ell(p(x + w * 0.8, -24.0, z - 1.0), p(w * 0.6, h * 0.6, 5.0), 3.0); }
			1 => for q in 0..3 { let (x, h) = (x + q as f32 * 3.6, r.range(18.0, 44.0)); k.paint(blue([0x2FA86A, 0x3FBF7A, 0x1F8A6A][q])).tube(&[p(x, -24.0, z), p(x + 2.6, -24.0 + h * 0.35, z), p(x - 2.2, -24.0 + h * 0.7, z), p(x + 1.6, -24.0 + h, z)], 1.5, 0.25, 6.0); },
			_ => for q in 0..5 { let z = z.min(44.0) - 6.0; let a = (q as f32 - 2.0) * 0.42; let h = r.range(9.0, 17.0); k.paint(blue([0xF2705A, 0xF79AC0, 0xF7B84A][i / 4 % 3])).rod(p(x, -23.0, z), p(x + a.sin() * h, -23.0 + a.cos() * h, z), 1.1, 6.0).ball(x + a.sin() * h, -23.0 + a.cos() * h, z, 1.6, 3.0); },
		}
	}
	for i in 0..72 {
		let g = i / 12;
		let a = p(-60.0 + g as f32 * 52.0 + r.range(-13.0, 13.0), [4.0, 22.0, 12.0][g % 3] + r.range(-6.0, 6.0), 30.0 + g as f32 * 4.0);
		k.shiny([0xF7D04A, 0xF2875A, 0xC9D8F0][g % 3], 0.6).ell(a, p(1.9, 0.95, 0.6), 3.0).cone(a + p(-1.5, 0.0, 0.0), a + p(-2.9, 0.0, 0.0), 0.2, 0.95, 5.0);
	}
	k.shiny(0xBFEBFA, 1.0);
	for _ in 0..150 { let s = r.range(0.3, 1.1); k.ell(p(r.range(-180.0, 320.0), r.range(-18.0, SEA - 4.0), r.range(24.0, GLASS - 4.0)), p(s, s, s), 4.0); }
	for i in 0..9 {
		let (x, z, w) = (MID - 420.0 + i as f32 * 105.0 + r.range(-30.0, 30.0), r.range(230.0, 330.0), r.range(26.0, 52.0));
		k.paint(vary(&mut r, 0x8FC76A, 0.08)).ell(p(x, SEA - 3.0, z), p(w, w * 0.42, 16.0), 5.0).paint(0xEAD9A0).ell(p(x, SEA - 2.0, z - 4.0), p(w * 1.15, 4.0, 18.0), 4.0);
		for _ in 0..5 { let q = r.range(-0.6, 0.6); let up = (1.0 - q * q).sqrt() * w * 0.4; round_tree(k, p(x + q * w, SEA - 4.0 + up, z - 6.0), r.range(3.0, 5.0), &mut r, 0x5FA85A); }
	}
	puffs(k, 0xFFFFFF, 22, 26, 62.0, 96.0);
}
fn sky82(k: &mut MeshKit) {
	heaven(k, [0x0B0A26, 0x0B0A26, 0x100E30, 0x15123A, 0x1A1644, 0x0B0A26]);
	stars(k, 260, -160.0);
	// la Terra all'orizzonte
	k.shiny(0x3F8FE0, 0.4).ell(p(-150.0, 210.0, 815.0), p(66.0, 66.0, 6.0), 9.0).paint(0x5FBF6A).ell(p(-172.0, 232.0, 810.0), p(28.0, 20.0, 3.0), 4.0).ell(p(-128.0, 196.0, 810.0), p(20.0, 30.0, 3.0), 4.0).paint(0xFFFFFF).ell(p(-150.0, 268.0, 809.0), p(24.0, 7.0, 2.0), 4.0).ell(p(-160.0, 206.0, 807.0), p(30.0, 5.0, 2.0), 3.0);
}
fn land82(k: &mut MeshKit) { hills(k, 0xA5A8BC, [0xB0B3C6, 0x9A9DB2, 0xC2C5D6, 0xA5A8BC], 43, 0.7, 2, |k, a, s, r| { let q = s * r.range(0.8, 1.8); k.paint(0x8A8DA2).ell(a + V3::UP * 0.6, p(q, q * 0.25, q * 0.8), 3.0).paint(0xD0D3E2).ell(a + p(0.0, 0.2, q * 0.5), p(q * 1.25, q * 0.3, q * 0.6), 3.0); }); }
/// L'ottavo quadro visto per intero: il mare sotto, la Terra in mezzo, lo spazio in cima.
fn sky83(k: &mut MeshKit) {
	let y = [-900.0, -60.0, -20.0, 45.0, 130.0, 1200.0];
	let c = [0xE4F6FB, 0xE4F6FB, 0x9FD0F0, 0x3A4FA8, 0x15123A, 0x0B0A26];
	for i in 0..5 { k.band(-1800.0, y[i], 1800.0, y[i + 1], 850.0, ink(c[i], 0.0), ink(c[i + 1], 0.0)); }
	stars(k, 170, 60.0);
}
fn none(k: &mut MeshKit) { k.paint(0xFFFFFF).ball(0.0, -800.0, 700.0, 0.1, 1.0); }
fn sky9(k: &mut MeshKit) { heaven(k, [0xFDEBE4, 0xFDEBE4, 0xE8E4F4, 0xBCD8F2, 0x8FBDEC, 0x6A9ADC]); sun(k, 0xFFF6DC, 230.0, 150.0, 36.0); }
fn land9(k: &mut MeshKit) {
	hills(k, 0xF0F6FC, [0xF7FBFF, 0xE4EEF8, 0xFFFFFF, 0xEAF2FA], 47, 0.8, 4, |k, a, s, r| { cone_tree(k, a, s, r, 0x4F8A7A, 0.66, 3.0); k.paint(0xFFFFFF).cone(a + V3::UP * (s * 1.7), a + V3::UP * (s * 3.1), s * 0.38, 0.03, 7.0); });
	let mut r = Seeded::new(14);
	for i in 0..18 { let (x, h, z) = (MID - 420.0 + i as f32 * 50.0 + r.range(-18.0, 18.0), r.range(70.0, 130.0), r.range(250.0, 330.0)); k.paint(vary(&mut r, 0x8FA5C9, 0.06)).cone(p(x, FLOOR, z), p(x, FLOOR + h, z), h * 0.7, 0.5, 7.0).paint(0xFFFFFF).cone(p(x, FLOOR + h * 0.62, z - 1.0), p(x, FLOOR + h + 1.0, z - 1.0), h * 0.3, 0.5, 7.0); }
	for i in to(0.0, 9.0) { let z = 74.0 + i * 11.0; cottage(k, p(r.range(-1.0, 1.0) * (230.0 + z) + MID, FLOOR + 18.0, z), r.range(6.0, 9.0), 0xB53A2E, 0xFFFFFF); }
}
fn sky10(k: &mut MeshKit) { heaven(k, [0xB58AE0, 0xB58AE0, 0x7A5BC9, 0x453A9A, 0x241F66, 0x14103F]); stars(k, 240, 60.0); }
fn land10(k: &mut MeshKit) {
	let mut r = Seeded::new(51);
	k.paint(0xC9A0E8).bx(p(MID, FLOOR - 300.0, 440.0), p(3000.0, 600.0, 940.0), 1.0, 1.0);
	let c = [0xE3B8F0, 0xCFA5EC, 0xF2C9EE, 0xB99AE6];
	for i in 0..110 { let z = 40.0 + i as f32 * 2.6; let w = r.range(12.0, 34.0); k.paint(vary(&mut r, c[i % 4], 0.05)).ell(p(r.range(-1.0, 1.0) * (300.0 + z) + MID, FLOOR + r.range(-4.0, 6.0), z), p(w, w * r.range(0.4, 0.7), w * 0.7), 4.0); }
	for (x, z, s) in [(230.0f32, 170.0f32, 1.0f32), (30.0, 210.0, 0.75), (-120.0, 160.0, 0.6)] { for (d, w, h) in [(-26.0f32, 7.0f32, 34.0f32), (-12.0, 8.0, 52.0), (4.0, 10.0, 70.0), (20.0, 8.0, 48.0), (33.0, 6.0, 30.0)] { let a = p(x + d * s, FLOOR + 6.0, z); k.paint([0xF7C5DE, 0xC5CFF7, 0xF7E6B0][(d.abs() as usize / 4) % 3]).cone(a, a + V3::UP * (h * s), w * s * 0.62, w * s * 0.56, 12.0).shiny(0xF7C52E, 0.7).ell(a + V3::UP * (h * s), p(w * s * 0.8, w * s * 0.8, w * s * 0.8), 5.0).cone(a + V3::UP * ((h + w * 0.6) * s), a + V3::UP * ((h + w * 1.9) * s), w * s * 0.2, 0.05, 6.0); } }
}
fn cl1(k: &mut MeshKit) { puffs(k, 0xFFF3FA, 21, 40, 8.0, 170.0); }
fn cl2(k: &mut MeshKit) { puffs(k, 0xFFFFFF, 22, 36, 30.0, 180.0); }
fn cl4(k: &mut MeshKit) { puffs(k, 0xFFF0DC, 24, 34, 30.0, 170.0); }
fn cl9(k: &mut MeshKit) { puffs(k, 0xFFFFFF, 29, 34, 40.0, 180.0); let mut r = Seeded::new(2); for _ in 0..420 { let s = r.range(0.25, 0.6); k.ell(p(r.range(-130.0, 420.0), r.range(-30.0, 80.0), r.range(20.0, 60.0)), p(s, s, s), 1.0); } }
fn cl10(k: &mut MeshKit) { puffs(k, 0xD9B5F0, 30, 44, 0.0, 160.0); k.paint(0xFFF3A0); let mut r = Seeded::new(8); for _ in 0..40 { let a = p(r.range(-200.0, 480.0), r.range(0.0, 120.0), r.range(40.0, 120.0)); k.at(a.x, a.y, a.z, 0.0, 0.0, r.range(-20.0, 20.0)); props::star(k, r.range(1.0, 2.6), 0.5); } k.origin(); }

/// Panorama, foschia e colore dell'aria di un quadro (80, 81 e 82 sono le tre parti dell'ottavo, 83 la sua vista intera).
pub fn backdrop(n: usize) -> ([Part; 3], [f32; 4], [f32; 4]) {
	const SKY: [f32; 2] = [1.0, 0.0];
	const LAND: [f32; 2] = [0.0, 1.0];
	const CLOUD: [f32; 2] = [0.55, 0.5];
	const DEEP: [f32; 2] = [0.25, 0.8];
	let h = |c: u32| { let c = hex(c); [c.r, c.g, c.b, 1.0] };
	match n {
		1 => ([("cielo 1", sky1, SKY, true), ("terra lontana 1", land1, LAND, false), ("nuvole 1", cl1, CLOUD, false)], h(0xF7DCEE), [1.0, 0.98, 1.02, 1.0]),
		2 => ([("cielo 2", sky2, SKY, true), ("terra lontana 2", land2, LAND, false), ("nuvole 2", cl2, CLOUD, false)], h(0xCFF2F2), [1.03, 1.0, 0.96, 1.0]),
		3 => ([("cielo 3", sky3, SKY, true), ("terra lontana 3", land3, LAND, false), ("nuvole 2", cl2, CLOUD, false)], h(0xD8F5E4), [1.0; 4]),
		4 => ([("cielo 4", sky4, SKY, true), ("terra lontana 4", land4, LAND, false), ("nuvole 4", cl4, CLOUD, false)], h(0xFFE2B5), [1.05, 0.98, 0.9, 1.0]),
		5 => ([("cielo 5", sky5, SKY, true), ("terra lontana 5", land5, LAND, false), ("nuvole 4", cl4, CLOUD, false)], h(0xDCEBA8), [0.96, 1.02, 0.9, 1.0]),
		6 => ([("cielo 6", sky6, SKY, true), ("terra lontana 6", land6, LAND, false), ("nuvole 2", cl2, CLOUD, false)], h(0xEEF3E0), [1.0; 4]),
		7 => ([("cielo 7", sky7, SKY, true), ("terra lontana 7", land7, LAND, false), ("nuvole 1", cl1, CLOUD, false)], h(0xF7F6E8), [1.02, 1.0, 0.97, 1.0]),
		80 => ([("cielo 81", sky81, SKY, true), ("mare 8", water8, SKY, false), ("fondale 8", land8, DEEP, false)], h(0x5FB5DA), [0.84, 0.98, 1.06, 1.0]),
		8 | 81 => ([("cielo 81", sky81, SKY, true), ("mare 8", water8, SKY, false), ("fondale 8", land8, DEEP, false)], h(0xCDE8F2), [1.0; 4]),
		83 => ([("cielo 83", sky83, SKY, true), ("mare 8", water8, SKY, false), ("fondale 8", land8, DEEP, false)], h(0xCDE8F2), [1.0; 4]),
		82 => ([("cielo 82", sky82, SKY, true), ("terra lontana 82", land82, [0.0, 0.7], false), ("niente", none, CLOUD, false)], h(0x2A2752), [0.92, 0.94, 1.06, 1.0]),
		9 => ([("cielo 9", sky9, SKY, true), ("terra lontana 9", land9, LAND, false), ("nuvole 9", cl9, CLOUD, false)], h(0xEFEDF6), [0.97, 0.99, 1.05, 1.0]),
		_ => ([("cielo 10", sky10, SKY, true), ("terra lontana 10", land10, LAND, false), ("nuvole 10", cl10, CLOUD, false)], h(0xA585DC), [0.88, 0.84, 1.06, 1.0]),
	}
}
