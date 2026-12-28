//! Stato del pannello: punti, scritte e armi raccolte. Il disegno è in hud.rs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look { Normal, Set, Active }
#[derive(Clone, Copy, Debug)]
pub struct Weapon { pub kind: i32, pub look: Look }

#[derive(Clone, Default)]
pub struct Gui {
	pub points: i32,
	/// i punti dell'altro giocatore
	pub points_other: i32,
	pub text: String,
	pub text_alpha: f32,
	fade: Option<(f64, f64)>,
	pub weapons: Vec<Weapon>,
	pub selected: Option<usize>,
	pub activated: bool,
	pub flashing: bool,
	flash_t: f64,
	pub started: bool,
}
impl Gui {
	pub fn start(&mut self) { self.started = true; self.set_text(""); }
	pub fn set_text(&mut self, s: &str) { self.text = s.to_string(); self.text_alpha = 1.0; self.fade = None; }
	pub fn fading(&mut self, s: &str, sec: f64, now: f64) { self.text = s.to_string(); self.text_alpha = 0.0; self.fade = Some((now, now + sec)); }
	pub fn fixed(&mut self, now: f64) {
		if let (true, Some(i)) = (self.flashing, self.selected) {
			let lit = now - self.flash_t > 0.5;
			if lit { self.flash_t = now; }
			let look = if !lit { Look::Normal } else if self.activated { Look::Active } else { Look::Set };
			if let Some(w) = self.weapons.get_mut(i) { w.look = look; }
		}
		self.fade_text(now);
	}
	pub fn fade_text(&mut self, now: f64) {
		if let Some((a, b)) = self.fade {
			if now > b { self.set_text(""); } else { self.text_alpha = (2.0 * (now - a).min(b - now)).clamp(0.0, 1.0) as f32; }
		}
	}
	pub fn add_weapon(&mut self, kind: i32) {
		self.weapons.push(Weapon { kind, look: Look::Normal });
		if self.weapons.len() == 1 { self.select(0); }
	}
	/// Un oggetto essenziale: resta in mano, pronto da usare.
	pub fn take(&mut self, kind: i32) { self.add_weapon(kind); self.select(self.weapons.len() - 1); }
	/// Butta via un oggetto qualsiasi.
	pub fn drop(&mut self, i: usize) {
		self.weapons.remove(i);
		self.selected = None;
		if !self.weapons.is_empty() { self.select(0); }
	}
	pub fn weapon(&self) -> Option<i32> { self.selected.and_then(|i| self.weapons.get(i)).map(|w| w.kind) }
	fn select(&mut self, i: usize) {
		if let Some(w) = self.selected.and_then(|s| self.weapons.get_mut(s)) { w.look = Look::Normal; }
		if let Some(w) = self.weapons.get_mut(i) { w.look = if self.activated { Look::Active } else { Look::Set }; self.selected = Some(i); }
	}
	pub fn next(&mut self) { self.select(match self.selected { Some(s) if s + 1 < self.weapons.len() => s + 1, _ => 0 }); }
	pub fn delete(&mut self) {
		let Some(s) = self.selected.filter(|&s| s < self.weapons.len()) else { return };
		self.weapons.remove(s);
		if self.weapons.is_empty() { self.selected = None; } else { self.select(s.min(self.weapons.len() - 1)); }
	}
	pub fn activate(&mut self, on: bool) {
		if let Some(w) = self.selected.and_then(|s| self.weapons.get_mut(s)) { self.activated = on; w.look = if on { Look::Active } else { Look::Set }; }
	}
	pub fn flash(&mut self, on: bool, now: f64) { if self.flashing != on { if on { self.flash_t = now; } self.flashing = on; } }
}
