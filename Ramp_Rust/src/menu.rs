//! Pulsanti, casella dell'indirizzo e codice QR del menu iniziale.
use crate::hud::*;
use crate::math::*;
use crate::render::Renderer;
use crate::web::TV;

#[derive(Clone, PartialEq, Debug)]
pub enum Act { Single, Host, Search, Back, Alone, Join(String), Connect, Again, Restart, Here, Stay, Home, Quit }
enum What { Button(String, Act), Input, Picture(String) }
struct Control { rect: [f32; 4], centered: bool, what: What }

#[derive(Default)]
pub struct Menu { list: Vec<Control>, pub address: String, focus: bool, chosen: Option<usize>, pub pointer: Option<V2> }
impl Menu {
	pub fn clear(&mut self) { self.list.clear(); self.chosen = None; self.focus = false; }
	/// Sceglie già il primo pulsante: poi si cambia con le frecce.
	pub fn choose_first(&mut self) { self.chosen = self.list.iter().position(|c| matches!(c.what, What::Button(..))); }
	pub fn empty(&self) -> bool { self.list.is_empty() }
	/// La prima pagina, con il ritratto di John e Jack.
	pub fn first_page(&self) -> bool { self.list.iter().any(|c| matches!(c.what, What::Button(_, Act::Single))) }
	pub fn button(&mut self, rect: [f32; 4], label: &str, act: Act) { self.list.push(Control { rect, centered: false, what: What::Button(label.into(), act) }); }
	pub fn center(&mut self, rect: [f32; 4], label: &str, act: Act) { self.list.push(Control { rect, centered: true, what: What::Button(label.into(), act) }); }
	pub fn input(&mut self, rect: [f32; 4]) { self.list.push(Control { rect, centered: true, what: What::Input }); self.focus = true; }
	pub fn picture(&mut self, rect: [f32; 4], caption: &str) { self.list.push(Control { rect, centered: true, what: What::Picture(caption.into()) }); }

