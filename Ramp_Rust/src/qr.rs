//! Codice QR per un indirizzo web. Basta un solo formato: versione 3 (29 x 29 quadretti),
//! correzione d'errore M, fino a 42 caratteri.
use crate::image::Image;

pub const MAX: usize = 42;
const SIZE: usize = 29;
const BORDER: usize = 4;
/// Quadretti per lato, bordo bianco compreso.
pub const SIDE: usize = SIZE + 2 * BORDER;
const DATA: usize = 44;
const CHECK: usize = 26;
const FORMAT: u32 = 0x5412; // correzione M e maschera 0, già codificati

pub fn image(text: &str) -> Image {
	let dark = encode(text);
	let side = SIDE;
	let mut px = vec![255u8; side * side * 4];
	for y in 0..SIZE {
		for x in 0..SIZE {
			if dark[y][x] { let i = ((side - 1 - y - BORDER) * side + x + BORDER) * 4; px[i..i + 3].fill(0); }
		}
	}
	Image { w: side as i32, h: side as i32, px }
}

struct Grid { dark: [[bool; SIZE]; SIZE], used: [[bool; SIZE]; SIZE] }
impl Grid {
	fn set(&mut self, x: usize, y: usize, on: bool) { self.dark[y][x] = on; self.used[y][x] = true; }
	fn finder(&mut self, cx: i32, cy: i32) {
		for y in -4..=4 {
			for x in -4..=4i32 {
				let (px, py) = (cx + x, cy + y);
				if px < 0 || px >= SIZE as i32 || py < 0 || py >= SIZE as i32 { continue; }
				let ring = x.abs().max(i32::abs(y));
				self.set(px as usize, py as usize, ring != 2 && ring != 4);
			}
		}
	}
}

pub fn encode(text: &str) -> [[bool; SIZE]; SIZE] {
	let words = codewords(text.as_bytes());
	let mut g = Grid { dark: [[false; SIZE]; SIZE], used: [[false; SIZE]; SIZE] };
	for i in 0..SIZE { g.set(6, i, i % 2 == 0); g.set(i, 6, i % 2 == 0); }
	g.finder(3, 3);
	g.finder(SIZE as i32 - 4, 3);
	g.finder(3, SIZE as i32 - 4);
	for y in 0..5i32 { for x in 0..5i32 { g.set(20 + x as usize, 20 + y as usize, (x - 2).abs().max((y - 2).abs()) != 1); } }
	let f = |i: usize| FORMAT >> i & 1 != 0;
	for i in 0..=5 { g.set(8, i, f(i)); }
	g.set(8, 7, f(6));
	g.set(8, 8, f(7));
	g.set(7, 8, f(8));
	for i in 9..15 { g.set(14 - i, 8, f(i)); }
	for i in 0..8 { g.set(SIZE - 1 - i, 8, f(i)); }
	for i in 8..15 { g.set(8, SIZE - 15 + i, f(i)); }
	g.set(8, SIZE - 8, true);
	// i dati salgono e scendono a zig-zag, due colonne alla volta, da destra
	let mut bit = 0;
	for right in [28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 5, 3, 1usize] {
		let up = (right + 1) & 2 == 0;
		for step in 0..SIZE {
			for j in 0..2 {
				let (x, y) = (right - j, if up { SIZE - 1 - step } else { step });
				if g.used[y][x] { continue; }
				let on = bit < words.len() * 8 && words[bit / 8] >> (7 - bit % 8) & 1 != 0;
				bit += 1;
				g.dark[y][x] = on ^ ((x + y) % 2 == 0); // maschera 0
			}
		}
	}
	g.dark
}

/// Dati (tipo "byte", lunghezza, testo, riempimento) seguiti dai codici di correzione Reed-Solomon.
fn codewords(t: &[u8]) -> Vec<u8> {
	let t = &t[..t.len().min(MAX)];
	let mut all = vec![0u8; DATA];
	all[0] = 0x40 | (t.len() >> 4) as u8;
	all[1] = (t.len() << 4) as u8;
	for (i, c) in t.iter().enumerate() { all[i + 1] |= c >> 4; all[i + 2] = c << 4; }
	for (n, i) in (t.len() + 2..DATA).enumerate() { all[i] = if n % 2 == 0 { 0xEC } else { 0x11 }; }
	let mut gen_ = [0u8; CHECK];
	gen_[CHECK - 1] = 1;
	let mut root = 1u8;
	for _ in 0..CHECK {
		for j in 0..CHECK {
			gen_[j] = mul(gen_[j], root);
			if j + 1 < CHECK { gen_[j] ^= gen_[j + 1]; }
		}
		root = mul(root, 2);
	}
	let mut rest = [0u8; CHECK];
	for i in 0..DATA {
		let factor = all[i] ^ rest[0];
		rest.rotate_left(1);
		rest[CHECK - 1] = 0;
		for j in 0..CHECK { rest[j] ^= mul(gen_[j], factor); }
	}
	all.extend(rest);
	all
}
fn mul(a: u8, b: u8) -> u8 {
	let mut z = 0i32;
	for i in (0..8).rev() {
		z = z << 1 ^ (z >> 7) * 0x11D;
		z ^= (b as i32 >> i & 1) * a as i32;
	}
	z as u8
}
