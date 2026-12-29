//! Pannello 2D: scritte, icone, pulsanti e comandi a tocco. Le misure sono riferite a una finestra
//! alta 576 e vengono scalate con quella vera, come nel gioco originale.
use crate::gui::{Gui, Look};
use crate::math::*;
use crate::world::World;
use crate::render::{Flat, Renderer};
use miniquad::TextureId;

#[derive(Clone, Copy, PartialEq)]
pub enum Align { Left, Center, Right }

/// Punto a cui è ancorato un elemento: frazione della finestra (y verso il basso) più uno spostamento.
#[derive(Clone, Copy)]
pub struct Anchor { pub fx: f32, pub fy: f32 }
pub const TOP_LEFT: Anchor = Anchor { fx: 0.0, fy: 0.0 };
pub const TOP: Anchor = Anchor { fx: 0.5, fy: 0.0 };
pub const CENTER: Anchor = Anchor { fx: 0.5, fy: 0.5 };
pub const BOTTOM: Anchor = Anchor { fx: 0.5, fy: 1.0 };
pub const BOTTOM_LEFT: Anchor = Anchor { fx: 0.0, fy: 1.0 };
pub const BOTTOM_RIGHT: Anchor = Anchor { fx: 1.0, fy: 1.0 };

pub struct Hud { pub quads: Vec<Flat>, pub batches: Vec<(TextureId, usize)>, pub w: f32, pub h: f32, pub k: f32 }
impl Hud {
	pub fn new() -> Hud { Hud { quads: vec![], batches: vec![], w: 1.0, h: 1.0, k: 1.0 } }
	pub fn begin(&mut self, w: f32, h: f32) { self.quads.clear(); self.batches.clear(); (self.w, self.h, self.k) = (w, h, h / 576.0); }
	/// Rettangolo in pixel dal punto di ancoraggio (y verso il basso) a pixel della finestra.
	pub fn place(&self, a: Anchor, r: [f32; 4]) -> [f32; 4] { [self.w * a.fx + r[0] * self.k, self.h * a.fy + r[1] * self.k, r[2] * self.k, r[3] * self.k] }
	fn push(&mut self, t: TextureId, pos: [[f32; 2]; 4], uv: [f32; 4], c: Col4) {
		let col = [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
		let u = [[uv[0], uv[1]], [uv[2], uv[1]], [uv[0], uv[3]], [uv[2], uv[3]]];
		for i in 0..4 { self.quads.push(Flat { pos: pos[i], uv: u[i], col }); }
		let n = self.quads.len() / 4;
		match self.batches.last_mut() { Some(b) if b.0 == t => b.1 = n, _ => self.batches.push((t, n)) }
	}
	pub fn image(&mut self, t: TextureId, r: [f32; 4], c: Col4) { self.push(t, [[r[0], r[1]], [r[0] + r[2], r[1]], [r[0], r[1] + r[3]], [r[0] + r[2], r[1] + r[3]]], [0.0, 1.0, 1.0, 0.0], c); }
	pub fn turned(&mut self, t: TextureId, r: [f32; 4], deg: f32, c: Col4) {
		let (s, co) = (deg * DEG).sin_cos();
		let (cx, cy, x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, r[2] / 2.0, r[3] / 2.0);
		let q = |a: f32, b: f32| [cx + a * co + b * s, cy - a * s + b * co];
		self.push(t, [q(-x, -y), q(x, -y), q(-x, y), q(x, y)], [0.0, 1.0, 1.0, 0.0], c);
	}
	/// Scritta anche su più righe; `at` è il punto di riferimento in pixel, `row` la riga di ancoraggio (0 alto, 0.5 centro, 1 basso).
	pub fn text(&mut self, r: &mut Renderer, s: &str, size: f32, at: [f32; 2], align: Align, row: f32, c: Col4) {
		if s.is_empty() || c.a <= 0.0 { return; }
		let px = (size * self.k).round().max(6.0) as u32;
		let m = r.font.horizontal_line_metrics(px as f32).unwrap();
		let line = m.ascent - m.descent;
		let lines: Vec<&str> = s.split('\n').collect();
		let mut y = at[1] - line * lines.len() as f32 * row + m.ascent;
		for l in lines {
			let glyphs: Vec<_> = l.chars().map(|c| r.glyph(c, px)).collect();
			let w: f32 = glyphs.iter().map(|g| g.advance).sum();
			let mut x = at[0] - match align { Align::Left => 0.0, Align::Center => w / 2.0, Align::Right => w };
			for g in glyphs {
				if g.w > 0.0 {
					let (a, b) = ((x + g.x).round(), (y - g.y - g.h).round());
					self.push(r.atlas.tex, [[a, b], [a + g.w, b], [a, b + g.h], [a + g.w, b + g.h]], g.uv, c);
				}
				x += g.advance;
			}
			y += line;
		}
	}

	/// Sul televisore, al posto del disegno della tastiera: tasti del telecomando e del controller.
	fn remote(&mut self, r: &mut Renderer) {
		let white = r.white();
		// la tabella è più lunga del disegno: la cornice continua fin sotto l'ultima riga
		for (at, c) in [([10.0, 206.0, 264.0, 173.0], 0x800000), ([11.7, 206.0, 260.6, 171.3], 0xEFFFFF)] { let q = self.place(TOP_LEFT, at); self.image(white, q, hex(c)); }
		let rows = if crate::web::NX { [["", "Buttons", ""], ["Move", "Left stick, arrows", ""], ["Jump", "A or B", ""], ["Fire", "Y or ZR", ""], ["Switch", "X or ZL", ""], ["Map", "+", ""], ["Exit", "-", ""]] } else { [["", "Remote", "Controller"], ["Move", "Ring", "Stick"], ["Jump", "OK", "A"], ["Fire", "Forward", "X"], ["Switch", "Rewind", "Y"], ["Map", "Menu", "Start"], ["Exit", "Back", "Select"]] };
		for (i, row) in rows.iter().enumerate() {
			for (s, x) in row.iter().zip([24.0, 98.0, 188.0]) {
				let q = self.place(TOP_LEFT, [x, 208.0 + 23.0 * i as f32, 0.0, 0.0]);
				self.text(r, s, 19.0, [q[0], q[1]], Align::Left, 0.0, hex(if i == 0 || x < 30.0 { 0xFF423F } else { 0x202830 }));
			}
		}
	}
	/// Elenco dei tasti della modalità debug, sotto i punti.
	pub fn cheats(&mut self, r: &mut Renderer, w: &World) {
		let (me, list) = (w.me, w.cheats());
		let white = r.white();
		let q = self.place(TOP_LEFT, [14.0, 84.0, 232.0, 40.0 + 28.0 * list.len() as f32]);
		self.image(white, q, rgba(1.0, 1.0, 1.0, 0.93));
		if let Some(n) = w.pick { let q = self.place(TOP_LEFT, [18.0, 91.0 + 28.0 * n as f32, 224.0, 26.0]); self.image(white, q, hex(0xFFD45A)); }
		let mut line = |y: f32, key: &str, s: &str, icon: Option<i32>| {
			for (s, x, c) in [(key, 26.0, 0xFF423F), (s, 50.0, 0x202830)] {
				let q = self.place(TOP_LEFT, [x, y, 0.0, 0.0]);
				self.text(r, s, 21.0, [q[0], q[1]], Align::Left, 0.5, hex(c));
			}
			if let Some(w) = icon {
				let q = self.place(TOP_LEFT, [212.0, y - 13.0, 26.0, 26.0]);
				let t = weapon(r, w, me);
				self.image(t, q, WHITE);
			}
		};
		line(104.0, "0", "Hide this list", None);
		for (i, (s, w)) in list.iter().enumerate() { line(132.0 + 28.0 * i as f32, &(i + 1).to_string(), s, *w); }
	}
	/// Nel menu: la modalità debug è accesa.
	pub fn debug_on(&mut self, r: &mut Renderer) {
		let white = r.white();
		let q = self.place(BOTTOM_LEFT, [14.0, -44.0, 150.0, 30.0]);
		self.image(white, q, hex(0xFFD45A));
		let q = self.place(BOTTOM_LEFT, [89.0, -29.0, 0.0, 0.0]);
		self.text(r, "Debug mode", 22.0, [q[0], q[1]], Align::Center, 0.5, hex(0x202830));
	}
	/// La riga dell'elenco che sta sotto quel punto dello schermo.
	pub fn cheat_at(&self, p: V2, rows: usize) -> Option<usize> {
		(0..=rows).find(|&n| { let q = self.place(TOP_LEFT, [14.0, 90.0 + 28.0 * n as f32, 232.0, 28.0]); p.x >= q[0] && p.x < q[0] + q[2] && p.y >= q[1] && p.y < q[1] + q[3] })
	}
	/// Quello che dice chi è vicino (o il cartello), in un fumetto in basso; e il tempo che resta a polvere di fata e ombrello.
	pub fn dream(&mut self, r: &mut Renderer, w: &World) {
		let white = r.white();
		if let Some((what, until)) = w.players[w.me.max(1) - 1].power {
			let all = if what == crate::stage::DUST { crate::stage::FLIGHT } else { crate::stage::GLIDE };
			let k = ((until - w.fixed) / all).clamp(0.0, 1.0) as f32;
			for (x, l, c) in [(-102.0, 204.0, 0x202830), (-100.0, 200.0 * k, if k < 0.25 { 0xFF423F } else { 0xFFC93A })] {
				let (h, y) = if l == 204.0 { (14.0, 60.0) } else { (10.0, 62.0) };
				let q = self.place(TOP, [x, y, l, h]);
				self.image(white, q, hex(c));
			}
		}
		if w.map {
			// una freccia sopra il personaggio, che da lontano è piccolo
			let p = w.draw_pos(w.players[w.me.max(1) - 1].obj);
			let (x, y) = (0.5 + (p.x - w.cam.x) / (w.ortho * w.aspect) * 0.5, 0.5 - (p.y + 5.0 - w.cam.y) / w.ortho * 0.5);
			let t = r.texture("freccia");
			let y = self.h * y - 30.0 * self.k - 6.0 * self.k * (w.now * 5.0).sin().abs() as f32;
			for (s, c) in [(44.0, 0x202830), (32.0, 0xFF423F)] { let s = s * self.k; self.turned(t, [self.w * x - s / 2.0, y - s / 2.0, s, s], -90.0, hex(c)); }
		}
		let Some((_, s)) = &w.d.hint else { return };
		if !w.gui.text.is_empty() || w.map { return; }
		// a capo ogni tante lettere
		let mut lines = vec![String::new()];
		for word in s.split_whitespace() {
			let l = lines.last_mut().unwrap();
			if l.len() + word.len() > 44 { lines.push(word.into()); } else { if !l.is_empty() { l.push(' '); } l.push_str(word); }
		}
		let h = 22.0 + 25.0 * lines.len() as f32;
		let longest = lines.iter().map(|l| l.chars().map(|c| r.glyph(c, 24).advance).sum::<f32>()).fold(0.0, f32::max) + 34.0;
		for (e, c) in [(3.0, 0x202830), (0.0, 0xFFFFFF)] {
			let q = self.place(TOP, [-longest / 2.0 - e, 88.0 - e, longest + 2.0 * e, h + 2.0 * e]);
			self.image(white, q, hex(c).alpha(0.94));
		}
		let q = self.place(TOP, [0.0, 88.0 + h / 2.0, 0.0, 0.0]);
		self.text(r, &lines.join("\n"), 24.0, [q[0], q[1]], Align::Center, 0.5, hex(0x202830));
	}
	/// Punti, messaggi e armi raccolte.
	pub fn game(&mut self, r: &mut Renderer, g: &Gui, me: usize, menu: bool) {
		let white = r.white();
		if menu { let q = self.place(TOP_LEFT, [10.0, 12.0, 264.0, 320.0]); let t = r.texture("hud:J&J"); self.image(t, q, WHITE); if crate::web::TV { self.remote(r); } else if !crate::web::touch_device() {
			// il tasto che nel disegno del 2014 non c'era
			let q = self.place(TOP_LEFT, [14.0, 334.0, 256.0, 30.0]);
			self.image(white, q, hex(0xEFFFFF));
			for (s, x, c) in [("M", 24.0, 0xFF423F), ("See the whole level", 48.0, 0x202830)] { let q = self.place(TOP_LEFT, [x, 349.0, 0.0, 0.0]); self.text(r, s, 19.0, [q[0], q[1]], Align::Left, 0.5, hex(c)); }
		} }
		else {
			let s = g.points.to_string();
			for (dx, dy, c) in [(13.5, -2.5, 0xBDA000), (12.0, -4.0, 0xFFAA3F)] { let at = [self.w * 0.03 + dx * self.k, dy * self.k]; self.text(r, &s, 64.0, at, Align::Left, 0.0, hex(c)); }
		}
		for (dx, dy, c) in [(15.0, 23.0, 0xFFFF00), (12.0, 20.0, 0xFF423F)] { let at = [self.w * 0.5 + dx * self.k, self.h * 0.5 + dy * self.k]; self.text(r, &g.text, 48.0, at, Align::Center, 0.5, hex(c).alpha(g.text_alpha)); }
		let n = g.weapons.len();
		if n == 0 { return; }
		let dx = 48.0 * n as f32 + 4.0;
		let q = self.place(TOP, [-dx / 2.0, 2.0, dx, 52.0]);
		self.image(white, q, rgba(1.0, 1.0, 1.0, 0.56));
		for (i, w) in g.weapons.iter().enumerate() {
			let x = 48.0 * i as f32 + 4.0 - dx / 2.0;
			// nei vecchi componenti 0,5 era il valore neutro
			let c = match w.look { Look::Normal => rgba(1.0, 0.5, 0.5, 0.1), Look::Set => rgba(0.5, 0.5, 1.0, 0.3), Look::Active => rgba(1.0, 0.5, 0.5, 0.5) };
			let c = rgba((c.r * 2.0).min(1.0), (c.g * 2.0).min(1.0), (c.b * 2.0).min(1.0), (c.a * 2.0).min(1.0));
			let q = self.place(TOP, [x, 6.0, 44.0, 44.0]);
			self.image(white, q, c);
			let q = self.place(TOP, [x + 2.0, 8.0, 40.0, 40.0]);
			let t = weapon(r, w.kind, me);
			self.image(t, q, WHITE);
			if g.selected == Some(i) {
				// cornice dell'oggetto scelto: sopra, sotto, a sinistra e a destra
				let (l, t, side, b) = (x - 2.0, 4.0, 48.0, 4.0);
				for e in [[l, t, side, b], [l, t + side - b, side, b], [l, t + b, b, side - 2.0 * b], [l + side - b, t + b, b, side - 2.0 * b]] {
					let q = self.place(TOP, e);
					self.image(white, q, hex(0x1257D6));
				}
			}
		}
	}
}
/// Immagine di un oggetto raccolto; quella dell'invulnerabilità è diversa per John e per Jack.
fn weapon(r: &mut Renderer, kind: i32, me: usize) -> TextureId {
	let icons = ["Starship", "Rock", "Doblon", "Grog Can", "Umbrella", if me == 2 { "InvJack" } else { "InvJohn" }, "Barrel", "bOMB"];
	if kind > 7 { return r.texture(&format!("foto:item{kind}")); }
	r.texture(&format!("foto:{}", icons[kind.max(0) as usize]))
}