	fn place(h: &Hud, c: &Control) -> [f32; 4] {
		let [x, y, w, k] = c.rect;
		if c.centered { h.place(CENTER, [x - w / 2.0, y - k / 2.0, w, k]) } else { h.place(TOP_LEFT, c.rect) }
	}
	/// Clic o tocco in un punto della finestra.
	pub fn click(&mut self, h: &Hud, p: V2) -> Option<Act> {
		let i = self.list.iter().position(|c| { let r = Menu::place(h, c); p.x >= r[0] && p.x < r[0] + r[2] && p.y >= r[1] && p.y < r[1] + r[3] });
		self.focus = matches!(i.map(|i| &self.list[i].what), Some(What::Input));
		match &self.list[i?].what { What::Button(_, a) => Some(a.clone()), _ => None }
	}
	/// Con gamepad e joystick il primo tocco sceglie un pulsante, poi ci si muove con la leva. Sul televisore, dove non
	/// c'è altro modo, il primo pulsante è già scelto.
	pub fn pad(&mut self, step: i32, press: bool) -> Option<Act> {
		if TV && self.chosen.is_none() { self.chosen = self.list.iter().position(|c| matches!(c.what, What::Button(..))); }
		let buttons: Vec<usize> = (0..self.list.len()).filter(|&i| matches!(self.list[i].what, What::Button(..))).collect();
		if buttons.is_empty() || (step == 0 && !press) { return None; }
		let Some(at) = self.chosen.and_then(|c| buttons.iter().position(|b| *b == c)) else { self.chosen = Some(buttons[0]); return None };
		self.chosen = Some(buttons[(at as i32 + step).clamp(0, buttons.len() as i32 - 1) as usize]);
		if !press { return None; }
		match &self.list[self.chosen?].what { What::Button(_, a) => Some(a.clone()), _ => None }
	}
	pub fn typed(&mut self, c: char) { if self.focus && self.address.len() < 24 && (c.is_ascii_digit() || c == '.' || c == ':') { self.address.push(c); } }
	pub fn paste(&mut self, s: &str) {
		// un indirizzo intero prende il posto di quello che c'è
		if self.focus && s.matches('.').count() == 3 { self.address.clear(); }
		for c in s.trim().chars() { self.typed(c); }
	}
	/// Tasto Cancella (true) o Invio (false) mentre si scrive l'indirizzo.
	pub fn edit(&mut self, back: bool) -> Option<Act> {
		if !self.focus { return None; }
		if back { self.address.pop(); return None; }
		(!self.address.is_empty()).then_some(Act::Connect)
	}
	/// Cartello con i pulsanti sopra a tutto il resto, che intanto si scurisce.
	pub fn draw_over(&self, h: &mut Hud, r: &mut Renderer, title: &str, note: &str, t: f64) {
		if self.empty() { return; }
		let white = r.white();
		h.image(white, [0.0, 0.0, h.w, h.h], rgba(0.03, 0.05, 0.15, 0.6));
		for (e, c) in [(4.0, 0x202830), (0.0, 0xEFFFFF)] { let q = h.place(CENTER, [-200.0 - e, -150.0 - e, 400.0 + 2.0 * e, 300.0 + 2.0 * e]); h.image(white, q, hex(c)); }
		for (s, size, y, c) in [(title, 44.0, -104.0, 0xFF423F), (note, 19.0, -62.0, 0x202830)] {
			let q = h.place(CENTER, [0.0, y, 0.0, 0.0]);
			h.text(r, s, size, [q[0], q[1]], Align::Center, 0.5, hex(c));
		}
		self.draw(h, r, t);
	}
	pub fn draw(&self, h: &mut Hud, r: &mut Renderer, t: f64) {
		let white = r.white();
		for (i, c) in self.list.iter().enumerate() {
			let q = Menu::place(h, c);
			let mid = [q[0] + q[2] / 2.0, q[1] + q[3] / 2.0];
			match &c.what {
				What::Button(label, _) => {
					let over = self.pointer.is_some_and(|p| p.x >= q[0] && p.x < q[0] + q[2] && p.y >= q[1] && p.y < q[1] + q[3]);
					let col = if self.chosen == Some(i) { rgba(0.75, 0.5, 0.1, 1.0) } else if over { rgba(0.36, 0.40, 0.42, 1.0) } else { rgba(0.45, 0.48, 0.48, 1.0) };
					h.image(white, q, col);
					let size = fit(h, r, label, 21.0, c.rect[2] - 12.0);
					h.text(r, label, size, mid, Align::Center, 0.5, WHITE);
				}
				What::Input => {
					h.image(white, q, WHITE);
					let hint = "John's address";
					if self.address.is_empty() { let s = fit(h, r, hint, 18.0, c.rect[2] - 10.0); h.text(r, hint, s, mid, Align::Center, 0.5, rgba(0.55, 0.55, 0.55, 1.0)); }
					// finché manca l'ultimo numero si dice di chi è l'indirizzo
					let who = if self.address.ends_with('.') { "John's address: " } else { "" };
					let line = format!("{who}{}{}", self.address, if self.focus && t.fract() < 0.5 { "|" } else { "" });
					let s = fit(h, r, &line, 20.0, c.rect[2] - 10.0);
					h.text(r, &line, s, mid, Align::Center, 0.5, rgba(0.0, 0.0, 0.0, 1.0));
				}
				What::Picture(caption) => {
					let t = r.texture("qr");
					h.image(t, q, WHITE);
					h.text(r, caption, 18.0, [mid[0], q[1] + q[3] + 4.0 * h.k], Align::Center, 0.0, rgba(0.0, 0.0, 0.0, 1.0));
				}
			}
		}
	}
}
/// Riduce il carattere finché la scritta entra nella larghezza data.
fn fit(h: &Hud, r: &mut Renderer, s: &str, size: f32, width: f32) -> f32 {
	let px = (size * h.k).max(6.0);
	let w: f32 = s.chars().map(|c| r.font.metrics(c, px).advance_width).sum::<f32>() / h.k;
	if w > width { size * width / w } else { size }
}
